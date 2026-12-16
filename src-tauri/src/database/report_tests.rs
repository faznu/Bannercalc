//! Test laporan keuntungan terhadap SQLite sungguhan, termasuk batas tanggal WIB.

use std::str::FromStr;

use rust_decimal::Decimal;
use sqlx::SqlitePool;

use super::{finishing_types, inventory, materials, open_temp, orders, report, width_options};
use crate::commands::orders::save_order_for;
use crate::models::finishing::{FinishingUnit, ValidFinishingType};
use crate::models::inventory::ValidRollPurchase;
use crate::models::material::MaterialInput;
use crate::models::order::SaveOrderRequest;
use crate::models::pricing::{FinishingRequest, ItemQuoteRequest};
use crate::models::width_option::NewWidthOption;
use crate::validators::report::ReportPeriod;

/// Vinyl 280 3,2 m @ Rp48.000 (modal 30.000); mata ayam Rp500/titik (modal 200).
async fn seed(pool: &SqlitePool) -> (i64, i64) {
    let m = materials::create(
        pool,
        &MaterialInput {
            name: "Vinyl 280".into(),
            description: String::new(),
        },
    )
    .await
    .unwrap();
    let w = width_options::create(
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
    .unwrap();
    let f = finishing_types::create(
        pool,
        &ValidFinishingType {
            name: "Mata ayam".into(),
            unit: FinishingUnit::PerPoint,
            sell_price: Decimal::from(500),
            cost_price: Decimal::from(200),
        },
    )
    .await
    .unwrap();
    (w.id, f.id)
}

/// Simpan pesanan lalu set waktu pembuatannya (UTC) untuk menguji batas periode.
async fn order_at(pool: &SqlitePool, created_at_utc: &str, item: ItemQuoteRequest) -> i64 {
    let o = save_order_for(
        pool,
        &SaveOrderRequest {
            customer_name: String::new(),
            notes: String::new(),
            items: vec![item],
        },
    )
    .await
    .unwrap();
    sqlx::query("UPDATE orders SET created_at = ? WHERE id = ?")
        .bind(created_at_utc)
        .bind(o.id)
        .execute(pool)
        .await
        .unwrap();
    o.id
}

fn item(width: i64, l: &str, w: &str, qty: &str, fin: Option<(i64, &str)>) -> ItemQuoteRequest {
    ItemQuoteRequest {
        width_option_id: width,
        banner_length_m: l.into(),
        banner_width_m: w.into(),
        quantity: qty.into(),
        finishings: fin
            .map(|(id, q)| {
                vec![FinishingRequest {
                    finishing_type_id: id,
                    quantity_per_pcs: q.into(),
                }]
            })
            .unwrap_or_default(),
    }
}

fn period(from: &str, to: &str) -> ReportPeriod {
    ReportPeriod {
        from: from.into(),
        to: to.into(),
    }
}

#[tokio::test]
async fn period_follows_wib_midnight_and_excludes_cancelled_orders() {
    let (_dir, db) = open_temp().await;
    let (w, mata) = seed(&db.pool).await;
    // WIB 1 Des 23:59 → di luar 2 Des
    order_at(
        &db.pool,
        "2026-12-01T16:59:59.999Z",
        item(w, "1", "1", "1", None),
    )
    .await;
    // WIB 2 Des 00:00: 6 m × 48.000 + mata ayam 12 × 500 = 294.000 (modal 182.400)
    order_at(
        &db.pool,
        "2026-12-01T17:00:00.000Z",
        item(w, "2", "1", "3", Some((mata, "4"))),
    )
    .await;
    // WIB 2 Des 23:59, lalu dibatalkan
    let cancelled = order_at(
        &db.pool,
        "2026-12-02T16:59:59.999Z",
        item(w, "1", "1", "1", None),
    )
    .await;
    orders::cancel(&db.pool, cancelled).await.unwrap();
    // WIB 3 Des 00:00 → di luar 2 Des
    order_at(
        &db.pool,
        "2026-12-02T17:00:00.000Z",
        item(w, "1", "1", "1", None),
    )
    .await;

    let r = report::profit_report(&db.pool, &period("2026-12-02", "2026-12-02"))
        .await
        .unwrap();

    let s = &r.summary;
    assert_eq!((s.saved_orders, s.cancelled_orders), (1, 1));
    assert_eq!(s.revenue, "294000");
    assert_eq!(s.material_revenue, "288000");
    assert_eq!(s.finishing_revenue, "6000");
    assert_eq!(s.cost, "182400");
    assert_eq!(s.profit, "111600");
    assert_eq!(s.margin_percent.as_deref(), Some("37.96"));
    assert_eq!(r.by_day.len(), 1);
    assert_eq!(r.by_day[0].date, "2026-12-02");
    assert_eq!(r.by_material.len(), 1);
    assert_eq!(
        (
            r.by_material[0].length_m.as_str(),
            r.by_material[0].revenue.as_str()
        ),
        ("6", "288000")
    );
    assert_eq!(r.by_finishing.len(), 1);
    assert_eq!(
        (
            r.by_finishing[0].quantity.as_str(),
            r.by_finishing[0].revenue.as_str()
        ),
        ("12", "6000")
    );
    assert_eq!(r.orders.len(), 1);
}

#[tokio::test]
async fn multi_day_period_groups_by_wib_date() {
    let (_dir, db) = open_temp().await;
    let (w, _) = seed(&db.pool).await;
    order_at(
        &db.pool,
        "2026-12-01T16:59:59.999Z",
        item(w, "1", "1", "1", None),
    )
    .await;
    order_at(
        &db.pool,
        "2026-12-01T17:00:00.000Z",
        item(w, "1", "1", "2", None),
    )
    .await;
    order_at(
        &db.pool,
        "2026-12-02T17:00:00.000Z",
        item(w, "1", "1", "3", None),
    )
    .await;

    let r = report::profit_report(&db.pool, &period("2026-12-01", "2026-12-03"))
        .await
        .unwrap();

    let days: Vec<_> = r
        .by_day
        .iter()
        .map(|d| (d.date.as_str(), d.orders, d.revenue.as_str()))
        .collect();
    assert_eq!(
        days,
        [
            ("2026-12-01", 1, "48000"),
            ("2026-12-02", 1, "96000"),
            ("2026-12-03", 1, "144000"),
        ]
    );
    assert_eq!(r.summary.revenue, "288000");
}

#[tokio::test]
async fn includes_roll_purchases_in_period_and_current_stock_value() {
    let (_dir, db) = open_temp().await;
    let (w, _) = seed(&db.pool).await;
    for price in [1_500_000, 300_000] {
        inventory::record_purchase(
            &db.pool,
            &ValidRollPurchase {
                width_option_id: w,
                roll_count: 1,
                roll_length_m: Decimal::from(50),
                purchase_price: Decimal::from(price),
                notes: String::new(),
            },
        )
        .await
        .unwrap();
    }
    // Roll kedua dibeli bulan lalu.
    sqlx::query(
        "UPDATE inventory_rolls SET purchased_at = '2026-11-15T03:00:00.000Z' WHERE id = 2",
    )
    .execute(&db.pool)
    .await
    .unwrap();

    let today: String = sqlx::query_scalar("SELECT strftime('%Y-%m-%d', 'now', '+7 hours')")
        .fetch_one(&db.pool)
        .await
        .unwrap();
    let r = report::profit_report(&db.pool, &period(&today, &today))
        .await
        .unwrap();

    assert_eq!(r.inventory.rolls_purchased, 1);
    assert_eq!(r.inventory.purchase_total, "1500000");
    assert_eq!(r.inventory.current_stock_value, "1800000");
    assert_eq!(r.summary.margin_percent, None);
}
