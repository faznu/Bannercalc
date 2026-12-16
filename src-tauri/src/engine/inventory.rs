//! Aturan stok roll (fungsi murni):
//!
//! - Pemakaian bahan diambil dari roll yang tersedia, roll terlama lebih dulu (FIFO).
//! - Bila stok kurang, sisanya menjadi kekurangan; jumlah roll baru yang perlu dibeli =
//!   kekurangan ÷ panjang roll, dibulatkan ke atas (minimal 1 roll).
//! - Nilai persediaan satu roll = sisa panjang × harga beli ÷ panjang roll.
//!
//! Harga jual ke pelanggan tidak dipengaruhi stok.

use rust_decimal::prelude::ToPrimitive;
use rust_decimal::{Decimal, RoundingStrategy};

use crate::engine::finishing::overflow;
use crate::error::AppError;

#[derive(Debug, Clone, PartialEq)]
pub struct RollStock {
    pub roll_id: i64,
    pub remaining_m: Decimal,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Take {
    pub roll_id: i64,
    pub length_m: Decimal,
    /// Sisa roll setelah diambil.
    pub remaining_after_m: Decimal,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Allocation {
    pub takes: Vec<Take>,
    /// Bagian yang tidak bisa dipenuhi stok (0 bila cukup).
    pub shortage_m: Decimal,
}

/// Ambil `need_m` dari `rolls` sesuai urutan yang diberikan (pemanggil mengurutkan FIFO).
pub fn allocate_fifo(rolls: &[RollStock], need_m: Decimal) -> Allocation {
    let mut left = need_m.max(Decimal::ZERO);
    let mut takes = Vec::new();
    for roll in rolls {
        if left.is_zero() {
            break;
        }
        if roll.remaining_m <= Decimal::ZERO {
            continue;
        }
        let take = left.min(roll.remaining_m);
        takes.push(Take {
            roll_id: roll.roll_id,
            length_m: take,
            remaining_after_m: roll.remaining_m - take,
        });
        left -= take;
    }
    Allocation {
        takes,
        shortage_m: left,
    }
}

/// Jumlah roll yang perlu dibeli untuk menutup kekurangan (0 bila tidak kurang).
pub fn rolls_to_buy(shortage_m: Decimal, roll_length_m: Decimal) -> Result<u32, AppError> {
    if shortage_m <= Decimal::ZERO {
        return Ok(0);
    }
    if roll_length_m <= Decimal::ZERO {
        return Err(AppError::InvalidData(
            "Panjang roll harus lebih dari 0.".into(),
        ));
    }
    let rolls = shortage_m
        .checked_div(roll_length_m)
        .ok_or_else(overflow)?
        .ceil();
    rolls.max(Decimal::ONE).to_u32().ok_or_else(overflow)
}

/// Nilai persediaan satu roll, dibulatkan ke 2 desimal (sen Rupiah) karena melibatkan
/// pembagian. Ini nilai akuntansi persediaan, bukan harga jual ke pelanggan.
pub fn stock_value(
    remaining_m: Decimal,
    roll_length_m: Decimal,
    purchase_price: Decimal,
) -> Result<Decimal, AppError> {
    if roll_length_m <= Decimal::ZERO {
        return Err(AppError::InvalidData(
            "Panjang roll harus lebih dari 0.".into(),
        ));
    }
    let value = remaining_m
        .checked_mul(purchase_price)
        .ok_or_else(overflow)?
        .checked_div(roll_length_m)
        .ok_or_else(overflow)?;
    Ok(value
        .round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
        .normalize())
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use super::*;

    fn dec(s: &str) -> Decimal {
        Decimal::from_str(s).unwrap()
    }

    fn roll(id: i64, m: &str) -> RollStock {
        RollStock {
            roll_id: id,
            remaining_m: dec(m),
        }
    }

    #[test]
    fn takes_from_oldest_roll_first_and_spans_rolls() {
        let a = allocate_fifo(&[roll(1, "4"), roll(2, "50")], dec("6"));

        assert_eq!(
            a.takes,
            [
                Take {
                    roll_id: 1,
                    length_m: dec("4"),
                    remaining_after_m: dec("0")
                },
                Take {
                    roll_id: 2,
                    length_m: dec("2"),
                    remaining_after_m: dec("48")
                },
            ]
        );
        assert_eq!(a.shortage_m, Decimal::ZERO);
    }

    #[test]
    fn reports_shortage_when_stock_is_not_enough() {
        let a = allocate_fifo(&[roll(1, "2.5")], dec("6"));

        assert_eq!(a.takes.len(), 1);
        assert_eq!(a.shortage_m, dec("3.5"));

        let none = allocate_fifo(&[], dec("6"));
        assert!(none.takes.is_empty());
        assert_eq!(none.shortage_m, dec("6"));
    }

    #[test]
    fn skips_empty_rolls_and_stops_when_satisfied() {
        let a = allocate_fifo(&[roll(1, "0"), roll(2, "10"), roll(3, "10")], dec("3"));

        assert_eq!(a.takes.len(), 1);
        assert_eq!(a.takes[0].roll_id, 2);
    }

    #[test]
    fn rolls_to_buy_rounds_up_with_minimum_one() {
        assert_eq!(rolls_to_buy(dec("0"), dec("50")).unwrap(), 0);
        assert_eq!(rolls_to_buy(dec("0.5"), dec("50")).unwrap(), 1);
        assert_eq!(rolls_to_buy(dec("50"), dec("50")).unwrap(), 1);
        assert_eq!(rolls_to_buy(dec("50.001"), dec("50")).unwrap(), 2);
        assert_eq!(rolls_to_buy(dec("120"), dec("50")).unwrap(), 3);
    }

    #[test]
    fn stock_value_is_proportional_to_remaining_length() {
        // Roll 50 m seharga Rp1.500.000, sisa 44 m → Rp1.320.000.
        assert_eq!(
            stock_value(dec("44"), dec("50"), dec("1500000")).unwrap(),
            dec("1320000")
        );
        // Pembagian tak habis dibulatkan ke sen: 10 × 1.000.000 ÷ 30.
        assert_eq!(
            stock_value(dec("10"), dec("30"), dec("1000000")).unwrap(),
            dec("333333.33")
        );
        assert_eq!(
            stock_value(dec("0"), dec("50"), dec("1500000")).unwrap(),
            Decimal::ZERO
        );
    }
}
