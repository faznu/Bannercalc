//! Test alur stok roll bersama pesanan, terhadap SQLite sungguhan.

use std::str::FromStr;

use rust_decimal::Decimal;
use sqlx::SqlitePool;

use super::{inventory, materials, open_temp, orders, width_options};
use crate::commands::orders::save_order_for;
use crate::error::AppError;
use crate::models::inventory::{MovementType, ValidRollPurchase, WidthStock};
use crate::models::material::MaterialInput;
use crate::models::order::{OrderDetail, SaveOrderRequest};
use crate::models::pricing::ItemQuoteRequest;
use crate::models::width_option::NewWidthOption;

/// Vinyl 280 lebar 3,2 m, roll standar 50 m, Rp48.000/m. Mengembalikan id lebar.
async fn seed(pool: &SqlitePool) -> i64 {
    let m = materials::create(
        pool,
        &MaterialInput {
            name: "Vinyl 280".into(),
            description: String::new(),
        },
    )
    .await
    .unwrap();
    width_options::create(
        pool,
        m.id,
        &NewWidthOption {
            width_m: Decimal::from_str("3.2").unwrap(),
            roll_length_m: Decimal::from(50),
            sell_price_per_m: Decimal::from(48_000),
            cost_price_per_m: Decimal::from(30_000),
        },
    )
    .await
    .unwrap()
    .id
}

async fn buy(pool: &SqlitePool, width: i64, count: u32, length: i64, price: i64) -> String {
    inventory::record_purchase(
        pool,
        &ValidRollPurchase {
            width_option_id: width,
            roll_count: count,
            roll_length_m: Decimal::from(length),
            purchase_price: Decimal::from(price),
            notes: String::new(),
        },
    )
    .await
    .unwrap()
    .fulfilled_shortage_m
}

/// Pesanan 1 item: banner `length` m × 1 m, 1 PCS → butuh `length` m bahan.
async fn order(pool: &SqlitePool, width: i64, length: &str) -> OrderDetail {
    save_order_for(
        pool,
        &SaveOrderRequest {
            customer_name: String::new(),
            notes: String::new(),
            items: vec![ItemQuoteRequest {
                width_option_id: width,
                banner_length_m: length.into(),
                banner_width_m: "1".into(),
                quantity: "1".into(),
                finishings: vec![],
            }],
        },
    )
    .await
    .unwrap()
}

async fn stock(pool: &SqlitePool, width: i64) -> WidthStock {
    inventory::overview(pool)
        .await
        .unwrap()
        .into_iter()
        .find(|s| s.width_option_id == width)
        .unwrap()
}

async fn roll_remaining(pool: &SqlitePool, width: i64) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT remaining_length_m FROM inventory_rolls WHERE width_option_id = ? ORDER BY id",
    )
    .bind(width)
    .fetch_all(pool)
    .await
    .unwrap()
}

#[tokio::test]
async fn untracked_width_does_not_touch_stock_or_record_shortage() {
    let (_dir, db) = open_temp().await;
    let width = seed(&db.pool).await;

    order(&db.pool, width, "6").await;

    let s = stock(&db.pool, width).await;
    assert!(!s.tracked);
    assert_eq!(
        (s.remaining_m.as_str(), s.open_shortage_m.as_str()),
        ("0", "0")
    );
    let shortages: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM inventory_shortages")
        .fetch_one(&db.pool)
        .await
        .unwrap();
    assert_eq!(shortages, 0);
}

#[tokio::test]
async fn purchase_creates_rolls_movements_and_stock_value() {
    let (_dir, db) = open_temp().await;
    let width = seed(&db.pool).await;

    buy(&db.pool, width, 2, 50, 1_500_000).await;

    let s = stock(&db.pool, width).await;
    assert!(s.tracked);
    assert_eq!(s.roll_count, 2);
    assert_eq!(s.remaining_m, "100");
    assert_eq!(s.stock_value, "3000000");
    assert_eq!(s.rolls_to_buy, 0);
    let detail = inventory::width_detail(&db.pool, width).await.unwrap();
    assert_eq!(detail.movements.len(), 2);
    assert!(
        detail
            .movements
            .iter()
            .all(|m| m.movement_type == MovementType::Purchase && m.length_m == "50")
    );
}

#[tokio::test]
async fn order_consumes_oldest_roll_first_across_rolls() {
    let (_dir, db) = open_temp().await;
    let width = seed(&db.pool).await;
    buy(&db.pool, width, 1, 10, 300_000).await; // roll lama, sisa sedikit
    buy(&db.pool, width, 1, 50, 1_500_000).await;

    let o = order(&db.pool, width, "12").await;

    assert_eq!(roll_remaining(&db.pool, width).await, ["0", "48"]);
    assert!(o.stock_shortages.is_empty());
    let usage: Vec<(i64, String)> = sqlx::query_as(
        "SELECT roll_id, length_m FROM inventory_movements WHERE movement_type = 'usage' ORDER BY id",
    )
    .fetch_all(&db.pool)
    .await
    .unwrap();
    assert_eq!(usage, [(1, "10".to_string()), (2, "2".to_string())]);
    let s = stock(&db.pool, width).await;
    assert_eq!((s.roll_count, s.remaining_m.as_str()), (1, "48"));
    // 48 m dari roll Rp1.500.000/50 m = Rp1.440.000
    assert_eq!(s.stock_value, "1440000");
}

#[tokio::test]
async fn shortage_is_recorded_then_fulfilled_by_next_purchase() {
    let (_dir, db) = open_temp().await;
    let width = seed(&db.pool).await;
    buy(&db.pool, width, 1, 5, 150_000).await;

    let o = order(&db.pool, width, "12").await;

    // Harga ke pelanggan tetap dari harga per meter, bukan harga roll.
    assert_eq!(o.grand_total, "576000");
    assert_eq!(o.stock_shortages.len(), 1);
    assert_eq!(o.stock_shortages[0].remaining_m, "7");
    assert_eq!(o.stock_shortages[0].rolls_to_buy, 1);
    let s = stock(&db.pool, width).await;
    assert_eq!(
        (
            s.remaining_m.as_str(),
            s.open_shortage_m.as_str(),
            s.rolls_to_buy
        ),
        ("0", "7", 1)
    );

    let fulfilled = buy(&db.pool, width, 1, 50, 1_500_000).await;

    assert_eq!(fulfilled, "7");
    assert_eq!(roll_remaining(&db.pool, width).await, ["0", "43"]);
    let after = orders::get(&db.pool, o.id).await.unwrap();
    assert!(after.stock_shortages.is_empty());
    let s = stock(&db.pool, width).await;
    assert_eq!((s.open_shortage_m.as_str(), s.rolls_to_buy), ("0", 0));
    let status: String = sqlx::query_scalar("SELECT status FROM inventory_shortages")
        .fetch_one(&db.pool)
        .await
        .unwrap();
    assert_eq!(status, "fulfilled");
}

#[tokio::test]
async fn cancel_returns_stock_and_cancels_open_shortage() {
    let (_dir, db) = open_temp().await;
    let width = seed(&db.pool).await;
    buy(&db.pool, width, 1, 10, 300_000).await;
    let o = order(&db.pool, width, "12").await;
    assert_eq!(roll_remaining(&db.pool, width).await, ["0"]);

    orders::cancel(&db.pool, o.id).await.unwrap();

    assert_eq!(roll_remaining(&db.pool, width).await, ["10"]);
    let reversal: Vec<String> = sqlx::query_scalar(
        "SELECT length_m FROM inventory_movements WHERE movement_type = 'reversal'",
    )
    .fetch_all(&db.pool)
    .await
    .unwrap();
    assert_eq!(reversal, ["10"]);
    let status: String = sqlx::query_scalar("SELECT status FROM inventory_shortages")
        .fetch_one(&db.pool)
        .await
        .unwrap();
    assert_eq!(status, "cancelled");
    let s = stock(&db.pool, width).await;
    assert_eq!(
        (s.remaining_m.as_str(), s.open_shortage_m.as_str()),
        ("10", "0")
    );
}

#[tokio::test]
async fn stock_returned_by_cancel_fills_another_orders_shortage() {
    let (_dir, db) = open_temp().await;
    let width = seed(&db.pool).await;
    buy(&db.pool, width, 1, 10, 300_000).await;
    let a = order(&db.pool, width, "6").await; // roll sisa 4
    let b = order(&db.pool, width, "6").await; // ambil 4, kurang 2
    assert_eq!(
        orders::get(&db.pool, b.id).await.unwrap().stock_shortages[0].remaining_m,
        "2"
    );

    orders::cancel(&db.pool, a.id).await.unwrap(); // 6 kembali, 2 langsung untuk B

    assert_eq!(roll_remaining(&db.pool, width).await, ["4"]);
    assert!(
        orders::get(&db.pool, b.id)
            .await
            .unwrap()
            .stock_shortages
            .is_empty()
    );
    let detail = inventory::width_detail(&db.pool, width).await.unwrap();
    assert!(detail.open_shortages.is_empty());
    assert_eq!(detail.movements[0].movement_type, MovementType::Usage);
    assert_eq!(
        detail.movements[0].order_number.as_deref(),
        Some(b.order_number.as_str())
    );
}

#[tokio::test]
async fn width_detail_lists_rolls_fifo_movements_and_shortages() {
    let (_dir, db) = open_temp().await;
    let width = seed(&db.pool).await;
    buy(&db.pool, width, 1, 5, 150_000).await;
    let o = order(&db.pool, width, "8").await;

    let d = inventory::width_detail(&db.pool, width).await.unwrap();

    assert_eq!(d.rolls.len(), 1);
    assert_eq!(d.rolls[0].remaining_length_m, "0");
    assert_eq!(d.rolls[0].stock_value, "0");
    assert_eq!(d.open_shortages.len(), 1);
    assert_eq!(d.open_shortages[0].order_number, o.order_number);
    assert_eq!(d.open_shortages[0].remaining_m, "3");
    // terbaru dulu: usage lalu purchase
    let types: Vec<_> = d.movements.iter().map(|m| m.movement_type).collect();
    assert_eq!(types, [MovementType::Usage, MovementType::Purchase]);
    assert_eq!(d.stock.rolls_to_buy, 1);
}

#[tokio::test]
async fn purchase_for_unknown_width_writes_nothing() {
    let (_dir, db) = open_temp().await;
    seed(&db.pool).await;

    let err = inventory::record_purchase(
        &db.pool,
        &ValidRollPurchase {
            width_option_id: 999,
            roll_count: 1,
            roll_length_m: Decimal::from(50),
            purchase_price: Decimal::from(1),
            notes: String::new(),
        },
    )
    .await
    .unwrap_err();

    assert!(matches!(err, AppError::NotFound(_)));
    let rolls: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM inventory_rolls")
        .fetch_one(&db.pool)
        .await
        .unwrap();
    assert_eq!(rolls, 0);
    assert!(matches!(
        inventory::width_detail(&db.pool, 999).await,
        Err(AppError::NotFound(_))
    ));
}
