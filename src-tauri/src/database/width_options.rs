//! Query `material_width_options` dan `material_prices`.
//!
//! Harga berlaku = baris `material_prices` terakhir yang dimasukkan (id terbesar) untuk
//! lebar tersebut. Mengubah harga selalu menambah baris baru; baris lama tidak diubah,
//! sehingga riwayat harga tetap utuh. Harga terjadwal belum didukung (ADR-13).

use rust_decimal::Decimal;
use sqlx::{SqliteConnection, SqlitePool};

use crate::error::AppError;
use crate::models::decimal::{canonical, display, parse_stored};
use crate::models::width_option::{NewWidthOption, WidthOption, WidthOptionChanges};

pub async fn list_for_material(
    pool: &SqlitePool,
    material_id: i64,
) -> Result<Vec<WidthOption>, AppError> {
    let rows = sqlx::query_as(
        "SELECT w.id, w.material_id, w.width_m, w.roll_length_m, w.is_active,
                p.sell_price_per_m, p.cost_price_per_m, p.effective_from AS price_effective_from
         FROM material_width_options w
         LEFT JOIN material_prices p ON p.id = (
             SELECT MAX(p2.id) FROM material_prices p2 WHERE p2.width_option_id = w.id)
         WHERE w.material_id = ?
         ORDER BY w.is_active DESC, CAST(w.width_m AS REAL) DESC",
    )
    .bind(material_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn get(pool: &SqlitePool, id: i64) -> Result<WidthOption, AppError> {
    sqlx::query_as(
        "SELECT w.id, w.material_id, w.width_m, w.roll_length_m, w.is_active,
                p.sell_price_per_m, p.cost_price_per_m, p.effective_from AS price_effective_from
         FROM material_width_options w
         LEFT JOIN material_prices p ON p.id = (
             SELECT MAX(p2.id) FROM material_prices p2 WHERE p2.width_option_id = w.id)
         WHERE w.id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| not_found(id))
}

/// Menambah lebar beserta harga pertamanya dalam satu transaksi.
pub async fn create(
    pool: &SqlitePool,
    material_id: i64,
    new: &NewWidthOption,
) -> Result<WidthOption, AppError> {
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let material: Option<i64> = sqlx::query_scalar("SELECT id FROM materials WHERE id = ?")
        .bind(material_id)
        .fetch_optional(&mut *tx)
        .await?;
    if material.is_none() {
        return Err(AppError::NotFound(format!(
            "Material dengan id {material_id} tidak ditemukan."
        )));
    }
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO material_width_options (material_id, width_m, roll_length_m)
         VALUES (?, ?, ?) RETURNING id",
    )
    .bind(material_id)
    .bind(canonical(new.width_m))
    .bind(canonical(new.roll_length_m))
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| {
        unique_violation_or(
            e,
            format!(
                "Lebar {} m sudah ada untuk material ini.",
                display(new.width_m)
            ),
        )
    })?;
    insert_price(&mut tx, id, new.sell_price_per_m, new.cost_price_per_m).await?;
    tx.commit().await?;
    get(pool, id).await
}

/// Mengubah panjang roll; bila harga berbeda dari harga berlaku, harga baru ditambahkan.
pub async fn update(
    pool: &SqlitePool,
    id: i64,
    changes: &WidthOptionChanges,
) -> Result<WidthOption, AppError> {
    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let updated: Option<i64> = sqlx::query_scalar(
        "UPDATE material_width_options
         SET roll_length_m = ?, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ? RETURNING id",
    )
    .bind(canonical(changes.roll_length_m))
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    if updated.is_none() {
        return Err(not_found(id));
    }
    let current: Option<(String, String)> = sqlx::query_as(
        "SELECT sell_price_per_m, cost_price_per_m FROM material_prices
         WHERE width_option_id = ? ORDER BY id DESC LIMIT 1",
    )
    .bind(id)
    .fetch_optional(&mut *tx)
    .await?;
    let price_changed = match current {
        Some((sell, cost)) => {
            parse_stored(&sell)? != changes.sell_price_per_m
                || parse_stored(&cost)? != changes.cost_price_per_m
        }
        None => true,
    };
    if price_changed {
        insert_price(
            &mut tx,
            id,
            changes.sell_price_per_m,
            changes.cost_price_per_m,
        )
        .await?;
    }
    tx.commit().await?;
    get(pool, id).await
}

pub async fn set_active(pool: &SqlitePool, id: i64, active: bool) -> Result<WidthOption, AppError> {
    let updated: Option<i64> = sqlx::query_scalar(
        "UPDATE material_width_options
         SET is_active = ?, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ? RETURNING id",
    )
    .bind(active)
    .bind(id)
    .fetch_optional(pool)
    .await?;
    match updated {
        Some(id) => get(pool, id).await,
        None => Err(not_found(id)),
    }
}

/// Data yang dibutuhkan pricing engine untuk satu lebar.
#[derive(Debug, sqlx::FromRow)]
pub struct QuoteSource {
    pub material_name: String,
    pub material_active: bool,
    pub width_m: String,
    pub width_active: bool,
    pub sell_price_per_m: Option<String>,
    pub cost_price_per_m: Option<String>,
}

pub async fn quote_source(pool: &SqlitePool, id: i64) -> Result<QuoteSource, AppError> {
    sqlx::query_as(
        "SELECT m.name AS material_name, m.is_active AS material_active,
                w.width_m, w.is_active AS width_active,
                p.sell_price_per_m, p.cost_price_per_m
         FROM material_width_options w
         JOIN materials m ON m.id = w.material_id
         LEFT JOIN material_prices p ON p.id = (
             SELECT MAX(p2.id) FROM material_prices p2 WHERE p2.width_option_id = w.id)
         WHERE w.id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| not_found(id))
}

async fn insert_price(
    conn: &mut SqliteConnection,
    width_option_id: i64,
    sell: Decimal,
    cost: Decimal,
) -> Result<(), AppError> {
    sqlx::query(
        "INSERT INTO material_prices (width_option_id, sell_price_per_m, cost_price_per_m)
         VALUES (?, ?, ?)",
    )
    .bind(width_option_id)
    .bind(canonical(sell))
    .bind(canonical(cost))
    .execute(conn)
    .await
    // UNIQUE (width_option_id, effective_from): dua perubahan harga di milidetik yang sama.
    .map_err(|e| {
        unique_violation_or(
            e,
            "Harga baru saja diubah. Silakan simpan sekali lagi.".into(),
        )
    })?;
    Ok(())
}

fn not_found(id: i64) -> AppError {
    AppError::NotFound(format!("Lebar bahan dengan id {id} tidak ditemukan."))
}

fn unique_violation_or(e: sqlx::Error, conflict_message: String) -> AppError {
    match &e {
        sqlx::Error::Database(db) if db.is_unique_violation() => {
            AppError::Conflict(conflict_message)
        }
        _ => e.into(),
    }
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;
    use std::time::Duration;

    use super::*;
    use crate::database::{materials, open_temp};
    use crate::models::material::MaterialInput;

    fn dec(s: &str) -> Decimal {
        Decimal::from_str(s).unwrap()
    }

    fn new_width(width: &str, sell: &str) -> NewWidthOption {
        NewWidthOption {
            width_m: dec(width),
            roll_length_m: dec("50"),
            sell_price_per_m: dec(sell),
            cost_price_per_m: dec("30000"),
        }
    }

    async fn material(pool: &SqlitePool, name: &str) -> i64 {
        materials::create(
            pool,
            &MaterialInput {
                name: name.into(),
                description: String::new(),
            },
        )
        .await
        .unwrap()
        .id
    }

    #[tokio::test]
    async fn create_stores_canonical_width_and_first_price() {
        let (_dir, db) = open_temp().await;
        let vinyl = material(&db.pool, "Vinyl 280").await;

        let w = create(&db.pool, vinyl, &new_width("3.20", "48000.00"))
            .await
            .unwrap();

        assert_eq!(w.width_m, "3.2");
        assert_eq!(w.roll_length_m, "50");
        assert_eq!(w.sell_price_per_m.as_deref(), Some("48000"));
        assert_eq!(w.cost_price_per_m.as_deref(), Some("30000"));
        assert!(w.is_active);
        assert!(w.price_effective_from.is_some());
    }

    #[tokio::test]
    async fn widths_are_unique_per_material_after_canonicalization() {
        let (_dir, db) = open_temp().await;
        let vinyl = material(&db.pool, "Vinyl 280").await;
        let albatros = material(&db.pool, "Albatros").await;
        create(&db.pool, vinyl, &new_width("3.2", "48000"))
            .await
            .unwrap();

        let err = create(&db.pool, vinyl, &new_width("3.20", "1"))
            .await
            .unwrap_err();
        let AppError::Conflict(msg) = err else {
            panic!("{err:?}")
        };
        assert_eq!(msg, "Lebar 3,2 m sudah ada untuk material ini.");

        // Lebar yang sama di material lain boleh.
        assert!(
            create(&db.pool, albatros, &new_width("3.2", "40000"))
                .await
                .is_ok()
        );
    }

    #[tokio::test]
    async fn create_for_missing_material_is_not_found_and_leaves_nothing() {
        let (_dir, db) = open_temp().await;

        let err = create(&db.pool, 999, &new_width("3.2", "48000"))
            .await
            .unwrap_err();

        assert!(matches!(err, AppError::NotFound(_)));
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM material_prices")
            .fetch_one(&db.pool)
            .await
            .unwrap();
        assert_eq!(count, 0);
    }

    #[tokio::test]
    async fn price_change_adds_history_row_and_keeps_the_old_one() {
        let (_dir, db) = open_temp().await;
        let vinyl = material(&db.pool, "Vinyl 280").await;
        let w = create(&db.pool, vinyl, &new_width("3.2", "48000"))
            .await
            .unwrap();
        std::thread::sleep(Duration::from_millis(3)); // effective_from berbeda (presisi ms)

        let changed = update(
            &db.pool,
            w.id,
            &WidthOptionChanges {
                roll_length_m: dec("100"),
                sell_price_per_m: dec("50000"),
                cost_price_per_m: dec("31000"),
            },
        )
        .await
        .unwrap();

        assert_eq!(changed.roll_length_m, "100");
        assert_eq!(changed.sell_price_per_m.as_deref(), Some("50000"));
        let history: Vec<(String, String)> = sqlx::query_as(
            "SELECT sell_price_per_m, cost_price_per_m FROM material_prices
             WHERE width_option_id = ? ORDER BY id",
        )
        .bind(w.id)
        .fetch_all(&db.pool)
        .await
        .unwrap();
        assert_eq!(
            history,
            [
                ("48000".to_string(), "30000".to_string()),
                ("50000".to_string(), "31000".to_string())
            ]
        );
    }

    #[tokio::test]
    async fn unchanged_price_does_not_add_history_row() {
        let (_dir, db) = open_temp().await;
        let vinyl = material(&db.pool, "Vinyl 280").await;
        let w = create(&db.pool, vinyl, &new_width("3.2", "48000"))
            .await
            .unwrap();

        // "48000.00" sama nilainya dengan "48000".
        update(
            &db.pool,
            w.id,
            &WidthOptionChanges {
                roll_length_m: dec("60"),
                sell_price_per_m: dec("48000.00"),
                cost_price_per_m: dec("30000"),
            },
        )
        .await
        .unwrap();

        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM material_prices")
            .fetch_one(&db.pool)
            .await
            .unwrap();
        assert_eq!(count, 1);
    }

    #[tokio::test]
    async fn list_orders_active_widest_first_and_supports_deactivation() {
        let (_dir, db) = open_temp().await;
        let vinyl = material(&db.pool, "Vinyl 280").await;
        for (w, p) in [
            ("1", "17000"),
            ("3.2", "48000"),
            ("1.5", "25000"),
            ("2.2", "35000"),
        ] {
            create(&db.pool, vinyl, &new_width(w, p)).await.unwrap();
        }
        let one_m = list_for_material(&db.pool, vinyl).await.unwrap()[3].id;

        assert!(!set_active(&db.pool, one_m, false).await.unwrap().is_active);

        let widths: Vec<_> = list_for_material(&db.pool, vinyl)
            .await
            .unwrap()
            .into_iter()
            .map(|w| (w.width_m, w.is_active))
            .collect();
        assert_eq!(
            widths,
            [
                ("3.2".to_string(), true),
                ("2.2".to_string(), true),
                ("1.5".to_string(), true),
                ("1".to_string(), false)
            ]
        );
        assert!(matches!(
            set_active(&db.pool, 999, true).await.unwrap_err(),
            AppError::NotFound(_)
        ));
    }
}
