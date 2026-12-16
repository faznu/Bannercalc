//! Total satu item pesanan (spesifikasi bagian 3):
//!
//! total harga = harga bahan + total biaya finishing

use rust_decimal::Decimal;

use crate::engine::finishing::{FinishingLineResult, overflow};
use crate::engine::pricing::MaterialQuoteResult;
use crate::error::AppError;

#[derive(Debug, Clone, PartialEq)]
pub struct ItemTotals {
    pub finishing_subtotal: Decimal,
    pub finishing_cost: Decimal,
    pub line_total: Decimal,
    pub line_cost: Decimal,
    /// Bisa negatif bila modal lebih besar dari harga jual.
    pub line_profit: Decimal,
}

pub fn item_totals(
    material: &MaterialQuoteResult,
    finishings: &[FinishingLineResult],
) -> Result<ItemTotals, AppError> {
    let add = |a: Decimal, b: Decimal| a.checked_add(b).ok_or_else(overflow);
    let mut finishing_subtotal = Decimal::ZERO;
    let mut finishing_cost = Decimal::ZERO;
    for f in finishings {
        finishing_subtotal = add(finishing_subtotal, f.subtotal)?;
        finishing_cost = add(finishing_cost, f.cost_subtotal)?;
    }
    let line_total = add(material.material_subtotal, finishing_subtotal)?;
    let line_cost = add(material.material_cost, finishing_cost)?;
    let line_profit = line_total.checked_sub(line_cost).ok_or_else(overflow)?;
    Ok(ItemTotals {
        finishing_subtotal,
        finishing_cost,
        line_total,
        line_cost,
        line_profit,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(n: i64) -> Decimal {
        Decimal::from(n)
    }

    #[test]
    fn total_is_material_plus_all_finishings() {
        // Spesifikasi: Vinyl 280, 2 × 1 m, 3 PCS = Rp288.000 bahan.
        let material = MaterialQuoteResult {
            material_length_m: d(6),
            material_subtotal: d(288_000),
            material_cost: d(180_000),
            material_profit: d(108_000),
        };
        let finishings = [
            // mata ayam 12 titik × Rp500 (modal Rp200)
            FinishingLineResult {
                billed_quantity: d(12),
                subtotal: d(6_000),
                cost_subtotal: d(2_400),
            },
            // lipat press 18 m × Rp1.500 (modal Rp700)
            FinishingLineResult {
                billed_quantity: d(18),
                subtotal: d(27_000),
                cost_subtotal: d(12_600),
            },
        ];

        let t = item_totals(&material, &finishings).unwrap();

        assert_eq!(t.finishing_subtotal, d(33_000));
        assert_eq!(t.finishing_cost, d(15_000));
        assert_eq!(t.line_total, d(321_000));
        assert_eq!(t.line_cost, d(195_000));
        assert_eq!(t.line_profit, d(126_000));
    }

    #[test]
    fn without_finishing_total_equals_material() {
        let material = MaterialQuoteResult {
            material_length_m: d(6),
            material_subtotal: d(288_000),
            material_cost: d(180_000),
            material_profit: d(108_000),
        };

        let t = item_totals(&material, &[]).unwrap();

        assert_eq!(t.line_total, d(288_000));
        assert_eq!(t.finishing_subtotal, Decimal::ZERO);
        assert_eq!(t.line_profit, d(108_000));
    }
}
