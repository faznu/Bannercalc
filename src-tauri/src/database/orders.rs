//! Query pesanan. Semua isi pesanan adalah snapshot saat disimpan; tidak ada query yang
//! membaca harga master untuk menampilkan pesanan lama.

use sqlx::{SqliteConnection, SqlitePool};

use crate::error::AppError;
use crate::models::decimal::{canonical, parse_stored};
use crate::models::order::{
    OrderDetail, OrderFinishingDetail, OrderItemDetail, OrderListQuery, OrderStatus, OrderSummary,
};
use crate::models::pricing::ItemQuote;

/// Batas jumlah baris di daftar pesanan.
pub const LIST_LIMIT: i64 = 200;

/// Nomor berikutnya `BC-YYYYMMDD-NNNN`, tanggal menurut WIB (UTC+7), urut per hari.
/// Wajib dipanggil di dalam transaksi `BEGIN IMMEDIATE` agar tidak ada nomor ganda.
pub async fn next_order_number(conn: &mut SqliteConnection) -> Result<String, AppError> {
    let (prefix, next): (String, i64) = sqlx::query_as(
        "WITH d AS (SELECT 'BC-' || strftime('%Y%m%d', 'now', '+7 hours') || '-' AS prefix)
         SELECT d.prefix,
                COALESCE(MAX(CAST(substr(o.order_number, length(d.prefix) + 1) AS INTEGER)), 0) + 1
         FROM d LEFT JOIN orders o ON substr(o.order_number, 1, length(d.prefix)) = d.prefix
         GROUP BY d.prefix",
    )
    .fetch_one(&mut *conn)
    .await?;
    Ok(format!("{prefix}{next:04}"))
}

/// Header pesanan yang sudah divalidasi + total hasil hitung Rust.
pub struct NewOrder<'a> {
    pub customer_name: &'a str,
    pub notes: &'a str,
    pub material_total: &'a str,
    pub finishing_total: &'a str,
    pub grand_total: &'a str,
    pub cost_total: &'a str,
    pub items: &'a [&'a ItemQuote],
}

/// Menulis pesanan, item, dan finishing (snapshot). Dipanggil di dalam transaksi.
pub async fn insert(conn: &mut SqliteConnection, order: &NewOrder<'_>) -> Result<i64, AppError> {
    let number = next_order_number(conn).await?;
    let order_id: i64 = sqlx::query_scalar(
        "INSERT INTO orders (order_number, customer_name, material_total, finishing_total,
                             grand_total, cost_total, notes)
         VALUES (?, ?, ?, ?, ?, ?, ?) RETURNING id",
    )
    .bind(&number)
    .bind(order.customer_name)
    .bind(order.material_total)
    .bind(order.finishing_total)
    .bind(order.grand_total)
    .bind(order.cost_total)
    .bind(order.notes)
    .fetch_one(&mut *conn)
    .await?;

    for item in order.items {
        let m = &item.material;
        let material_id: i64 =
            sqlx::query_scalar("SELECT material_id FROM material_width_options WHERE id = ?")
                .bind(m.width_option_id)
                .fetch_one(&mut *conn)
                .await?;
        let item_id: i64 = sqlx::query_scalar(
            "INSERT INTO order_items (order_id, material_id, width_option_id, material_name,
                 material_width_m, sell_price_per_m, cost_price_per_m, banner_length_m,
                 banner_width_m, quantity, material_length_m, material_subtotal, material_cost,
                 finishing_subtotal, finishing_cost, line_total)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?) RETURNING id",
        )
        .bind(order_id)
        .bind(material_id)
        .bind(m.width_option_id)
        .bind(&m.material_name)
        .bind(&m.material_width_m)
        .bind(&m.sell_price_per_m)
        .bind(&m.cost_price_per_m)
        .bind(&m.banner_length_m)
        .bind(&m.banner_width_m)
        .bind(i64::from(m.quantity))
        .bind(&m.material_length_m)
        .bind(&m.material_subtotal)
        .bind(&m.material_cost)
        .bind(&item.finishing_subtotal)
        .bind(&item.finishing_cost)
        .bind(&item.line_total)
        .fetch_one(&mut *conn)
        .await?;

        for f in &item.finishings {
            sqlx::query(
                "INSERT INTO order_finishings (order_item_id, finishing_type_id, finishing_name,
                     unit, sell_price, cost_price, quantity, subtotal, cost_subtotal)
                 VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
            )
            .bind(item_id)
            .bind(f.finishing_type_id)
            .bind(&f.name)
            .bind(f.unit)
            .bind(&f.sell_price)
            .bind(&f.cost_price)
            .bind(&f.billed_quantity)
            .bind(&f.subtotal)
            .bind(&f.cost_subtotal)
            .execute(&mut *conn)
            .await?;
        }
    }
    Ok(order_id)
}

pub async fn list(
    pool: &SqlitePool,
    query: &OrderListQuery,
) -> Result<Vec<OrderSummary>, AppError> {
    let search = query.search.trim();
    let rows = sqlx::query_as(
        "SELECT o.id, o.order_number, o.customer_name, o.status, o.grand_total,
                (SELECT COUNT(*) FROM order_items i WHERE i.order_id = o.id) AS item_count,
                o.created_at, o.cancelled_at
         FROM orders o
         WHERE (?1 = '' OR instr(lower(o.order_number), lower(?1)) > 0
                        OR instr(lower(o.customer_name), lower(?1)) > 0)
           AND (?2 IS NULL OR o.status = ?2)
         ORDER BY o.created_at DESC, o.id DESC
         LIMIT ?3",
    )
    .bind(search)
    .bind(query.status)
    .bind(LIST_LIMIT)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn get(pool: &SqlitePool, id: i64) -> Result<OrderDetail, AppError> {
    let mut order: OrderDetail = sqlx::query_as(
        "SELECT id, order_number, customer_name, status, notes, material_total, finishing_total,
                grand_total, cost_total, created_at, cancelled_at
         FROM orders WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| not_found(id))?;
    let profit = parse_stored(&order.grand_total)?
        .checked_sub(parse_stored(&order.cost_total)?)
        .ok_or_else(|| AppError::InvalidData("Hasil perhitungan terlalu besar.".into()))?;
    order.profit = canonical(profit);

    let mut items: Vec<OrderItemDetail> = sqlx::query_as(
        "SELECT id, material_name, material_width_m, sell_price_per_m, cost_price_per_m,
                banner_length_m, banner_width_m, quantity, material_length_m, material_subtotal,
                material_cost, finishing_subtotal, finishing_cost, line_total
         FROM order_items WHERE order_id = ? ORDER BY id",
    )
    .bind(id)
    .fetch_all(pool)
    .await?;
    for item in &mut items {
        item.finishings = sqlx::query_as::<_, OrderFinishingDetail>(
            "SELECT finishing_name, unit, sell_price, cost_price, quantity, subtotal, cost_subtotal
             FROM order_finishings WHERE order_item_id = ? ORDER BY id",
        )
        .bind(item.id)
        .fetch_all(pool)
        .await?;
    }
    order.items = items;
    order.stock_shortages = crate::database::inventory::open_shortages_for_order(pool, id).await?;
    Ok(order)
}

/// Membatalkan pesanan. Data pesanan tetap tersimpan (status `cancelled`); stok roll yang
/// dipakai dikembalikan dalam transaksi yang sama (Phase 7).
pub async fn cancel(pool: &SqlitePool, id: i64) -> Result<OrderDetail, AppError> {
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let updated: Option<i64> = sqlx::query_scalar(
        "UPDATE orders
         SET status = 'cancelled',
             cancelled_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now'),
             updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ? AND status = 'saved'
         RETURNING id",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    if updated.is_none() {
        let status: Option<OrderStatus> =
            sqlx::query_scalar("SELECT status FROM orders WHERE id = ?")
                .bind(id)
                .fetch_optional(&mut *tx)
                .await?;
        return Err(match status {
            None => not_found(id),
            Some(_) => AppError::Conflict("Pesanan ini sudah dibatalkan.".into()),
        });
    }
    crate::database::inventory::reverse_for_order(&mut tx, id).await?;
    tx.commit().await?;
    get(pool, id).await
}

fn not_found(id: i64) -> AppError {
    AppError::NotFound(format!("Pesanan dengan id {id} tidak ditemukan."))
}
