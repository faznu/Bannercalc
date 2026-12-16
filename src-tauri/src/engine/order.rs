//! Total satu pesanan multi-item: penjumlahan total tiap item (tanpa pembulatan).

use rust_decimal::Decimal;

use crate::engine::finishing::overflow;
use crate::error::AppError;

/// Angka satu item yang dijumlahkan ke total pesanan.
#[derive(Debug, Clone, PartialEq)]
pub struct ItemAmounts {
    pub material_subtotal: Decimal,
    pub finishing_subtotal: Decimal,
    pub line_total: Decimal,
    pub line_cost: Decimal,
}

/// Sesuai kolom `orders` (migrasi 0002) + keuntungan.
#[derive(Debug, Clone, PartialEq)]
pub struct OrderTotals {
    pub material_total: Decimal,
    pub finishing_total: Decimal,
    pub grand_total: Decimal,
    pub cost_total: Decimal,
    /// Bisa negatif bila modal lebih besar dari harga jual.
    pub profit: Decimal,
}

pub fn order_totals(items: &[ItemAmounts]) -> Result<OrderTotals, AppError> {
    let add = |a: Decimal, b: Decimal| a.checked_add(b).ok_or_else(overflow);
    let mut t = OrderTotals {
        material_total: Decimal::ZERO,
        finishing_total: Decimal::ZERO,
        grand_total: Decimal::ZERO,
        cost_total: Decimal::ZERO,
        profit: Decimal::ZERO,
    };
    for i in items {
        t.material_total = add(t.material_total, i.material_subtotal)?;
        t.finishing_total = add(t.finishing_total, i.finishing_subtotal)?;
        t.grand_total = add(t.grand_total, i.line_total)?;
        t.cost_total = add(t.cost_total, i.line_cost)?;
    }
    t.profit = t
        .grand_total
        .checked_sub(t.cost_total)
        .ok_or_else(overflow)?;
    Ok(t)
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use super::*;

    fn dec(s: &str) -> Decimal {
        Decimal::from_str(s).unwrap()
    }

    fn item(material: &str, finishing: &str, cost: &str) -> ItemAmounts {
        ItemAmounts {
            material_subtotal: dec(material),
            finishing_subtotal: dec(finishing),
            line_total: dec(material) + dec(finishing),
            line_cost: dec(cost),
        }
    }

    #[test]
    fn sums_all_items() {
        let t = order_totals(&[
            item("288000", "43000", "195000"),
            item("105000", "0", "66000"),
            item("17500.5", "0.25", "10000"),
        ])
        .unwrap();

        assert_eq!(t.material_total, dec("410500.5"));
        assert_eq!(t.finishing_total, dec("43000.25"));
        assert_eq!(t.grand_total, dec("453500.75"));
        assert_eq!(t.cost_total, dec("271000"));
        assert_eq!(t.profit, dec("182500.75"));
    }

    #[test]
    fn empty_order_is_zero() {
        let t = order_totals(&[]).unwrap();

        assert_eq!(t.grand_total, Decimal::ZERO);
        assert_eq!(t.profit, Decimal::ZERO);
    }

    #[test]
    fn overflow_is_an_error_not_a_panic() {
        let big = ItemAmounts {
            material_subtotal: Decimal::MAX,
            finishing_subtotal: Decimal::ZERO,
            line_total: Decimal::MAX,
            line_cost: Decimal::ZERO,
        };

        assert!(matches!(
            order_totals(&[big.clone(), big]),
            Err(AppError::InvalidData(_))
        ));
    }
}
