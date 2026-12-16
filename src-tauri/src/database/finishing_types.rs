//! Query tabel `finishing_types`. Finishing tidak pernah dihapus; dinonaktifkan.
//! Harga diubah di tempat (tanpa riwayat): transaksi menyimpan salinan harga sendiri
//! di `order_finishings`, jadi transaksi lama tidak terpengaruh.

use sqlx::SqlitePool;

use crate::error::AppError;
use crate::models::decimal::canonical;
use crate::models::finishing::{FinishingType, ValidFinishingType};

pub async fn list(pool: &SqlitePool) -> Result<Vec<FinishingType>, AppError> {
    let rows = sqlx::query_as(
        "SELECT id, name, unit, sell_price, cost_price, is_active, created_at, updated_at
         FROM finishing_types
         ORDER BY is_active DESC, name COLLATE NOCASE",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn get(pool: &SqlitePool, id: i64) -> Result<FinishingType, AppError> {
    sqlx::query_as(
        "SELECT id, name, unit, sell_price, cost_price, is_active, created_at, updated_at
         FROM finishing_types WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| not_found(id))
}

pub async fn create(
    pool: &SqlitePool,
    input: &ValidFinishingType,
) -> Result<FinishingType, AppError> {
    sqlx::query_as(
        "INSERT INTO finishing_types (name, unit, sell_price, cost_price) VALUES (?, ?, ?, ?)
         RETURNING id, name, unit, sell_price, cost_price, is_active, created_at, updated_at",
    )
    .bind(&input.name)
    .bind(input.unit)
    .bind(canonical(input.sell_price))
    .bind(canonical(input.cost_price))
    .fetch_one(pool)
    .await
    .map_err(|e| duplicate_name_or(e, &input.name))
}

pub async fn update(
    pool: &SqlitePool,
    id: i64,
    input: &ValidFinishingType,
) -> Result<FinishingType, AppError> {
    sqlx::query_as(
        "UPDATE finishing_types
         SET name = ?, unit = ?, sell_price = ?, cost_price = ?,
             updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ?
         RETURNING id, name, unit, sell_price, cost_price, is_active, created_at, updated_at",
    )
    .bind(&input.name)
    .bind(input.unit)
    .bind(canonical(input.sell_price))
    .bind(canonical(input.cost_price))
    .bind(id)
    .fetch_optional(pool)
    .await
    .map_err(|e| duplicate_name_or(e, &input.name))?
    .ok_or_else(|| not_found(id))
}

pub async fn set_active(
    pool: &SqlitePool,
    id: i64,
    active: bool,
) -> Result<FinishingType, AppError> {
    sqlx::query_as(
        "UPDATE finishing_types
         SET is_active = ?, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ?
         RETURNING id, name, unit, sell_price, cost_price, is_active, created_at, updated_at",
    )
    .bind(active)
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| not_found(id))
}

fn not_found(id: i64) -> AppError {
    AppError::NotFound(format!("Finishing dengan id {id} tidak ditemukan."))
}

fn duplicate_name_or(e: sqlx::Error, name: &str) -> AppError {
    match &e {
        sqlx::Error::Database(db) if db.is_unique_violation() => {
            AppError::Conflict(format!("Finishing \"{name}\" sudah ada."))
        }
        _ => e.into(),
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal::Decimal;

    use super::*;
    use crate::database::open_temp;
    use crate::models::finishing::FinishingUnit;

    fn valid(name: &str, unit: FinishingUnit, sell: i64) -> ValidFinishingType {
        ValidFinishingType {
            name: name.into(),
            unit,
            sell_price: Decimal::from(sell),
            cost_price: Decimal::from(200),
        }
    }

    #[tokio::test]
    async fn create_stores_unit_as_text_and_prices_canonically() {
        let (_dir, db) = open_temp().await;

        let f = create(&db.pool, &valid("Mata ayam", FinishingUnit::PerPoint, 500))
            .await
            .unwrap();

        assert_eq!(f.unit, FinishingUnit::PerPoint);
        assert_eq!(f.sell_price, "500");
        assert!(f.is_active);
        let raw: String = sqlx::query_scalar("SELECT unit FROM finishing_types WHERE id = ?")
            .bind(f.id)
            .fetch_one(&db.pool)
            .await
            .unwrap();
        assert_eq!(raw, "per_point");
    }

    #[tokio::test]
    async fn all_units_round_trip_through_sqlite() {
        let (_dir, db) = open_temp().await;
        for (name, unit) in [
            ("Mata ayam", FinishingUnit::PerPoint),
            ("Lipat press", FinishingUnit::PerMeter),
            ("Desain", FinishingUnit::Fixed),
        ] {
            create(&db.pool, &valid(name, unit, 1000)).await.unwrap();
        }

        let units: Vec<_> = list(&db.pool)
            .await
            .unwrap()
            .into_iter()
            .map(|f| (f.name, f.unit))
            .collect();

        assert_eq!(
            units,
            [
                ("Desain".to_string(), FinishingUnit::Fixed),
                ("Lipat press".to_string(), FinishingUnit::PerMeter),
                ("Mata ayam".to_string(), FinishingUnit::PerPoint),
            ]
        );
    }

    #[tokio::test]
    async fn update_duplicate_missing_and_deactivate() {
        let (_dir, db) = open_temp().await;
        let mata = create(&db.pool, &valid("Mata ayam", FinishingUnit::PerPoint, 500))
            .await
            .unwrap();
        create(&db.pool, &valid("Jahit", FinishingUnit::PerMeter, 2000))
            .await
            .unwrap();

        let edited = update(
            &db.pool,
            mata.id,
            &valid("Mata ayam", FinishingUnit::PerPoint, 700),
        )
        .await
        .unwrap();
        assert_eq!(edited.sell_price, "700");

        let dup = create(&db.pool, &valid("JAHIT", FinishingUnit::Fixed, 1))
            .await
            .unwrap_err();
        assert!(matches!(dup, AppError::Conflict(_)));
        let missing = update(&db.pool, 999, &valid("X", FinishingUnit::Fixed, 1))
            .await
            .unwrap_err();
        assert!(matches!(missing, AppError::NotFound(_)));

        assert!(
            !set_active(&db.pool, mata.id, false)
                .await
                .unwrap()
                .is_active
        );
        assert!(!get(&db.pool, mata.id).await.unwrap().is_active);
    }
}
