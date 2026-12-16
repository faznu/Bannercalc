use rust_decimal::Decimal;

use crate::error::AppError;
use crate::models::width_option::{
    NewWidthOption, WidthOptionChanges, WidthOptionInput, WidthOptionUpdateInput,
};
use crate::validators::decimal::{parse_length, parse_money};

/// Lebar bahan terbesar yang diterima (meter).
pub const MAX_MATERIAL_WIDTH_M: i64 = 10;
/// Panjang roll terbesar yang diterima (meter).
pub const MAX_ROLL_LENGTH_M: i64 = 10_000;

pub fn validate_new(input: &WidthOptionInput) -> Result<NewWidthOption, AppError> {
    Ok(NewWidthOption {
        width_m: parse_length(
            "Lebar bahan",
            &input.width_m,
            Decimal::from(MAX_MATERIAL_WIDTH_M),
        )?,
        roll_length_m: parse_roll_length(&input.roll_length_m)?,
        sell_price_per_m: parse_money("Harga jual per meter", &input.sell_price_per_m)?,
        cost_price_per_m: parse_money("Modal per meter", &input.cost_price_per_m)?,
    })
}

pub fn validate_changes(input: &WidthOptionUpdateInput) -> Result<WidthOptionChanges, AppError> {
    Ok(WidthOptionChanges {
        roll_length_m: parse_roll_length(&input.roll_length_m)?,
        sell_price_per_m: parse_money("Harga jual per meter", &input.sell_price_per_m)?,
        cost_price_per_m: parse_money("Modal per meter", &input.cost_price_per_m)?,
    })
}

fn parse_roll_length(raw: &str) -> Result<Decimal, AppError> {
    parse_length("Panjang roll", raw, Decimal::from(MAX_ROLL_LENGTH_M))
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use super::*;

    fn input(width: &str, roll: &str, sell: &str, cost: &str) -> WidthOptionInput {
        WidthOptionInput {
            width_m: width.into(),
            roll_length_m: roll.into(),
            sell_price_per_m: sell.into(),
            cost_price_per_m: cost.into(),
        }
    }

    #[test]
    fn parses_indonesian_formatted_input() {
        let v = validate_new(&input("3,2", "50", "48.000", "30.000")).unwrap();

        assert_eq!(
            v,
            NewWidthOption {
                width_m: Decimal::from_str("3.2").unwrap(),
                roll_length_m: Decimal::from(50),
                sell_price_per_m: Decimal::from(48_000),
                cost_price_per_m: Decimal::from(30_000),
            }
        );
    }

    #[test]
    fn reports_the_first_invalid_field_by_name() {
        let cases = [
            (input("", "50", "48000", "30000"), "Lebar bahan"),
            (input("11", "50", "48000", "30000"), "Lebar bahan"),
            (input("3,2", "0", "48000", "30000"), "Panjang roll"),
            (input("3,2", "50", "48.5", "30000"), "Harga jual per meter"),
            (input("3,2", "50", "48000", "-1"), "Modal per meter"),
        ];
        for (i, field) in cases {
            let AppError::Validation(msg) = validate_new(&i).unwrap_err() else {
                panic!()
            };
            assert!(msg.starts_with(field), "{msg}");
        }
    }
}
