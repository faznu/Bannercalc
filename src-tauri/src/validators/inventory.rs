use rust_decimal::Decimal;

use crate::error::AppError;
use crate::models::inventory::{RollPurchaseInput, ValidRollPurchase};
use crate::validators::decimal::{parse_length, parse_money};
use crate::validators::order::clean_notes;
use crate::validators::width_option::MAX_ROLL_LENGTH_M;

/// Jumlah roll terbanyak dalam satu pencatatan pembelian.
pub const MAX_ROLLS_PER_PURCHASE: u32 = 100;

pub fn validate_roll_purchase(input: &RollPurchaseInput) -> Result<ValidRollPurchase, AppError> {
    let count = input.roll_count.trim();
    let roll_count = match count.parse::<u32>() {
        Ok(n)
            if (1..=MAX_ROLLS_PER_PURCHASE).contains(&n)
                && count.chars().all(|c| c.is_ascii_digit()) =>
        {
            n
        }
        _ => {
            return Err(AppError::Validation(format!(
                "Jumlah roll harus bilangan bulat 1–{MAX_ROLLS_PER_PURCHASE}."
            )));
        }
    };
    Ok(ValidRollPurchase {
        width_option_id: input.width_option_id,
        roll_count,
        roll_length_m: parse_length(
            "Panjang roll",
            &input.roll_length_m,
            Decimal::from(MAX_ROLL_LENGTH_M),
        )?,
        purchase_price: parse_money("Harga beli per roll", &input.purchase_price)?,
        notes: clean_notes(&input.notes)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(count: &str, length: &str, price: &str) -> RollPurchaseInput {
        RollPurchaseInput {
            width_option_id: 1,
            roll_count: count.into(),
            roll_length_m: length.into(),
            purchase_price: price.into(),
            notes: "  supplier A ".into(),
        }
    }

    #[test]
    fn parses_indonesian_input() {
        let v = validate_roll_purchase(&input(" 2 ", "50 m", "Rp1.500.000")).unwrap();

        assert_eq!(v.roll_count, 2);
        assert_eq!(v.roll_length_m, Decimal::from(50));
        assert_eq!(v.purchase_price, Decimal::from(1_500_000));
        assert_eq!(v.notes, "supplier A");
    }

    #[test]
    fn rejects_bad_count_length_and_price() {
        for count in ["0", "101", "1,5", "-1", "", "+2"] {
            assert!(
                validate_roll_purchase(&input(count, "50", "1000")).is_err(),
                "{count:?}"
            );
        }
        assert!(validate_roll_purchase(&input("1", "0", "1000")).is_err());
        assert!(validate_roll_purchase(&input("1", "50", "1.5")).is_err());
    }
}
