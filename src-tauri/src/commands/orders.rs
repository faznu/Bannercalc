use sqlx::SqlitePool;
use tauri::State;

use crate::commands::order_quote::quote_order_for;
use crate::database::orders::{self, NewOrder};
use crate::database::{Database, inventory};
use crate::error::AppError;
use crate::models::order::{OrderDetail, OrderListQuery, OrderSummary, SaveOrderRequest};
use crate::models::pricing::ItemQuote;
use crate::validators::order::{clean_customer_name, clean_notes};

#[tauri::command]
pub async fn save_order(
    db: State<'_, Database>,
    request: SaveOrderRequest,
) -> Result<OrderDetail, AppError> {
    save_order_for(&db.pool, &request).await
}

#[tauri::command]
pub async fn list_orders(
    db: State<'_, Database>,
    query: OrderListQuery,
) -> Result<Vec<OrderSummary>, AppError> {
    orders::list(&db.pool, &query).await
}

#[tauri::command]
pub async fn get_order(db: State<'_, Database>, id: i64) -> Result<OrderDetail, AppError> {
    orders::get(&db.pool, id).await
}

#[tauri::command]
pub async fn cancel_order(db: State<'_, Database>, id: i64) -> Result<OrderDetail, AppError> {
    let order = orders::cancel(&db.pool, id).await?;
    log::info!("Pesanan dibatalkan: {}", order.order_number);
    Ok(order)
}

/// Simpan pesanan: Rust menghitung ulang semua item dari harga yang berlaku (angka dari
/// frontend tidak dipakai), lalu menulis pesanan + snapshot dalam satu transaksi.
pub async fn save_order_for(
    pool: &SqlitePool,
    request: &SaveOrderRequest,
) -> Result<OrderDetail, AppError> {
    let customer_name = clean_customer_name(&request.customer_name)?;
    let notes = clean_notes(&request.notes)?;
    if request.items.is_empty() {
        return Err(AppError::Validation("Pesanan belum berisi item.".into()));
    }

    let quote = quote_order_for(pool, &request.items).await?;
    let problems: Vec<String> = quote
        .items
        .iter()
        .enumerate()
        .filter_map(|(i, o)| o.error.as_ref().map(|e| format!("Item {}: {e}", i + 1)))
        .collect();
    if !problems.is_empty() {
        return Err(AppError::Validation(format!(
            "Pesanan belum bisa disimpan. {}",
            problems.join(" ")
        )));
    }
    let items: Vec<&ItemQuote> = quote
        .items
        .iter()
        .filter_map(|o| o.quote.as_ref())
        .collect();

    let mut tx = pool.begin_with("BEGIN IMMEDIATE").await?;
    let id = orders::insert(
        &mut tx,
        &NewOrder {
            customer_name: &customer_name,
            notes: &notes,
            material_total: &quote.material_total,
            finishing_total: &quote.finishing_total,
            grand_total: &quote.grand_total,
            cost_total: &quote.cost_total,
            items: &items,
        },
    )
    .await?;
    // Potong stok roll di transaksi yang sama: pesanan & stok tersimpan bersama atau tidak sama sekali.
    inventory::consume_for_order(&mut tx, id).await?;
    tx.commit().await?;

    let order = orders::get(pool, id).await?;
    log::info!(
        "Pesanan disimpan: {} total {}",
        order.order_number,
        order.grand_total
    );
    Ok(order)
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;
    use std::time::Duration;

    use rust_decimal::Decimal;

    use super::*;
    use crate::database::{finishing_types, materials, open_temp, width_options};
    use crate::models::finishing::{FinishingUnit, ValidFinishingType};
    use crate::models::material::MaterialInput;
    use crate::models::order::OrderStatus;
    use crate::models::pricing::{FinishingRequest, ItemQuoteRequest};
    use crate::models::width_option::{NewWidthOption, WidthOptionChanges};

    struct Seed {
        material: i64,
        width: i64,
        mata_ayam: i64,
    }

    /// Vinyl 280 3,2 m @ Rp48.000 (modal 30.000); mata ayam Rp500/titik (modal 200).
    async fn seed(pool: &SqlitePool) -> Seed {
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
        Seed {
            material: m.id,
            width: w.id,
            mata_ayam: f.id,
        }
    }

    fn item(width: i64, l: &str, w: &str, qty: &str, fin: &[(i64, &str)]) -> ItemQuoteRequest {
        ItemQuoteRequest {
            width_option_id: width,
            banner_length_m: l.into(),
            banner_width_m: w.into(),
            quantity: qty.into(),
            finishings: fin
                .iter()
                .map(|(id, q)| FinishingRequest {
                    finishing_type_id: *id,
                    quantity_per_pcs: (*q).into(),
                })
                .collect(),
        }
    }

    fn request(customer: &str, items: Vec<ItemQuoteRequest>) -> SaveOrderRequest {
        SaveOrderRequest {
            customer_name: customer.into(),
            notes: " ambil besok ".into(),
            items,
        }
    }

    async fn wib_date(pool: &SqlitePool) -> String {
        sqlx::query_scalar("SELECT strftime('%Y%m%d', 'now', '+7 hours')")
            .fetch_one(pool)
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn save_recomputes_in_rust_and_stores_snapshot() {
        let (_dir, db) = open_temp().await;
        let s = seed(&db.pool).await;

        let order = save_order_for(
            &db.pool,
            &request(
                "  Toko   Maju ",
                vec![
                    item(s.width, "2", "1", "3", &[(s.mata_ayam, "4")]),
                    item(s.width, "1", "1", "1", &[]),
                ],
            ),
        )
        .await
        .unwrap();

        let date = wib_date(&db.pool).await;
        assert_eq!(order.order_number, format!("BC-{date}-0001"));
        assert_eq!(order.customer_name, "Toko Maju");
        assert_eq!(order.notes, "ambil besok");
        assert_eq!(order.status, OrderStatus::Saved);
        // 6 m × 48.000 + 12 titik × 500 + 1 m × 48.000
        assert_eq!(order.material_total, "336000");
        assert_eq!(order.finishing_total, "6000");
        assert_eq!(order.grand_total, "342000");
        assert_eq!(order.cost_total, "212400");
        assert_eq!(order.profit, "129600");
        assert_eq!(order.items.len(), 2);
        let first = &order.items[0];
        assert_eq!(
            (
                first.material_name.as_str(),
                first.material_width_m.as_str(),
                first.material_length_m.as_str(),
                first.line_total.as_str()
            ),
            ("Vinyl 280", "3.2", "6", "294000")
        );
        assert_eq!(first.finishings.len(), 1);
        assert_eq!(first.finishings[0].quantity, "12");
        assert_eq!(first.finishings[0].subtotal, "6000");
        assert!(order.items[1].finishings.is_empty());
    }

    #[tokio::test]
    async fn order_numbers_increment_within_the_day() {
        let (_dir, db) = open_temp().await;
        let s = seed(&db.pool).await;
        let save = async || {
            save_order_for(
                &db.pool,
                &request("", vec![item(s.width, "1", "1", "1", &[])]),
            )
            .await
        };

        let a = save().await.unwrap();
        let b = save().await.unwrap();

        assert!(a.order_number.ends_with("-0001"), "{}", a.order_number);
        assert!(b.order_number.ends_with("-0002"), "{}", b.order_number);
    }

    #[tokio::test]
    async fn old_orders_keep_their_prices_after_master_data_changes() {
        let (_dir, db) = open_temp().await;
        let s = seed(&db.pool).await;
        let order = save_order_for(
            &db.pool,
            &request(
                "",
                vec![item(s.width, "2", "1", "3", &[(s.mata_ayam, "4")])],
            ),
        )
        .await
        .unwrap();
        std::thread::sleep(Duration::from_millis(3));

        // Ubah semua data master yang dipakai pesanan.
        width_options::update(
            &db.pool,
            s.width,
            &WidthOptionChanges {
                roll_length_m: Decimal::from(50),
                sell_price_per_m: Decimal::from(60_000),
                cost_price_per_m: Decimal::from(40_000),
            },
        )
        .await
        .unwrap();
        finishing_types::update(
            &db.pool,
            s.mata_ayam,
            &ValidFinishingType {
                name: "Mata ayam besar".into(),
                unit: FinishingUnit::PerPoint,
                sell_price: Decimal::from(900),
                cost_price: Decimal::from(300),
            },
        )
        .await
        .unwrap();
        materials::update(
            &db.pool,
            s.material,
            &MaterialInput {
                name: "Vinyl 340".into(),
                description: String::new(),
            },
        )
        .await
        .unwrap();

        let after = orders::get(&db.pool, order.id).await.unwrap();

        assert_eq!(after.grand_total, "294000");
        assert_eq!(after.items[0].material_name, "Vinyl 280");
        assert_eq!(after.items[0].sell_price_per_m, "48000");
        assert_eq!(after.items[0].finishings[0].finishing_name, "Mata ayam");
        assert_eq!(after.items[0].finishings[0].sell_price, "500");
    }

    #[tokio::test]
    async fn invalid_or_empty_order_is_rejected_and_nothing_is_written() {
        let (_dir, db) = open_temp().await;
        let s = seed(&db.pool).await;

        let err = save_order_for(
            &db.pool,
            &request(
                "",
                vec![
                    item(s.width, "2", "1", "3", &[]),
                    item(s.width, "1", "3,3", "1", &[]),
                ],
            ),
        )
        .await
        .unwrap_err();
        let AppError::Validation(msg) = err else {
            panic!("{err:?}")
        };
        assert_eq!(
            msg,
            "Pesanan belum bisa disimpan. Item 2: Lebar banner 3,3 m melebihi lebar bahan 3,2 m."
        );

        let empty = save_order_for(&db.pool, &request("", vec![])).await;
        assert!(matches!(empty, Err(AppError::Validation(_))));

        for table in ["orders", "order_items", "order_finishings"] {
            let count: i64 = sqlx::query_scalar(match table {
                "orders" => "SELECT COUNT(*) FROM orders",
                "order_items" => "SELECT COUNT(*) FROM order_items",
                _ => "SELECT COUNT(*) FROM order_finishings",
            })
            .fetch_one(&db.pool)
            .await
            .unwrap();
            assert_eq!(count, 0, "{table}");
        }
    }

    #[tokio::test]
    async fn list_search_status_filter_and_cancel() {
        let (_dir, db) = open_temp().await;
        let s = seed(&db.pool).await;
        let maju = save_order_for(
            &db.pool,
            &request("Toko Maju", vec![item(s.width, "1", "1", "1", &[])]),
        )
        .await
        .unwrap();
        save_order_for(
            &db.pool,
            &request("Budi", vec![item(s.width, "1", "1", "2", &[])]),
        )
        .await
        .unwrap();

        let all = orders::list(&db.pool, &OrderListQuery::default())
            .await
            .unwrap();
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].customer_name, "Budi", "terbaru di atas");
        assert_eq!(all[0].item_count, 1);

        let found = orders::list(
            &db.pool,
            &OrderListQuery {
                search: "MAJU".into(),
                status: None,
            },
        )
        .await
        .unwrap();
        assert_eq!(found.len(), 1);
        let by_number = orders::list(
            &db.pool,
            &OrderListQuery {
                search: maju.order_number.clone(),
                status: None,
            },
        )
        .await
        .unwrap();
        assert_eq!(by_number.len(), 1);

        let cancelled = orders::cancel(&db.pool, maju.id).await.unwrap();
        assert_eq!(cancelled.status, OrderStatus::Cancelled);
        assert!(cancelled.cancelled_at.is_some());
        assert_eq!(
            cancelled.grand_total, maju.grand_total,
            "data tetap tersimpan"
        );

        let only_cancelled = orders::list(
            &db.pool,
            &OrderListQuery {
                search: String::new(),
                status: Some(OrderStatus::Cancelled),
            },
        )
        .await
        .unwrap();
        assert_eq!(only_cancelled.len(), 1);
        assert_eq!(only_cancelled[0].id, maju.id);

        assert!(matches!(
            orders::cancel(&db.pool, maju.id).await,
            Err(AppError::Conflict(_))
        ));
        assert!(matches!(
            orders::cancel(&db.pool, 999).await,
            Err(AppError::NotFound(_))
        ));
        assert!(matches!(
            orders::get(&db.pool, 999).await,
            Err(AppError::NotFound(_))
        ));
    }
}
