//! Parsing angka yang diketik operator (format Indonesia) menjadi `Decimal`.
//!
//! - Panjang/lebar (meter): koma atau titik sebagai desimal, tanpa pemisah ribuan
//!   ("3,2" = "3.2" = 3,2 m). Akhiran " m" boleh.
//! - Uang (Rupiah): titik HANYA sebagai pemisah ribuan, koma sebagai desimal
//!   ("48.000" = 48000, "17.500,50" = 17500,5). "48.5" ditolak karena ambigu.
//! - Jumlah PCS: bilangan bulat.

use rust_decimal::Decimal;

use crate::error::AppError;

const MAX_LENGTH_SCALE: u32 = 3; // milimeter
const MAX_MONEY_SCALE: u32 = 2;
pub const MAX_MONEY: i64 = 1_000_000_000_000; // Rp1 triliun
pub const MAX_QUANTITY: u32 = 100_000;

fn invalid(field: &str, why: &str) -> AppError {
    AppError::Validation(format!("{field} {why}"))
}

/// Panjang/lebar dalam meter: > 0 dan ≤ `max_m`.
pub fn parse_length(field: &str, raw: &str, max_m: Decimal) -> Result<Decimal, AppError> {
    let s = raw.trim();
    let s = s.strip_suffix(['m', 'M']).map(str::trim_end).unwrap_or(s);
    if s.is_empty() {
        return Err(invalid(field, "wajib diisi."));
    }
    if s.contains('.') && s.contains(',') {
        return Err(invalid(
            field,
            "hanya boleh memakai satu tanda desimal, contoh 3,2.",
        ));
    }
    let s = s.replace(',', ".");
    let (int, frac) = s.split_once('.').unwrap_or((&s, ""));
    let digits_ok = |p: &str| p.chars().all(|c| c.is_ascii_digit());
    if int.is_empty() || !digits_ok(int) || !digits_ok(frac) || (s.contains('.') && frac.is_empty())
    {
        return Err(invalid(
            field,
            "harus berupa angka dalam meter, contoh 3,2.",
        ));
    }
    if frac.len() as u32 > MAX_LENGTH_SCALE {
        return Err(invalid(field, "maksimal 3 angka di belakang koma."));
    }
    let value = Decimal::from_str_exact(&s)
        .map_err(|_| invalid(field, "harus berupa angka dalam meter, contoh 3,2."))?;
    if value <= Decimal::ZERO {
        return Err(invalid(field, "harus lebih dari 0."));
    }
    if value > max_m {
        return Err(AppError::Validation(format!(
            "{field} maksimal {} m.",
            crate::models::decimal::display(max_m)
        )));
    }
    Ok(value)
}

/// Uang dalam Rupiah: ≥ 0 dan ≤ Rp1 triliun. Awalan "Rp" boleh.
pub fn parse_money(field: &str, raw: &str) -> Result<Decimal, AppError> {
    let s = raw.trim();
    let s = s
        .strip_prefix("Rp")
        .or_else(|| s.strip_prefix("rp"))
        .or_else(|| s.strip_prefix("RP"))
        .map(str::trim_start)
        .unwrap_or(s);
    if s.is_empty() {
        return Err(invalid(field, "wajib diisi."));
    }
    let hint = "harus berupa nominal Rupiah, contoh 48.000 atau 17.500,50.";
    let (int, frac) = match s.split_once(',') {
        Some((i, f)) => (i, Some(f)),
        None => (s, None),
    };
    let is_digits = |p: &str| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit());
    let int_digits = if int.contains('.') {
        // Titik wajib membentuk kelompok ribuan yang benar: 1.250.000
        let groups: Vec<&str> = int.split('.').collect();
        let first_ok = is_digits(groups[0]) && groups[0].len() <= 3;
        let rest_ok = groups[1..].iter().all(|g| g.len() == 3 && is_digits(g));
        if !(first_ok && rest_ok) {
            return Err(invalid(
                field,
                "memakai titik sebagai pemisah ribuan dan koma untuk desimal, contoh 48.000 atau 17.500,50.",
            ));
        }
        groups.concat()
    } else if is_digits(int) {
        int.to_string()
    } else {
        return Err(invalid(field, hint));
    };
    let text = match frac {
        Some(f) if is_digits(f) => {
            if f.len() as u32 > MAX_MONEY_SCALE {
                return Err(invalid(field, "maksimal 2 angka di belakang koma."));
            }
            format!("{int_digits}.{f}")
        }
        Some(_) => return Err(invalid(field, hint)),
        None => int_digits,
    };
    let value = Decimal::from_str_exact(&text).map_err(|_| invalid(field, hint))?;
    if value > Decimal::from(MAX_MONEY) {
        return Err(invalid(field, "terlalu besar."));
    }
    Ok(value)
}

/// Jumlah PCS: bilangan bulat 1–100.000.
pub fn parse_quantity(field: &str, raw: &str) -> Result<u32, AppError> {
    let s = raw.trim();
    if s.is_empty() {
        return Err(invalid(field, "wajib diisi."));
    }
    if !s.chars().all(|c| c.is_ascii_digit()) {
        return Err(invalid(field, "harus bilangan bulat, contoh 3."));
    }
    match s.parse::<u32>() {
        Ok(0) => Err(invalid(field, "minimal 1.")),
        Ok(n) if n <= MAX_QUANTITY => Ok(n),
        _ => Err(invalid(field, "maksimal 100.000.")),
    }
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use super::*;

    fn dec(s: &str) -> Decimal {
        Decimal::from_str(s).unwrap()
    }

    fn length(raw: &str) -> Result<Decimal, AppError> {
        parse_length("Lebar bahan", raw, dec("10"))
    }

    #[test]
    fn length_accepts_comma_dot_and_unit_suffix() {
        assert_eq!(length("3,2").unwrap(), dec("3.2"));
        assert_eq!(length("3.2").unwrap(), dec("3.2"));
        assert_eq!(length(" 1,5 m ").unwrap(), dec("1.5"));
        assert_eq!(length("1").unwrap(), dec("1"));
        assert_eq!(length("0,125").unwrap(), dec("0.125"));
        assert_eq!(length("10").unwrap(), dec("10"));
    }

    #[test]
    fn length_rejects_invalid_input() {
        for bad in [
            "", "  ", "abc", "-1", "0", "0,0", "1,2,3", "1.2,3", ",5", "5,", "1e3", "10,001",
            "1,2345", "3 2",
        ] {
            let err = length(bad).unwrap_err();
            assert!(matches!(err, AppError::Validation(_)), "{bad:?} → {err:?}");
        }
    }

    #[test]
    fn length_error_message_names_the_field() {
        let AppError::Validation(msg) = length("").unwrap_err() else {
            panic!()
        };
        assert_eq!(msg, "Lebar bahan wajib diisi.");
    }

    #[test]
    fn money_reads_dot_as_thousands_and_comma_as_decimal() {
        let money = |s: &str| parse_money("Harga jual", s).unwrap();

        assert_eq!(money("48000"), dec("48000"));
        assert_eq!(money("48.000"), dec("48000"));
        assert_eq!(money("Rp48.000"), dec("48000"));
        assert_eq!(money("Rp 1.250.000"), dec("1250000"));
        assert_eq!(money("17.500,50"), dec("17500.5"));
        assert_eq!(money("17500,5"), dec("17500.5"));
        assert_eq!(money("0"), dec("0"));
    }

    #[test]
    fn money_rejects_ambiguous_or_invalid_input() {
        for bad in [
            "",
            "48.5",
            "48.00",
            "1.25.000",
            "48,000.50",
            "-5000",
            "abc",
            "12,345",
            "1.000.000.000.001",
            "Rp",
            ",5",
            "5,",
        ] {
            assert!(
                matches!(parse_money("Harga jual", bad), Err(AppError::Validation(_))),
                "{bad:?} seharusnya ditolak"
            );
        }
    }

    #[test]
    fn quantity_is_positive_integer_up_to_limit() {
        assert_eq!(parse_quantity("Jumlah", " 3 ").unwrap(), 3);
        assert_eq!(parse_quantity("Jumlah", "100000").unwrap(), 100_000);
        for bad in ["", "0", "-1", "1,5", "1.5", "100001", "99999999999", "tiga"] {
            assert!(parse_quantity("Jumlah", bad).is_err(), "{bad:?}");
        }
    }
}
