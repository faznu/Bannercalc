//! Harga bahan metode INDIVIDUAL (spesifikasi bagian 3):
//!
//! total panjang bahan = panjang banner × jumlah PCS
//! harga bahan         = total panjang bahan × harga per meter lari
//!
//! Tanpa optimasi penyusunan berdampingan, tanpa pembulatan, orientasi mengikuti input.

use rust_decimal::Decimal;

use crate::error::AppError;
use crate::models::decimal::display;

#[derive(Debug, Clone, PartialEq)]
pub struct MaterialQuoteInput {
    pub material_width_m: Decimal,
    pub sell_price_per_m: Decimal,
    pub cost_price_per_m: Decimal,
    pub banner_length_m: Decimal,
    pub banner_width_m: Decimal,
    pub quantity: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MaterialQuoteResult {
    pub material_length_m: Decimal,
    pub material_subtotal: Decimal,
    pub material_cost: Decimal,
    /// Bisa negatif bila modal lebih besar dari harga jual.
    pub material_profit: Decimal,
}

pub fn quote_material(input: &MaterialQuoteInput) -> Result<MaterialQuoteResult, AppError> {
    if input.banner_length_m <= Decimal::ZERO || input.banner_width_m <= Decimal::ZERO {
        return Err(AppError::Validation(
            "Panjang dan lebar banner harus lebih dari 0.".into(),
        ));
    }
    if input.quantity == 0 {
        return Err(AppError::Validation("Jumlah PCS minimal 1.".into()));
    }
    if input.banner_width_m > input.material_width_m {
        return Err(AppError::Validation(format!(
            "Lebar banner {} m melebihi lebar bahan {} m.",
            display(input.banner_width_m),
            display(input.material_width_m)
        )));
    }

    let material_length_m = mul(input.banner_length_m, Decimal::from(input.quantity))?;
    let material_subtotal = mul(material_length_m, input.sell_price_per_m)?;
    let material_cost = mul(material_length_m, input.cost_price_per_m)?;
    let material_profit = material_subtotal
        .checked_sub(material_cost)
        .ok_or_else(overflow)?;

    Ok(MaterialQuoteResult {
        material_length_m,
        material_subtotal,
        material_cost,
        material_profit,
    })
}

fn mul(a: Decimal, b: Decimal) -> Result<Decimal, AppError> {
    a.checked_mul(b).ok_or_else(overflow)
}

fn overflow() -> AppError {
    AppError::InvalidData("Hasil perhitungan terlalu besar.".into())
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use super::*;

    fn dec(s: &str) -> Decimal {
        Decimal::from_str(s).unwrap()
    }

    fn input(
        width: &str,
        price: &str,
        length: &str,
        banner_width: &str,
        qty: u32,
    ) -> MaterialQuoteInput {
        MaterialQuoteInput {
            material_width_m: dec(width),
            sell_price_per_m: dec(price),
            cost_price_per_m: dec("30000"),
            banner_length_m: dec(length),
            banner_width_m: dec(banner_width),
            quantity: qty,
        }
    }

    #[test]
    fn specification_example_vinyl_280_is_288000() {
        // Spesifikasi: lebar bahan 3,2 m, banner 2 m × 1 m, 3 PCS, Rp48.000/m.
        let r = quote_material(&input("3.2", "48000", "2", "1", 3)).unwrap();

        assert_eq!(r.material_length_m, dec("6"));
        assert_eq!(r.material_subtotal, dec("288000"));
        assert_eq!(r.material_cost, dec("180000"));
        assert_eq!(r.material_profit, dec("108000"));
    }

    #[test]
    fn each_width_uses_its_own_price_per_meter() {
        for (width, price, expected) in [
            ("3.2", "48000", "96000"),
            ("2.2", "35000", "70000"),
            ("1.5", "25000", "50000"),
            ("1", "17000", "34000"),
        ] {
            let r = quote_material(&input(width, price, "2", "1", 1)).unwrap();
            assert_eq!(r.material_subtotal, dec(expected), "lebar {width}");
        }
    }

    #[test]
    fn fractional_values_are_exact_without_rounding() {
        let r = quote_material(&input("1.5", "17500", "1.25", "1.5", 3)).unwrap();
        assert_eq!(r.material_length_m, dec("3.75"));
        assert_eq!(r.material_subtotal, dec("65625"));

        let r = quote_material(&input("3.2", "25000.5", "0.333", "1", 7)).unwrap();
        assert_eq!(r.material_length_m, dec("2.331"));
        assert_eq!(r.material_subtotal, dec("58276.1655"));
    }

    #[test]
    fn banner_may_equal_but_not_exceed_material_width() {
        assert!(quote_material(&input("3.2", "48000", "2", "3.2", 1)).is_ok());

        let err = quote_material(&input("3.2", "48000", "2", "3.21", 1)).unwrap_err();
        let AppError::Validation(msg) = err else {
            panic!("{err:?}")
        };
        assert_eq!(msg, "Lebar banner 3,21 m melebihi lebar bahan 3,2 m.");
    }

    #[test]
    fn orientation_follows_input_no_rotation() {
        // Banner 1 m × 3 m pada bahan 2,2 m: tidak diputar otomatis, jadi ditolak.
        assert!(quote_material(&input("2.2", "35000", "1", "3", 1)).is_err());
    }

    #[test]
    fn rejects_zero_or_negative_dimensions_and_quantity() {
        assert!(quote_material(&input("3.2", "48000", "0", "1", 1)).is_err());
        assert!(quote_material(&input("3.2", "48000", "2", "-1", 1)).is_err());
        assert!(quote_material(&input("3.2", "48000", "2", "1", 0)).is_err());
    }

    #[test]
    fn profit_can_be_negative_when_cost_exceeds_price() {
        let mut i = input("3.2", "20000", "1", "1", 1);
        i.cost_price_per_m = dec("30000");

        assert_eq!(quote_material(&i).unwrap().material_profit, dec("-10000"));
    }

    #[test]
    fn overflow_is_an_error_not_a_panic() {
        let mut i = input("3.2", "48000", "1", "1", 1);
        i.sell_price_per_m = Decimal::MAX;
        i.banner_length_m = dec("2");

        assert!(matches!(quote_material(&i), Err(AppError::InvalidData(_))));
    }
}
