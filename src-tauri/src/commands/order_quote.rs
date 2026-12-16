use sqlx::SqlitePool;
use tauri::State;

use crate::commands::pricing::quote_item_for;
use crate::database::Database;
use crate::engine::order::{ItemAmounts, order_totals};
use crate::error::AppError;
use crate::models::decimal::{canonical, parse_stored};
use crate::models::pricing::{ItemQuote, ItemQuoteOutcome, ItemQuoteRequest, OrderQuote};

/// Batas jumlah item dalam satu pesanan.
pub const MAX_ITEMS_PER_ORDER: usize = 50;

/// Hitung pesanan multi-item untuk kalkulator (real-time). Total dihitung di Rust.
#[tauri::command]
pub async fn quote_order(
    db: State<'_, Database>,
    items: Vec<ItemQuoteRequest>,
) -> Result<OrderQuote, AppError> {
    quote_order_for(&db.pool, &items).await
}

pub async fn quote_order_for(
    pool: &SqlitePool,
    items: &[ItemQuoteRequest],
) -> Result<OrderQuote, AppError> {
    if items.len() > MAX_ITEMS_PER_ORDER {
        return Err(AppError::Validation(format!(
            "Maksimal {MAX_ITEMS_PER_ORDER} item per pesanan."
        )));
    }
    let mut outcomes = Vec::with_capacity(items.len());
    let mut amounts = Vec::with_capacity(items.len());
    for item in items {
        match quote_item_for(pool, item).await {
            Ok(q) => {
                amounts.push(amounts_of(&q)?);
                outcomes.push(ItemQuoteOutcome {
                    quote: Some(q),
                    error: None,
                });
            }
            // Kesalahan input per item ditampilkan di item itu; kesalahan sistem menghentikan hitungan.
            Err(e @ (AppError::Validation(_) | AppError::NotFound(_))) => {
                outcomes.push(ItemQuoteOutcome {
                    quote: None,
                    error: Some(e),
                });
            }
            Err(e) => return Err(e),
        }
    }
    let totals = order_totals(&amounts)?;
    let valid_items = amounts.len() as u32;
    Ok(OrderQuote {
        invalid_items: outcomes.len() as u32 - valid_items,
        valid_items,
        items: outcomes,
        material_total: canonical(totals.material_total),
        finishing_total: canonical(totals.finishing_total),
        grand_total: canonical(totals.grand_total),
        cost_total: canonical(totals.cost_total),
        profit: canonical(totals.profit),
    })
}

fn amounts_of(q: &ItemQuote) -> Result<ItemAmounts, AppError> {
    Ok(ItemAmounts {
        material_subtotal: parse_stored(&q.material.material_subtotal)?,
        finishing_subtotal: parse_stored(&q.finishing_subtotal)?,
        line_total: parse_stored(&q.line_total)?,
        line_cost: parse_stored(&q.line_cost)?,
    })
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use rust_decimal::Decimal;

    use super::*;
    use crate::database::{finishing_types, materials, open_temp, width_options};
    use crate::models::finishing::{FinishingUnit, ValidFinishingType};
    use crate::models::material::MaterialInput;
    use crate::models::pricing::FinishingRequest;
    use crate::models::width_option::NewWidthOption;

    /// Vinyl 280: 3,2 m @ Rp48.000 (modal 30.000), 2,2 m @ Rp35.000 (modal 22.000);
    /// mata ayam Rp500/titik (modal 200). Mengembalikan (lebar 3,2, lebar 2,2, mata ayam).
    async fn seed(pool: &SqlitePool) -> (i64, i64, i64) {
        let m = materials::create(
            pool,
            &MaterialInput {
                name: "Vinyl 280".into(),
                description: String::new(),
            },
        )
        .await
        .unwrap();
        let mut widths = Vec::new();
        for (w, sell, cost) in [("3.2", 48_000, 30_000), ("2.2", 35_000, 22_000)] {
            widths.push(
                width_options::create(
                    pool,
                    m.id,
                    &NewWidthOption {
                        width_m: Decimal::from_str(w).unwrap(),
                        roll_length_m: Decimal::from(50),
                        sell_price_per_m: Decimal::from(sell),
                        cost_price_per_m: Decimal::from(cost),
                    },
                )
                .await
                .unwrap()
                .id,
            );
        }
        let mata = finishing_types::create(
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
        (widths[0], widths[1], mata.id)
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

    #[tokio::test]
    async fn totals_sum_all_items_in_rust() {
        let (_dir, db) = open_temp().await;
        let (w32, w22, mata) = seed(&db.pool).await;

        let q = quote_order_for(
            &db.pool,
            &[
                // 6 m × 48.000 = 288.000 + mata ayam 12 × 500 = 6.000
                item(w32, "2", "1", "3", &[(mata, "4")]),
                // 3 m × 35.000 = 105.000
                item(w22, "1,5", "2", "2", &[]),
            ],
        )
        .await
        .unwrap();

        assert_eq!((q.valid_items, q.invalid_items), (2, 0));
        assert_eq!(q.material_total, "393000");
        assert_eq!(q.finishing_total, "6000");
        assert_eq!(q.grand_total, "399000");
        // modal: 6 × 30.000 + 12 × 200 + 3 × 22.000 = 180.000 + 2.400 + 66.000
        assert_eq!(q.cost_total, "248400");
        assert_eq!(q.profit, "150600");
    }

    #[tokio::test]
    async fn invalid_item_is_reported_without_blocking_others() {
        let (_dir, db) = open_temp().await;
        let (w32, w22, _) = seed(&db.pool).await;

        let q = quote_order_for(
            &db.pool,
            &[
                item(w32, "2", "1", "3", &[]),
                // lebar banner 3 m melebihi bahan 2,2 m
                item(w22, "1", "3", "1", &[]),
                item(999, "1", "1", "1", &[]),
            ],
        )
        .await
        .unwrap();

        assert_eq!((q.valid_items, q.invalid_items), (1, 2));
        assert_eq!(q.grand_total, "288000");
        assert!(q.items[0].quote.is_some());
        assert!(matches!(q.items[1].error, Some(AppError::Validation(_))));
        assert!(matches!(q.items[2].error, Some(AppError::NotFound(_))));

        // Bentuk JSON yang diterima frontend.
        let json = serde_json::to_value(&q).unwrap();
        assert_eq!(json["items"][1]["quote"], serde_json::Value::Null);
        assert_eq!(json["items"][1]["error"]["code"], "VALIDATION");
        assert_eq!(
            json["items"][1]["error"]["message"],
            "Lebar banner 3 m melebihi lebar bahan 2,2 m."
        );
        assert_eq!(json["items"][0]["quote"]["lineTotal"], "288000");
    }

    #[tokio::test]
    async fn empty_order_is_zero_and_too_many_items_is_rejected() {
        let (_dir, db) = open_temp().await;
        let (w32, _, _) = seed(&db.pool).await;

        let empty = quote_order_for(&db.pool, &[]).await.unwrap();
        assert_eq!(empty.grand_total, "0");

        let many: Vec<_> = (0..=MAX_ITEMS_PER_ORDER)
            .map(|_| item(w32, "1", "1", "1", &[]))
            .collect();
        assert!(matches!(
            quote_order_for(&db.pool, &many).await,
            Err(AppError::Validation(_))
        ));
    }
}
