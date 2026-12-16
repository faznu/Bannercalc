use rust_decimal::Decimal;

use crate::error::AppError;
use crate::models::finishing::{FinishingTypeInput, FinishingUnit, ValidFinishingType};
use crate::validators::decimal::{parse_length, parse_money, parse_quantity};
use crate::validators::material::clean_name;

pub const NAME_MAX_CHARS: usize = 100;
/// Panjang finishing terbesar per PCS (meter).
pub const MAX_FINISHING_METERS_PER_PCS: i64 = 1_000;

pub fn validate_finishing_type(input: &FinishingTypeInput) -> Result<ValidFinishingType, AppError> {
    Ok(ValidFinishingType {
        name: clean_name("Nama finishing", &input.name, NAME_MAX_CHARS)?,
        unit: input.unit,
        sell_price: parse_money("Harga jual", &input.sell_price)?,
        cost_price: parse_money("Modal", &input.cost_price)?,
    })
}

/// Jumlah finishing per PCS sesuai satuannya. Harga tetap tidak memakai jumlah (selalu 1).
pub fn parse_finishing_quantity(
    finishing_name: &str,
    unit: FinishingUnit,
    raw: &str,
) -> Result<Decimal, AppError> {
    match unit {
        FinishingUnit::PerPoint => Ok(Decimal::from(parse_quantity(
            &format!("Jumlah titik {finishing_name}"),
            raw,
        )?)),
        FinishingUnit::PerMeter => parse_length(
            &format!("Panjang {finishing_name}"),
            raw,
            Decimal::from(MAX_FINISHING_METERS_PER_PCS),
        ),
        FinishingUnit::Fixed => Ok(Decimal::ONE),
    }
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use super::*;

    #[test]
    fn validates_name_and_indonesian_prices() {
        let v = validate_finishing_type(&FinishingTypeInput {
            name: "  Mata   ayam ".into(),
            unit: FinishingUnit::PerPoint,
            sell_price: "Rp500".into(),
            cost_price: "1.250,50".into(),
        })
        .unwrap();

        assert_eq!(v.name, "Mata ayam");
        assert_eq!(v.sell_price, Decimal::from(500));
        assert_eq!(v.cost_price, Decimal::from_str("1250.5").unwrap());
    }

    #[test]
    fn rejects_blank_name_and_bad_price() {
        let input = |name: &str, sell: &str| FinishingTypeInput {
            name: name.into(),
            unit: FinishingUnit::Fixed,
            sell_price: sell.into(),
            cost_price: "0".into(),
        };
        let AppError::Validation(msg) = validate_finishing_type(&input(" ", "1000")).unwrap_err()
        else {
            panic!()
        };
        assert_eq!(msg, "Nama finishing wajib diisi.");
        assert!(validate_finishing_type(&input("Desain", "48.5")).is_err());
    }

    #[test]
    fn quantity_rules_follow_the_unit() {
        let q = |unit, raw| parse_finishing_quantity("Mata ayam", unit, raw);

        assert_eq!(q(FinishingUnit::PerPoint, "4").unwrap(), Decimal::from(4));
        assert!(q(FinishingUnit::PerPoint, "4,5").is_err());
        assert_eq!(
            q(FinishingUnit::PerMeter, "6,5").unwrap(),
            Decimal::from_str("6.5").unwrap()
        );
        assert!(q(FinishingUnit::PerMeter, "0").is_err());
        assert_eq!(q(FinishingUnit::Fixed, "").unwrap(), Decimal::ONE);

        let AppError::Validation(msg) = q(FinishingUnit::PerPoint, "").unwrap_err() else {
            panic!()
        };
        assert_eq!(msg, "Jumlah titik Mata ayam wajib diisi.");
    }
}
