//! Biaya finishing per item (aturan ADR-14):
//!
//! - per titik : jumlah titik per PCS × PCS × harga per titik
//! - per meter : panjang per PCS × PCS × harga per meter
//! - harga tetap: dikenakan sekali per item, berapa pun PCS-nya
//!
//! Tanpa pembulatan.

use rust_decimal::Decimal;

use crate::error::AppError;
use crate::models::finishing::FinishingUnit;

#[derive(Debug, Clone, PartialEq)]
pub struct FinishingLineInput {
    pub unit: FinishingUnit,
    pub sell_price: Decimal,
    pub cost_price: Decimal,
    /// Jumlah titik atau meter untuk satu PCS. Diabaikan untuk harga tetap.
    pub quantity_per_pcs: Decimal,
    pub pcs: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FinishingLineResult {
    /// Jumlah yang ditagihkan: titik/meter total, atau 1 untuk harga tetap.
    pub billed_quantity: Decimal,
    pub subtotal: Decimal,
    pub cost_subtotal: Decimal,
}

pub fn quote_finishing(input: &FinishingLineInput) -> Result<FinishingLineResult, AppError> {
    if input.pcs == 0 {
        return Err(AppError::Validation("Jumlah PCS minimal 1.".into()));
    }
    let billed_quantity = match input.unit {
        FinishingUnit::Fixed => Decimal::ONE,
        unit => {
            if input.quantity_per_pcs <= Decimal::ZERO {
                return Err(AppError::Validation(
                    "Jumlah finishing harus lebih dari 0.".into(),
                ));
            }
            if unit == FinishingUnit::PerPoint && !input.quantity_per_pcs.fract().is_zero() {
                return Err(AppError::Validation(
                    "Jumlah titik harus bilangan bulat.".into(),
                ));
            }
            mul(input.quantity_per_pcs, Decimal::from(input.pcs))?
        }
    };
    Ok(FinishingLineResult {
        billed_quantity,
        subtotal: mul(billed_quantity, input.sell_price)?,
        cost_subtotal: mul(billed_quantity, input.cost_price)?,
    })
}

/// Keliling satu PCS = 2 × (panjang + lebar). Saran isian untuk finishing per meter.
pub fn perimeter_m(length_m: Decimal, width_m: Decimal) -> Result<Decimal, AppError> {
    let sum = length_m.checked_add(width_m).ok_or_else(overflow)?;
    mul(sum, Decimal::TWO)
}

pub(crate) fn mul(a: Decimal, b: Decimal) -> Result<Decimal, AppError> {
    a.checked_mul(b).ok_or_else(overflow)
}

pub(crate) fn overflow() -> AppError {
    AppError::InvalidData("Hasil perhitungan terlalu besar.".into())
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use super::*;

    fn dec(s: &str) -> Decimal {
        Decimal::from_str(s).unwrap()
    }

    fn line(unit: FinishingUnit, sell: &str, qty: &str, pcs: u32) -> FinishingLineInput {
        FinishingLineInput {
            unit,
            sell_price: dec(sell),
            cost_price: dec("100"),
            quantity_per_pcs: dec(qty),
            pcs,
        }
    }

    #[test]
    fn per_point_multiplies_points_per_pcs_by_pcs() {
        // Mata ayam 4 titik per PCS, 3 PCS, Rp500/titik.
        let r = quote_finishing(&line(FinishingUnit::PerPoint, "500", "4", 3)).unwrap();

        assert_eq!(r.billed_quantity, dec("12"));
        assert_eq!(r.subtotal, dec("6000"));
        assert_eq!(r.cost_subtotal, dec("1200"));
    }

    #[test]
    fn per_meter_uses_meters_per_pcs_without_rounding() {
        // Lipat press keliling 6 m (banner 2 × 1) per PCS, 3 PCS, Rp1.500/m.
        let r = quote_finishing(&line(FinishingUnit::PerMeter, "1500", "6", 3)).unwrap();
        assert_eq!(r.billed_quantity, dec("18"));
        assert_eq!(r.subtotal, dec("27000"));

        let r = quote_finishing(&line(FinishingUnit::PerMeter, "1250.5", "2.35", 2)).unwrap();
        assert_eq!(r.billed_quantity, dec("4.7"));
        assert_eq!(r.subtotal, dec("5877.35"));
    }

    #[test]
    fn fixed_price_is_charged_once_per_item_and_ignores_quantity() {
        let r = quote_finishing(&line(FinishingUnit::Fixed, "10000", "0", 5)).unwrap();

        assert_eq!(r.billed_quantity, Decimal::ONE);
        assert_eq!(r.subtotal, dec("10000"));
        assert_eq!(r.cost_subtotal, dec("100"));
    }

    #[test]
    fn rejects_fractional_points_zero_quantity_and_zero_pcs() {
        assert!(quote_finishing(&line(FinishingUnit::PerPoint, "500", "4.5", 1)).is_err());
        assert!(quote_finishing(&line(FinishingUnit::PerPoint, "500", "0", 1)).is_err());
        assert!(quote_finishing(&line(FinishingUnit::PerMeter, "1500", "-1", 1)).is_err());
        assert!(quote_finishing(&line(FinishingUnit::Fixed, "10000", "1", 0)).is_err());
    }

    #[test]
    fn perimeter_is_twice_length_plus_width() {
        assert_eq!(perimeter_m(dec("2"), dec("1")).unwrap(), dec("6"));
        assert_eq!(perimeter_m(dec("3.25"), dec("1.5")).unwrap(), dec("9.5"));
    }

    #[test]
    fn overflow_is_an_error_not_a_panic() {
        let mut i = line(FinishingUnit::PerMeter, "1", "2", 1);
        i.sell_price = Decimal::MAX;

        assert!(matches!(quote_finishing(&i), Err(AppError::InvalidData(_))));
    }
}
