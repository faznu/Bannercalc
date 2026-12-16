//! Test aturan integritas di skema (migrasi 0002). Aturan ini adalah pertahanan terakhir
//! bila ada bug di Rust, jadi dipastikan benar-benar ditegakkan SQLite.

use sqlx::SqlitePool;

use super::open_temp;

async fn exec(pool: &SqlitePool, sql: &'static str) -> Result<(), sqlx::Error> {
    sqlx::query(sql).execute(pool).await.map(|_| ())
}

/// Material id 1 + lebar 3.2 m (id 1) + order id 1.
async fn seed(pool: &SqlitePool) {
    exec(
        pool,
        "INSERT INTO materials (id, name) VALUES (1, 'Vinyl 280')",
    )
    .await
    .unwrap();
    exec(
        pool,
        "INSERT INTO material_width_options (id, material_id, width_m, roll_length_m) VALUES (1, 1, '3.2', '50')",
    )
    .await
    .unwrap();
    exec(
        pool,
        "INSERT INTO orders (id, order_number, material_total, finishing_total, grand_total, cost_total)
         VALUES (1, 'ORD-0001', '288000', '0', '288000', '200000')",
    )
    .await
    .unwrap();
}

#[tokio::test]
/// 10 tabel spesifikasi + `inventory_shortages` (migrasi 0003, Phase 7).
async fn all_spec_tables_and_shortages_exist() {
    let (_dir, db) = open_temp().await;

    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE '\\_%' ESCAPE '\\' ORDER BY name",
    )
    .fetch_all(&db.pool)
    .await
    .unwrap();

    assert_eq!(
        tables,
        [
            "app_settings",
            "finishing_types",
            "inventory_movements",
            "inventory_rolls",
            "inventory_shortages",
            "material_prices",
            "material_width_options",
            "materials",
            "order_finishings",
            "order_items",
            "orders",
        ]
    );
}

#[tokio::test]
async fn foreign_keys_reject_missing_parent_and_block_delete() {
    let (_dir, db) = open_temp().await;
    seed(&db.pool).await;

    let orphan = exec(
        &db.pool,
        "INSERT INTO material_width_options (material_id, width_m, roll_length_m) VALUES (999, '1', '50')",
    )
    .await;
    assert!(orphan.is_err(), "lebar tanpa material harus ditolak");

    let delete = exec(&db.pool, "DELETE FROM materials WHERE id = 1").await;
    assert!(delete.is_err(), "material yang dipakai tidak boleh dihapus");
}

#[tokio::test]
async fn decimal_columns_accept_only_non_negative_plain_decimals() {
    let (_dir, db) = open_temp().await;
    exec(
        &db.pool,
        "INSERT INTO materials (id, name) VALUES (1, 'Vinyl 280')",
    )
    .await
    .unwrap();

    for bad in [
        "3,2", "-1", "abc", "1.", ".5", "1.2.3", "", "0", "1e3", " 1",
    ] {
        let result = sqlx::query(
            "INSERT INTO material_width_options (material_id, width_m, roll_length_m) VALUES (1, ?, '50')",
        )
        .bind(bad)
        .execute(&db.pool)
        .await;
        assert!(result.is_err(), "lebar {bad:?} seharusnya ditolak");
    }
    for good in ["3.2", "1", "0.5", "10.25"] {
        sqlx::query(
            "INSERT INTO material_width_options (material_id, width_m, roll_length_m) VALUES (1, ?, '50')",
        )
        .bind(good)
        .execute(&db.pool)
        .await
        .unwrap_or_else(|e| panic!("lebar {good:?} seharusnya diterima: {e}"));
    }
}

#[tokio::test]
async fn width_option_is_unique_per_material() {
    let (_dir, db) = open_temp().await;
    seed(&db.pool).await;

    let duplicate = exec(
        &db.pool,
        "INSERT INTO material_width_options (material_id, width_m, roll_length_m) VALUES (1, '3.2', '30')",
    )
    .await;

    assert!(duplicate.is_err());
}

#[tokio::test]
async fn order_item_banner_cannot_be_wider_than_material() {
    let (_dir, db) = open_temp().await;
    seed(&db.pool).await;
    let insert = "INSERT INTO order_items (order_id, material_id, width_option_id, material_name, material_width_m,
            sell_price_per_m, cost_price_per_m, banner_length_m, banner_width_m, quantity, material_length_m,
            material_subtotal, material_cost, finishing_subtotal, finishing_cost, line_total)
         VALUES (1, 1, 1, 'Vinyl 280', '3.2', '48000', '30000', '2', ?, 3, '6', '288000', '180000', '0', '0', '288000')";

    let too_wide = sqlx::query(insert).bind("3.3").execute(&db.pool).await;
    assert!(too_wide.is_err());

    let exact = sqlx::query(insert).bind("3.2").execute(&db.pool).await;
    assert!(exact.is_ok(), "{exact:?}");
}

#[tokio::test]
async fn cancelled_order_requires_cancelled_at() {
    let (_dir, db) = open_temp().await;
    seed(&db.pool).await;

    let without_time = exec(
        &db.pool,
        "UPDATE orders SET status = 'cancelled' WHERE id = 1",
    )
    .await;
    assert!(without_time.is_err());

    let with_time = exec(
        &db.pool,
        "UPDATE orders SET status = 'cancelled', cancelled_at = '2026-12-16T00:00:00.000Z' WHERE id = 1",
    )
    .await;
    assert!(with_time.is_ok(), "{with_time:?}");
}

#[tokio::test]
async fn stock_movements_follow_type_rules() {
    let (_dir, db) = open_temp().await;
    seed(&db.pool).await;
    exec(
        &db.pool,
        "INSERT INTO inventory_rolls (id, width_option_id, roll_length_m, remaining_length_m, purchase_price)
         VALUES (1, 1, '50', '50', '1500000')",
    )
    .await
    .unwrap();

    let purchase = exec(
        &db.pool,
        "INSERT INTO inventory_movements (roll_id, movement_type, length_m) VALUES (1, 'purchase', '50')",
    )
    .await;
    assert!(purchase.is_ok(), "{purchase:?}");

    let usage_without_order = exec(
        &db.pool,
        "INSERT INTO inventory_movements (roll_id, movement_type, length_m) VALUES (1, 'usage', '6')",
    )
    .await;
    assert!(
        usage_without_order.is_err(),
        "pemakaian wajib menunjuk item pesanan"
    );

    let remaining_above_roll = exec(
        &db.pool,
        "UPDATE inventory_rolls SET remaining_length_m = '51' WHERE id = 1",
    )
    .await;
    assert!(
        remaining_above_roll.is_err(),
        "sisa tidak boleh melebihi panjang roll"
    );
}

#[tokio::test]
async fn schema_has_no_foreign_key_violations_after_seed() {
    let (_dir, db) = open_temp().await;
    seed(&db.pool).await;

    let violations: Vec<(String,)> =
        sqlx::query_as("SELECT \"table\" FROM pragma_foreign_key_check")
            .fetch_all(&db.pool)
            .await
            .unwrap();

    assert!(violations.is_empty(), "{violations:?}");
}

#[tokio::test]
async fn shortage_status_must_match_remaining_length() {
    let (_dir, db) = open_temp().await;
    seed(&db.pool).await;
    exec(
        &db.pool,
        "INSERT INTO order_items (id, order_id, material_id, width_option_id, material_name, material_width_m,
            sell_price_per_m, cost_price_per_m, banner_length_m, banner_width_m, quantity, material_length_m,
            material_subtotal, material_cost, finishing_subtotal, finishing_cost, line_total)
         VALUES (1, 1, 1, 1, 'Vinyl 280', '3.2', '48000', '30000', '2', '1', 3, '6', '288000', '180000', '0', '0', '288000')",
    )
    .await
    .unwrap();
    let insert = "INSERT INTO inventory_shortages (order_item_id, width_option_id, shortage_m, remaining_m, status)
                  VALUES (1, 1, '6', ?, ?)";
    let try_insert = async |remaining: &str, status: &str| {
        sqlx::query(insert)
            .bind(remaining)
            .bind(status)
            .execute(&db.pool)
            .await
    };

    assert!(try_insert("6", "open").await.is_ok());
    assert!(try_insert("0", "fulfilled").await.is_ok());
    assert!(try_insert("2", "cancelled").await.is_ok());
    assert!(
        try_insert("0", "open").await.is_err(),
        "open wajib punya sisa"
    );
    assert!(
        try_insert("1", "fulfilled").await.is_err(),
        "fulfilled wajib sisa 0"
    );
    assert!(
        try_insert("7", "open").await.is_err(),
        "sisa tidak boleh melebihi kekurangan"
    );
}
