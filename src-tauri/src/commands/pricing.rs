use std::collections::HashSet;

use sqlx::SqlitePool;
use tauri::State;

use crate::database::{Database, finishing_types, width_options};
use crate::engine::finishing::{FinishingLineInput, perimeter_m, quote_finishing};
use crate::engine::item::item_totals;
use crate::engine::pricing::{
    MaterialQuoteInput, MaterialQuoteResult, quote_material as engine_quote,
};
use crate::error::AppError;
use crate::models::decimal::{canonical, parse_stored};
use crate::models::pricing::{
    FinishingQuoteLine, ItemQuote, ItemQuoteRequest, MaterialQuote, MaterialQuoteRequest,
};
use crate::validators::finishing::parse_finishing_quantity;
use crate::validators::pricing::validate_quote_request;

/// Batas jumlah finishing dalam satu item.
pub const MAX_FINISHINGS_PER_ITEM: usize = 20;

/// Hitung satu item lengkap (bahan + finishing). Dipakai kalkulator (Phase 5).
#[tauri::command]
pub async fn quote_item(
    db: State<'_, Database>,
    request: ItemQuoteRequest,
) -> Result<ItemQuote, AppError> {
    quote_item_for(&db.pool, &request).await
}

pub async fn quote_item_for(
    pool: &SqlitePool,
    request: &ItemQuoteRequest,
) -> Result<ItemQuote, AppError> {
    if request.finishings.len() > MAX_FINISHINGS_PER_ITEM {
        return Err(AppError::Validation(format!(
            "Maksimal {MAX_FINISHINGS_PER_ITEM} finishing per item."
        )));
    }
    let material = quote(
        pool,
        &MaterialQuoteRequest {
            width_option_id: request.width_option_id,
            banner_length_m: request.banner_length_m.clone(),
            banner_width_m: request.banner_width_m.clone(),
            quantity: request.quantity.clone(),
        },
    )
    .await?;
    let material_result = MaterialQuoteResult {
        material_length_m: parse_stored(&material.material_length_m)?,
        material_subtotal: parse_stored(&material.material_subtotal)?,
        material_cost: parse_stored(&material.material_cost)?,
        material_profit: parse_stored(&material.material_profit)?,
    };

    let mut seen = HashSet::new();
    let mut lines = Vec::with_capacity(request.finishings.len());
    let mut results = Vec::with_capacity(request.finishings.len());
    for f in &request.finishings {
        let ft = finishing_types::get(pool, f.finishing_type_id).await?;
        if !seen.insert(ft.id) {
            return Err(AppError::Validation(format!(
                "Finishing {} dipilih lebih dari sekali.",
                ft.name
            )));
        }
        if !ft.is_active {
            return Err(AppError::Validation(format!(
                "Finishing {} sedang nonaktif.",
                ft.name
            )));
        }
        let quantity_per_pcs = parse_finishing_quantity(&ft.name, ft.unit, &f.quantity_per_pcs)?;
        let result = quote_finishing(&FinishingLineInput {
            unit: ft.unit,
            sell_price: parse_stored(&ft.sell_price)?,
            cost_price: parse_stored(&ft.cost_price)?,
            quantity_per_pcs,
            pcs: material.quantity,
        })?;
        lines.push(FinishingQuoteLine {
            finishing_type_id: ft.id,
            name: ft.name,
            unit: ft.unit,
            sell_price: ft.sell_price,
            cost_price: ft.cost_price,
            quantity_per_pcs: canonical(quantity_per_pcs),
            billed_quantity: canonical(result.billed_quantity),
            subtotal: canonical(result.subtotal),
            cost_subtotal: canonical(result.cost_subtotal),
        });
        results.push(result);
    }

    let totals = item_totals(&material_result, &results)?;
    let suggested_perimeter_m = perimeter_m(
        parse_stored(&material.banner_length_m)?,
        parse_stored(&material.banner_width_m)?,
    )?;
    Ok(ItemQuote {
        material,
        finishings: lines,
        suggested_perimeter_m: canonical(suggested_perimeter_m),
        finishing_subtotal: canonical(totals.finishing_subtotal),
        finishing_cost: canonical(totals.finishing_cost),
        line_total: canonical(totals.line_total),
        line_cost: canonical(totals.line_cost),
        line_profit: canonical(totals.line_profit),
    })
}

/// Hitung harga bahan satu item: validasi input → harga berlaku dari SQLite → engine.
/// Dipakai kalkulator (Phase 5) untuk perhitungan real-time.
#[tauri::command]
pub async fn quote_material(
    db: State<'_, Database>,
    request: MaterialQuoteRequest,
) -> Result<MaterialQuote, AppError> {
    quote(&db.pool, &request).await
}

pub async fn quote(
    pool: &SqlitePool,
    request: &MaterialQuoteRequest,
) -> Result<MaterialQuote, AppError> {
    let (banner_length_m, banner_width_m, quantity) = validate_quote_request(request)?;
    let source = width_options::quote_source(pool, request.width_option_id).await?;
    if !source.material_active || !source.width_active {
        return Err(AppError::Validation(format!(
            "Material {} atau lebar bahan ini sedang nonaktif.",
            source.material_name
        )));
    }
    let (Some(sell), Some(cost)) = (&source.sell_price_per_m, &source.cost_price_per_m) else {
        return Err(AppError::Validation(
            "Harga untuk lebar bahan ini belum diatur.".into(),
        ));
    };
    let input = MaterialQuoteInput {
        material_width_m: parse_stored(&source.width_m)?,
        sell_price_per_m: parse_stored(sell)?,
        cost_price_per_m: parse_stored(cost)?,
        banner_length_m,
        banner_width_m,
        quantity,
    };
    let result = engine_quote(&input)?;

    Ok(MaterialQuote {
        width_option_id: request.width_option_id,
        material_name: source.material_name,
        material_width_m: canonical(input.material_width_m),
        sell_price_per_m: canonical(input.sell_price_per_m),
        cost_price_per_m: canonical(input.cost_price_per_m),
        banner_length_m: canonical(banner_length_m),
        banner_width_m: canonical(banner_width_m),
        quantity,
        material_length_m: canonical(result.material_length_m),
        material_subtotal: canonical(result.material_subtotal),
        material_cost: canonical(result.material_cost),
        material_profit: canonical(result.material_profit),
    })
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;
    use std::time::Duration;

    use rust_decimal::Decimal;

    use super::*;
    use crate::database::{materials, open_temp};
    use crate::models::material::MaterialInput;
    use crate::models::width_option::{NewWidthOption, WidthOptionChanges};

    /// Vinyl 280 dengan lebar 3,2 m @ Rp48.000 (modal Rp30.000). Mengembalikan (material_id, width_id).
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
        (m.id, w.id)
    }

    fn request(width_option_id: i64, length: &str, width: &str, qty: &str) -> MaterialQuoteRequest {
        MaterialQuoteRequest {
            width_option_id,
            banner_length_m: length.into(),
            banner_width_m: width.into(),
            quantity: qty.into(),
        }
    }

    #[tokio::test]
    async fn specification_example_through_sqlite() {
        let (_dir, db) = open_temp().await;
        let (_, width) = seed(&db.pool).await;

        let q = quote(&db.pool, &request(width, "2", "1", "3"))
            .await
            .unwrap();

        assert_eq!(
            q,
            MaterialQuote {
                width_option_id: width,
                material_name: "Vinyl 280".into(),
                material_width_m: "3.2".into(),
                sell_price_per_m: "48000".into(),
                cost_price_per_m: "30000".into(),
                banner_length_m: "2".into(),
                banner_width_m: "1".into(),
                quantity: 3,
                material_length_m: "6".into(),
                material_subtotal: "288000".into(),
                material_cost: "180000".into(),
                material_profit: "108000".into(),
            }
        );
    }

    #[tokio::test]
    async fn uses_the_latest_price_after_a_change() {
        let (_dir, db) = open_temp().await;
        let (_, width) = seed(&db.pool).await;
        std::thread::sleep(Duration::from_millis(3));
        width_options::update(
            &db.pool,
            width,
            &WidthOptionChanges {
                roll_length_m: Decimal::from(50),
                sell_price_per_m: Decimal::from(50_000),
                cost_price_per_m: Decimal::from(30_000),
            },
        )
        .await
        .unwrap();

        let q = quote(&db.pool, &request(width, "2,5", "1", "2"))
            .await
            .unwrap();

        assert_eq!(q.material_length_m, "5");
        assert_eq!(q.material_subtotal, "250000");
    }

    #[tokio::test]
    async fn rejects_inactive_unknown_too_wide_and_bad_input() {
        let (_dir, db) = open_temp().await;
        let (material, width) = seed(&db.pool).await;

        let too_wide = quote(&db.pool, &request(width, "2", "3,3", "1")).await;
        assert!(matches!(too_wide, Err(AppError::Validation(_))));

        let bad_qty = quote(&db.pool, &request(width, "2", "1", "1,5")).await;
        assert!(matches!(bad_qty, Err(AppError::Validation(_))));

        let unknown = quote(&db.pool, &request(999, "2", "1", "1")).await;
        assert!(matches!(unknown, Err(AppError::NotFound(_))));

        materials::set_active(&db.pool, material, false)
            .await
            .unwrap();
        let inactive = quote(&db.pool, &request(width, "2", "1", "1")).await;
        assert!(matches!(inactive, Err(AppError::Validation(_))));
    }
}

#[cfg(test)]
mod item_tests {
    use std::str::FromStr;

    use rust_decimal::Decimal;

    use super::*;
    use crate::database::{materials, open_temp};
    use crate::models::finishing::{FinishingUnit, ValidFinishingType};
    use crate::models::material::MaterialInput;
    use crate::models::pricing::FinishingRequest;
    use crate::models::width_option::NewWidthOption;

    struct Seed {
        width: i64,
        mata_ayam: i64,
        lipat_press: i64,
        desain: i64,
    }

    /// Vinyl 280 3,2 m @ Rp48.000 (modal 30.000); mata ayam Rp500/titik (modal 200);
    /// lipat press Rp1.500/m (modal 700); desain Rp10.000 tetap (modal 0).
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
        let finishing = async |name: &str, unit, sell: i64, cost: i64| {
            finishing_types::create(
                pool,
                &ValidFinishingType {
                    name: name.into(),
                    unit,
                    sell_price: Decimal::from(sell),
                    cost_price: Decimal::from(cost),
                },
            )
            .await
            .unwrap()
            .id
        };
        Seed {
            width: w.id,
            mata_ayam: finishing("Mata ayam", FinishingUnit::PerPoint, 500, 200).await,
            lipat_press: finishing("Lipat press", FinishingUnit::PerMeter, 1_500, 700).await,
            desain: finishing("Desain", FinishingUnit::Fixed, 10_000, 0).await,
        }
    }

    fn request(width: i64, finishings: &[(i64, &str)]) -> ItemQuoteRequest {
        ItemQuoteRequest {
            width_option_id: width,
            banner_length_m: "2".into(),
            banner_width_m: "1".into(),
            quantity: "3".into(),
            finishings: finishings
                .iter()
                .map(|(id, qty)| FinishingRequest {
                    finishing_type_id: *id,
                    quantity_per_pcs: (*qty).into(),
                })
                .collect(),
        }
    }

    #[tokio::test]
    async fn specification_example_with_all_finishing_units() {
        let (_dir, db) = open_temp().await;
        let s = seed(&db.pool).await;

        let q = quote_item_for(
            &db.pool,
            &request(
                s.width,
                &[(s.mata_ayam, "4"), (s.lipat_press, "6"), (s.desain, "")],
            ),
        )
        .await
        .unwrap();

        assert_eq!(q.material.material_subtotal, "288000");
        assert_eq!(q.suggested_perimeter_m, "6");
        let lines: Vec<_> = q
            .finishings
            .iter()
            .map(|l| {
                (
                    l.name.as_str(),
                    l.billed_quantity.as_str(),
                    l.subtotal.as_str(),
                )
            })
            .collect();
        assert_eq!(
            lines,
            [
                ("Mata ayam", "12", "6000"),
                ("Lipat press", "18", "27000"),
                ("Desain", "1", "10000"),
            ]
        );
        assert_eq!(q.finishing_subtotal, "43000");
        assert_eq!(q.finishing_cost, "15000");
        assert_eq!(q.line_total, "331000");
        assert_eq!(q.line_cost, "195000");
        assert_eq!(q.line_profit, "136000");
    }

    #[tokio::test]
    async fn without_finishing_matches_material_quote() {
        let (_dir, db) = open_temp().await;
        let s = seed(&db.pool).await;

        let q = quote_item_for(&db.pool, &request(s.width, &[]))
            .await
            .unwrap();

        assert_eq!(q.line_total, "288000");
        assert_eq!(q.finishing_subtotal, "0");
        assert!(q.finishings.is_empty());
    }

    #[tokio::test]
    async fn rejects_duplicate_inactive_unknown_and_invalid_finishing() {
        let (_dir, db) = open_temp().await;
        let s = seed(&db.pool).await;
        let err = |r: Result<ItemQuote, AppError>| r.unwrap_err();

        let dup = quote_item_for(
            &db.pool,
            &request(s.width, &[(s.mata_ayam, "4"), (s.mata_ayam, "2")]),
        )
        .await;
        assert!(matches!(err(dup), AppError::Validation(_)));

        let fraction = quote_item_for(&db.pool, &request(s.width, &[(s.mata_ayam, "4,5")])).await;
        assert!(matches!(err(fraction), AppError::Validation(_)));

        let unknown = quote_item_for(&db.pool, &request(s.width, &[(999, "1")])).await;
        assert!(matches!(err(unknown), AppError::NotFound(_)));

        finishing_types::set_active(&db.pool, s.lipat_press, false)
            .await
            .unwrap();
        let inactive = quote_item_for(&db.pool, &request(s.width, &[(s.lipat_press, "6")])).await;
        let AppError::Validation(msg) = err(inactive) else {
            panic!()
        };
        assert_eq!(msg, "Finishing Lipat press sedang nonaktif.");
    }

    #[tokio::test]
    async fn existing_material_quote_is_unchanged_by_finishing() {
        // quote_material (Phase 3) tetap tersedia dan tidak menghitung finishing.
        let (_dir, db) = open_temp().await;
        let s = seed(&db.pool).await;

        let q = quote(
            &db.pool,
            &MaterialQuoteRequest {
                width_option_id: s.width,
                banner_length_m: "2".into(),
                banner_width_m: "1".into(),
                quantity: "3".into(),
            },
        )
        .await
        .unwrap();

        assert_eq!(q.material_subtotal, "288000");
    }
}
