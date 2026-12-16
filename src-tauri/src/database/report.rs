//! Data laporan keuntungan. Periode = tanggal WIB (UTC+7) inklusif; timestamp di database UTC.
//! Semua angka dari snapshot pesanan; penjumlahan dilakukan di `engine::report` (Decimal).

use rust_decimal::Decimal;
use sqlx::SqlitePool;

use crate::database::inventory;
use crate::engine::report::{FinishingFact, InventoryFacts, ItemFact, OrderFact, build_report};
use crate::error::AppError;
use crate::models::decimal::parse_stored;
use crate::models::finishing::FinishingUnit;
use crate::models::order::OrderStatus;
use crate::models::report::ProfitReport;
use crate::validators::report::ReportPeriod;

// ?1 = tanggal awal WIB, ?2 = tanggal akhir WIB (inklusif) → rentang UTC [awal-7j, akhir+1h-7j).
// Ditulis ulang di tiap query karena sqlx hanya menerima SQL statis.

#[derive(sqlx::FromRow)]
struct OrderRowDb {
    order_number: String,
    created_at: String,
    wib_date: String,
    wib_time: String,
    customer_name: String,
    status: OrderStatus,
    grand_total: String,
    material_total: String,
    finishing_total: String,
    cost_total: String,
}

pub async fn profit_report(
    pool: &SqlitePool,
    period: &ReportPeriod,
) -> Result<ProfitReport, AppError> {
    let order_rows: Vec<OrderRowDb> = sqlx::query_as(
        "SELECT order_number, created_at,
                strftime('%Y-%m-%d', created_at, '+7 hours') AS wib_date,
                strftime('%d-%m-%Y %H:%M', created_at, '+7 hours') AS wib_time,
                customer_name, status, grand_total, material_total, finishing_total, cost_total
         FROM orders
         WHERE created_at >= strftime('%Y-%m-%dT%H:%M:%fZ', ?1, '-7 hours')
           AND created_at <  strftime('%Y-%m-%dT%H:%M:%fZ', ?2, '+1 day', '-7 hours')
         ORDER BY created_at, id",
    )
    .bind(&period.from)
    .bind(&period.to)
    .fetch_all(pool)
    .await?;
    let mut orders = Vec::with_capacity(order_rows.len());
    for o in order_rows {
        orders.push(OrderFact {
            cancelled: o.status == OrderStatus::Cancelled,
            grand_total: parse_stored(&o.grand_total)?,
            material_total: parse_stored(&o.material_total)?,
            finishing_total: parse_stored(&o.finishing_total)?,
            cost_total: parse_stored(&o.cost_total)?,
            order_number: o.order_number,
            created_at: o.created_at,
            wib_date: o.wib_date,
            wib_time: o.wib_time,
            customer_name: o.customer_name,
        });
    }

    let item_rows: Vec<(String, String, String, String, String)> = sqlx::query_as(
        "SELECT i.material_name, i.material_width_m, i.material_length_m, i.material_subtotal, i.material_cost
         FROM order_items i JOIN orders o ON o.id = i.order_id
         WHERE o.status = 'saved'
           AND o.created_at >= strftime('%Y-%m-%dT%H:%M:%fZ', ?1, '-7 hours')
           AND o.created_at <  strftime('%Y-%m-%dT%H:%M:%fZ', ?2, '+1 day', '-7 hours')",
    )
    .bind(&period.from)
    .bind(&period.to)
    .fetch_all(pool)
    .await?;
    let mut items = Vec::with_capacity(item_rows.len());
    for (name, width, length, revenue, cost) in item_rows {
        items.push(ItemFact {
            material_name: name,
            width_m: width,
            length_m: parse_stored(&length)?,
            revenue: parse_stored(&revenue)?,
            cost: parse_stored(&cost)?,
        });
    }

    let finishing_rows: Vec<(String, FinishingUnit, String, String, String)> = sqlx::query_as(
        "SELECT f.finishing_name, f.unit, f.quantity, f.subtotal, f.cost_subtotal
         FROM order_finishings f
         JOIN order_items i ON i.id = f.order_item_id
         JOIN orders o ON o.id = i.order_id
         WHERE o.status = 'saved'
           AND o.created_at >= strftime('%Y-%m-%dT%H:%M:%fZ', ?1, '-7 hours')
           AND o.created_at <  strftime('%Y-%m-%dT%H:%M:%fZ', ?2, '+1 day', '-7 hours')",
    )
    .bind(&period.from)
    .bind(&period.to)
    .fetch_all(pool)
    .await?;
    let mut finishings = Vec::with_capacity(finishing_rows.len());
    for (name, unit, qty, revenue, cost) in finishing_rows {
        finishings.push(FinishingFact {
            name,
            unit,
            quantity: parse_stored(&qty)?,
            revenue: parse_stored(&revenue)?,
            cost: parse_stored(&cost)?,
        });
    }

    let purchase_rows: Vec<String> = sqlx::query_scalar(
        "SELECT purchase_price FROM inventory_rolls
         WHERE purchased_at >= strftime('%Y-%m-%dT%H:%M:%fZ', ?1, '-7 hours')
           AND purchased_at <  strftime('%Y-%m-%dT%H:%M:%fZ', ?2, '+1 day', '-7 hours')",
    )
    .bind(&period.from)
    .bind(&period.to)
    .fetch_all(pool)
    .await?;
    let mut roll_purchase_prices = Vec::with_capacity(purchase_rows.len());
    for p in purchase_rows {
        roll_purchase_prices.push(parse_stored(&p)?);
    }
    let mut current_stock_value = Decimal::ZERO;
    for s in inventory::overview(pool).await? {
        current_stock_value += parse_stored(&s.stock_value)?;
    }

    let generated_at: String =
        sqlx::query_scalar("SELECT strftime('%d-%m-%Y %H:%M', 'now', '+7 hours')")
            .fetch_one(pool)
            .await?;
    build_report(
        &period.from,
        &period.to,
        &generated_at,
        &orders,
        &items,
        &finishings,
        &InventoryFacts {
            roll_purchase_prices,
            current_stock_value,
        },
    )
}
