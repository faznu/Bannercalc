//! Query tabel `materials`. Material tidak pernah dihapus; dinonaktifkan agar
//! pesanan lama yang merujuknya tetap utuh.

use sqlx::SqlitePool;

use crate::error::AppError;
use crate::models::material::{Material, MaterialInput};

pub async fn list(pool: &SqlitePool) -> Result<Vec<Material>, AppError> {
    let rows = sqlx::query_as(
        "SELECT id, name, description, is_active, created_at, updated_at
         FROM materials
         ORDER BY is_active DESC, name COLLATE NOCASE",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn create(pool: &SqlitePool, input: &MaterialInput) -> Result<Material, AppError> {
    sqlx::query_as(
        "INSERT INTO materials (name, description) VALUES (?, ?)
         RETURNING id, name, description, is_active, created_at, updated_at",
    )
    .bind(&input.name)
    .bind(&input.description)
    .fetch_one(pool)
    .await
    .map_err(|e| duplicate_name_or(e, &input.name))
}

pub async fn update(
    pool: &SqlitePool,
    id: i64,
    input: &MaterialInput,
) -> Result<Material, AppError> {
    sqlx::query_as(
        "UPDATE materials
         SET name = ?, description = ?, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ?
         RETURNING id, name, description, is_active, created_at, updated_at",
    )
    .bind(&input.name)
    .bind(&input.description)
    .bind(id)
    .fetch_optional(pool)
    .await
    .map_err(|e| duplicate_name_or(e, &input.name))?
    .ok_or_else(|| not_found(id))
}

pub async fn set_active(pool: &SqlitePool, id: i64, active: bool) -> Result<Material, AppError> {
    sqlx::query_as(
        "UPDATE materials
         SET is_active = ?, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ?
         RETURNING id, name, description, is_active, created_at, updated_at",
    )
    .bind(active)
    .bind(id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| not_found(id))
}

fn not_found(id: i64) -> AppError {
    AppError::NotFound(format!("Material dengan id {id} tidak ditemukan."))
}

fn duplicate_name_or(e: sqlx::Error, name: &str) -> AppError {
    match &e {
        sqlx::Error::Database(db) if db.is_unique_violation() => {
            AppError::Conflict(format!("Material \"{name}\" sudah ada."))
        }
        _ => e.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::open_temp;

    fn input(name: &str) -> MaterialInput {
        MaterialInput {
            name: name.into(),
            description: "Bahan outdoor".into(),
        }
    }

    #[tokio::test]
    async fn create_returns_saved_active_material() {
        let (_dir, db) = open_temp().await;

        let m = create(&db.pool, &input("Vinyl 280")).await.unwrap();

        assert!(m.id > 0);
        assert_eq!(m.name, "Vinyl 280");
        assert_eq!(m.description, "Bahan outdoor");
        assert!(m.is_active);
        assert!(m.created_at.ends_with('Z'));
        assert_eq!(list(&db.pool).await.unwrap().len(), 1);
    }

    #[tokio::test]
    async fn duplicate_name_is_conflict_regardless_of_case() {
        let (_dir, db) = open_temp().await;
        create(&db.pool, &input("Vinyl 280")).await.unwrap();

        let err = create(&db.pool, &input("VINYL 280")).await.unwrap_err();

        assert!(matches!(err, AppError::Conflict(_)), "{err:?}");
    }

    #[tokio::test]
    async fn update_changes_fields_and_reports_missing_or_duplicate() {
        let (_dir, db) = open_temp().await;
        let vinyl = create(&db.pool, &input("Vinyl 280")).await.unwrap();
        create(&db.pool, &input("Albatros")).await.unwrap();

        let edited = update(
            &db.pool,
            vinyl.id,
            &MaterialInput {
                name: "Vinyl 340".into(),
                description: "Lebih tebal".into(),
            },
        )
        .await
        .unwrap();
        assert_eq!(
            (edited.name.as_str(), edited.description.as_str()),
            ("Vinyl 340", "Lebih tebal")
        );

        let missing = update(&db.pool, 9999, &input("X")).await.unwrap_err();
        assert!(matches!(missing, AppError::NotFound(_)));

        let duplicate = update(&db.pool, vinyl.id, &input("albatros"))
            .await
            .unwrap_err();
        assert!(matches!(duplicate, AppError::Conflict(_)));
    }

    #[tokio::test]
    async fn deactivated_materials_are_kept_and_listed_last() {
        let (_dir, db) = open_temp().await;
        let albatros = create(&db.pool, &input("Albatros")).await.unwrap();
        create(&db.pool, &input("Vinyl 280")).await.unwrap();

        let off = set_active(&db.pool, albatros.id, false).await.unwrap();
        assert!(!off.is_active);

        let names: Vec<_> = list(&db.pool)
            .await
            .unwrap()
            .into_iter()
            .map(|m| (m.name, m.is_active))
            .collect();
        assert_eq!(
            names,
            [
                ("Vinyl 280".to_string(), true),
                ("Albatros".to_string(), false)
            ]
        );

        assert!(
            set_active(&db.pool, albatros.id, true)
                .await
                .unwrap()
                .is_active
        );
        assert!(matches!(
            set_active(&db.pool, 9999, true).await.unwrap_err(),
            AppError::NotFound(_)
        ));
    }
}
