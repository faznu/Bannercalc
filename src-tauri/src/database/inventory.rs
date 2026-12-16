//! Stok roll (ADR-17). Semua perubahan stok terjadi di dalam transaksi pemanggil:
//! simpan pesanan, batal pesanan, atau catat pembelian roll.
//!
//! - Stok sebuah lebar baru dihitung sejak roll pertama lebar itu dicatat ("tracked").
//! - Pemakaian diambil FIFO (roll terlama dulu) dan dicatat sebagai pergerakan `usage`.
//! - Kekurangan dicatat di `inventory_shortages` dan dipenuhi otomatis saat stok bertambah.
//! - Penjumlahan panjang & nilai dilakukan di Rust dengan `Decimal`, bukan SUM SQL (float).

use std::collections::{BTreeSet, HashMap};

use rust_decimal::Decimal;
use sqlx::{SqliteConnection, SqlitePool};

use crate::engine::inventory::{RollStock, Take, allocate_fifo, rolls_to_buy, stock_value};
use crate::error::AppError;
use crate::models::decimal::{canonical, parse_stored};
use crate::models::inventory::{
    MovementInfo, OrderStockShortage, RollInfo, RollPurchaseResult, ShortageInfo,
    ValidRollPurchase, WidthInventoryDetail, WidthStock,
};

/// Batas jumlah pergerakan yang ditampilkan di detail stok.
pub const MOVEMENT_LIMIT: i64 = 100;

async fn is_tracked(conn: &mut SqliteConnection, width_option_id: i64) -> Result<bool, AppError> {
    Ok(
        sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM inventory_rolls WHERE width_option_id = ?)",
        )
        .bind(width_option_id)
        .fetch_one(&mut *conn)
        .await?,
    )
}

/// Roll yang masih bersisa, urut FIFO.
async fn available_rolls(
    conn: &mut SqliteConnection,
    width_option_id: i64,
) -> Result<Vec<RollStock>, AppError> {
    let rows: Vec<(i64, String)> = sqlx::query_as(
        "SELECT id, remaining_length_m FROM inventory_rolls
         WHERE width_option_id = ? ORDER BY purchased_at, id",
    )
    .bind(width_option_id)
    .fetch_all(&mut *conn)
    .await?;
    let mut rolls = Vec::with_capacity(rows.len());
    for (roll_id, remaining) in rows {
        let remaining_m = parse_stored(&remaining)?;
        if remaining_m > Decimal::ZERO {
            rolls.push(RollStock {
                roll_id,
                remaining_m,
            });
        }
    }
    Ok(rolls)
}

async fn apply_usage(
    conn: &mut SqliteConnection,
    takes: &[Take],
    order_item_id: i64,
) -> Result<(), AppError> {
    for t in takes {
        sqlx::query(
            "UPDATE inventory_rolls
             SET remaining_length_m = ?, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
             WHERE id = ?",
        )
        .bind(canonical(t.remaining_after_m))
        .bind(t.roll_id)
        .execute(&mut *conn)
        .await?;
        sqlx::query(
            "INSERT INTO inventory_movements (roll_id, movement_type, length_m, order_item_id)
             VALUES (?, 'usage', ?, ?)",
        )
        .bind(t.roll_id)
        .bind(canonical(t.length_m))
        .bind(order_item_id)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

/// Potong stok untuk semua item pesanan yang baru disimpan. Dipanggil di transaksi simpan.
pub async fn consume_for_order(conn: &mut SqliteConnection, order_id: i64) -> Result<(), AppError> {
    let items: Vec<(i64, i64, String)> = sqlx::query_as(
        "SELECT id, width_option_id, material_length_m FROM order_items WHERE order_id = ? ORDER BY id",
    )
    .bind(order_id)
    .fetch_all(&mut *conn)
    .await?;
    for (item_id, width_option_id, length) in items {
        if !is_tracked(conn, width_option_id).await? {
            continue;
        }
        let rolls = available_rolls(conn, width_option_id).await?;
        let allocation = allocate_fifo(&rolls, parse_stored(&length)?);
        apply_usage(conn, &allocation.takes, item_id).await?;
        if allocation.shortage_m > Decimal::ZERO {
            let shortage = canonical(allocation.shortage_m);
            sqlx::query(
                "INSERT INTO inventory_shortages (order_item_id, width_option_id, shortage_m, remaining_m)
                 VALUES (?, ?, ?, ?)",
            )
            .bind(item_id)
            .bind(width_option_id)
            .bind(&shortage)
            .bind(&shortage)
            .execute(&mut *conn)
            .await?;
        }
    }
    Ok(())
}

/// Penuhi kekurangan terbuka sebuah lebar dari stok yang ada (kekurangan terlama dulu).
/// Mengembalikan total meter yang terpenuhi.
async fn fulfill_open_shortages(
    conn: &mut SqliteConnection,
    width_option_id: i64,
) -> Result<Decimal, AppError> {
    let shortages: Vec<(i64, i64, String)> = sqlx::query_as(
        "SELECT id, order_item_id, remaining_m FROM inventory_shortages
         WHERE width_option_id = ? AND status = 'open' ORDER BY created_at, id",
    )
    .bind(width_option_id)
    .fetch_all(&mut *conn)
    .await?;
    let mut fulfilled = Decimal::ZERO;
    for (shortage_id, order_item_id, remaining) in shortages {
        let rolls = available_rolls(conn, width_option_id).await?;
        if rolls.is_empty() {
            break;
        }
        let need = parse_stored(&remaining)?;
        let allocation = allocate_fifo(&rolls, need);
        apply_usage(conn, &allocation.takes, order_item_id).await?;
        fulfilled += need - allocation.shortage_m;
        let status = if allocation.shortage_m.is_zero() {
            "fulfilled"
        } else {
            "open"
        };
        sqlx::query(
            "UPDATE inventory_shortages
             SET remaining_m = ?, status = ?, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
             WHERE id = ?",
        )
        .bind(canonical(allocation.shortage_m))
        .bind(status)
        .bind(shortage_id)
        .execute(&mut *conn)
        .await?;
    }
    Ok(fulfilled)
}

/// Kembalikan stok pesanan yang dibatalkan dan tutup kekurangannya. Dipanggil di transaksi batal.
/// Stok yang kembali langsung dipakai untuk kekurangan pesanan lain yang masih menunggu.
pub async fn reverse_for_order(conn: &mut SqliteConnection, order_id: i64) -> Result<(), AppError> {
    let usages: Vec<(i64, String, i64)> = sqlx::query_as(
        "SELECT m.roll_id, m.length_m, m.order_item_id
         FROM inventory_movements m JOIN order_items i ON i.id = m.order_item_id
         WHERE i.order_id = ? AND m.movement_type = 'usage'
         ORDER BY m.id",
    )
    .bind(order_id)
    .fetch_all(&mut *conn)
    .await?;
    let mut widths = BTreeSet::new();
    for (roll_id, length, order_item_id) in usages {
        let (remaining, width_option_id): (String, i64) = sqlx::query_as(
            "SELECT remaining_length_m, width_option_id FROM inventory_rolls WHERE id = ?",
        )
        .bind(roll_id)
        .fetch_one(&mut *conn)
        .await?;
        let restored = parse_stored(&remaining)? + parse_stored(&length)?;
        sqlx::query(
            "UPDATE inventory_rolls
             SET remaining_length_m = ?, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
             WHERE id = ?",
        )
        .bind(canonical(restored))
        .bind(roll_id)
        .execute(&mut *conn)
        .await?;
        sqlx::query(
            "INSERT INTO inventory_movements (roll_id, movement_type, length_m, order_item_id, notes)
             VALUES (?, 'reversal', ?, ?, 'Pembatalan pesanan')",
        )
        .bind(roll_id)
        .bind(&length)
        .bind(order_item_id)
        .execute(&mut *conn)
        .await?;
        widths.insert(width_option_id);
    }
    sqlx::query(
        "UPDATE inventory_shortages
         SET status = 'cancelled', updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE status = 'open'
           AND order_item_id IN (SELECT id FROM order_items WHERE order_id = ?)",
    )
    .bind(order_id)
    .execute(&mut *conn)
    .await?;
    for width_option_id in widths {
        fulfill_open_shortages(conn, width_option_id).await?;
    }
    Ok(())
}

/// Catat pembelian roll lalu penuhi kekurangan terbuka lebar itu, dalam satu transaksi.
pub async fn record_purchase(
    pool: &SqlitePool,
    purchase: &ValidRollPurchase,
) -> Result<RollPurchaseResult, AppError> {
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let exists: Option<i64> =
        sqlx::query_scalar("SELECT id FROM material_width_options WHERE id = ?")
            .bind(purchase.width_option_id)
            .fetch_optional(&mut *tx)
            .await?;
    if exists.is_none() {
        return Err(AppError::NotFound(format!(
            "Lebar bahan dengan id {} tidak ditemukan.",
            purchase.width_option_id
        )));
    }
    let length = canonical(purchase.roll_length_m);
    for _ in 0..purchase.roll_count {
        let roll_id: i64 = sqlx::query_scalar(
            "INSERT INTO inventory_rolls
                 (width_option_id, roll_length_m, remaining_length_m, purchase_price, notes)
             VALUES (?, ?, ?, ?, ?) RETURNING id",
        )
        .bind(purchase.width_option_id)
        .bind(&length)
        .bind(&length)
        .bind(canonical(purchase.purchase_price))
        .bind(&purchase.notes)
        .fetch_one(&mut *tx)
        .await?;
        sqlx::query(
            "INSERT INTO inventory_movements (roll_id, movement_type, length_m, notes)
             VALUES (?, 'purchase', ?, ?)",
        )
        .bind(roll_id)
        .bind(&length)
        .bind(&purchase.notes)
        .execute(&mut *tx)
        .await?;
    }
    let fulfilled = fulfill_open_shortages(&mut tx, purchase.width_option_id).await?;
    tx.commit().await?;
    log::info!(
        "Pembelian roll dicatat: lebar id {} × {} roll, kekurangan terpenuhi {} m",
        purchase.width_option_id,
        purchase.roll_count,
        canonical(fulfilled)
    );
    Ok(RollPurchaseResult {
        rolls_created: purchase.roll_count,
        fulfilled_shortage_m: canonical(fulfilled),
    })
}

#[derive(Debug, sqlx::FromRow)]
struct WidthRow {
    width_option_id: i64,
    material_name: String,
    material_active: bool,
    width_m: String,
    width_active: bool,
    roll_length_m: String,
}

/// (sisa, panjang roll, harga beli) per roll.
type RollRow = (String, String, String);

fn build_stock(
    row: WidthRow,
    rolls: &[RollRow],
    open_shortages: &[String],
) -> Result<WidthStock, AppError> {
    let mut remaining = Decimal::ZERO;
    let mut value = Decimal::ZERO;
    let mut roll_count = 0u32;
    for (rem, len, price) in rolls {
        let rem = parse_stored(rem)?;
        if rem > Decimal::ZERO {
            roll_count += 1;
            remaining += rem;
            value += stock_value(rem, parse_stored(len)?, parse_stored(price)?)?;
        }
    }
    let mut open = Decimal::ZERO;
    for s in open_shortages {
        open += parse_stored(s)?;
    }
    Ok(WidthStock {
        rolls_to_buy: rolls_to_buy(open, parse_stored(&row.roll_length_m)?)?,
        width_option_id: row.width_option_id,
        material_name: row.material_name,
        material_active: row.material_active,
        width_m: row.width_m,
        width_active: row.width_active,
        roll_length_m: row.roll_length_m,
        tracked: !rolls.is_empty(),
        roll_count,
        remaining_m: canonical(remaining),
        stock_value: canonical(value),
        open_shortage_m: canonical(open),
    })
}

/// Ringkasan stok semua lebar bahan.
pub async fn overview(pool: &SqlitePool) -> Result<Vec<WidthStock>, AppError> {
    let widths: Vec<WidthRow> = sqlx::query_as(
        "SELECT w.id AS width_option_id, m.name AS material_name, m.is_active AS material_active,
                w.width_m, w.is_active AS width_active, w.roll_length_m
         FROM material_width_options w JOIN materials m ON m.id = w.material_id
         ORDER BY m.name COLLATE NOCASE, CAST(w.width_m AS REAL) DESC",
    )
    .fetch_all(pool)
    .await?;
    let roll_rows: Vec<(i64, String, String, String)> = sqlx::query_as(
        "SELECT width_option_id, remaining_length_m, roll_length_m, purchase_price FROM inventory_rolls",
    )
    .fetch_all(pool)
    .await?;
    let shortage_rows: Vec<(i64, String)> = sqlx::query_as(
        "SELECT width_option_id, remaining_m FROM inventory_shortages WHERE status = 'open'",
    )
    .fetch_all(pool)
    .await?;

    let mut rolls: HashMap<i64, Vec<RollRow>> = HashMap::new();
    for (w, rem, len, price) in roll_rows {
        rolls.entry(w).or_default().push((rem, len, price));
    }
    let mut shortages: HashMap<i64, Vec<String>> = HashMap::new();
    for (w, rem) in shortage_rows {
        shortages.entry(w).or_default().push(rem);
    }
    widths
        .into_iter()
        .map(|row| {
            let id = row.width_option_id;
            build_stock(
                row,
                rolls.get(&id).map(Vec::as_slice).unwrap_or_default(),
                shortages.get(&id).map(Vec::as_slice).unwrap_or_default(),
            )
        })
        .collect()
}

/// Detail stok satu lebar: roll (FIFO), pergerakan terbaru, kekurangan terbuka.
pub async fn width_detail(
    pool: &SqlitePool,
    width_option_id: i64,
) -> Result<WidthInventoryDetail, AppError> {
    let row: WidthRow = sqlx::query_as(
        "SELECT w.id AS width_option_id, m.name AS material_name, m.is_active AS material_active,
                w.width_m, w.is_active AS width_active, w.roll_length_m
         FROM material_width_options w JOIN materials m ON m.id = w.material_id
         WHERE w.id = ?",
    )
    .bind(width_option_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| {
        AppError::NotFound(format!(
            "Lebar bahan dengan id {width_option_id} tidak ditemukan."
        ))
    })?;
    let roll_rows: Vec<(i64, String, String, String, String, String)> = sqlx::query_as(
        "SELECT id, roll_length_m, remaining_length_m, purchase_price, purchased_at, notes
         FROM inventory_rolls WHERE width_option_id = ? ORDER BY purchased_at, id",
    )
    .bind(width_option_id)
    .fetch_all(pool)
    .await?;
    let open_shortages: Vec<ShortageInfo> = sqlx::query_as(
        "SELECT s.id, o.order_number, s.shortage_m, s.remaining_m, s.created_at
         FROM inventory_shortages s
         JOIN order_items i ON i.id = s.order_item_id
         JOIN orders o ON o.id = i.order_id
         WHERE s.width_option_id = ? AND s.status = 'open'
         ORDER BY s.created_at, s.id",
    )
    .bind(width_option_id)
    .fetch_all(pool)
    .await?;
    let movements: Vec<MovementInfo> = sqlx::query_as(
        "SELECT mv.id, mv.roll_id, mv.movement_type, mv.length_m, o.order_number, mv.notes, mv.created_at
         FROM inventory_movements mv
         JOIN inventory_rolls r ON r.id = mv.roll_id
         LEFT JOIN order_items i ON i.id = mv.order_item_id
         LEFT JOIN orders o ON o.id = i.order_id
         WHERE r.width_option_id = ?
         ORDER BY mv.id DESC
         LIMIT ?",
    )
    .bind(width_option_id)
    .bind(MOVEMENT_LIMIT)
    .fetch_all(pool)
    .await?;

    let stock_rolls: Vec<RollRow> = roll_rows
        .iter()
        .map(|(_, len, rem, price, _, _)| (rem.clone(), len.clone(), price.clone()))
        .collect();
    let shortage_remaining: Vec<String> = open_shortages
        .iter()
        .map(|s| s.remaining_m.clone())
        .collect();
    let stock = build_stock(row, &stock_rolls, &shortage_remaining)?;
    let mut rolls = Vec::with_capacity(roll_rows.len());
    for (id, len, rem, price, purchased_at, notes) in roll_rows {
        let value = stock_value(
            parse_stored(&rem)?,
            parse_stored(&len)?,
            parse_stored(&price)?,
        )?;
        rolls.push(RollInfo {
            id,
            roll_length_m: len,
            remaining_length_m: rem,
            purchase_price: price,
            stock_value: canonical(value),
            purchased_at,
            notes,
        });
    }
    Ok(WidthInventoryDetail {
        stock,
        rolls,
        movements,
        open_shortages,
    })
}

/// Kekurangan stok yang masih terbuka untuk satu pesanan (ditampilkan di detail pesanan).
pub async fn open_shortages_for_order(
    pool: &SqlitePool,
    order_id: i64,
) -> Result<Vec<OrderStockShortage>, AppError> {
    let rows: Vec<(i64, String, String, String, String)> = sqlx::query_as(
        "SELECT s.order_item_id, i.material_name, i.material_width_m, s.remaining_m, w.roll_length_m
         FROM inventory_shortages s
         JOIN order_items i ON i.id = s.order_item_id
         JOIN material_width_options w ON w.id = s.width_option_id
         WHERE i.order_id = ? AND s.status = 'open'
         ORDER BY s.id",
    )
    .bind(order_id)
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(
            |(order_item_id, material_name, width_m, remaining_m, roll_length)| {
                Ok(OrderStockShortage {
                    rolls_to_buy: rolls_to_buy(
                        parse_stored(&remaining_m)?,
                        parse_stored(&roll_length)?,
                    )?,
                    order_item_id,
                    material_name,
                    width_m,
                    remaining_m,
                })
            },
        )
        .collect()
}
