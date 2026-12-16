//! Konversi `Decimal` ↔ TEXT kanonik yang disimpan di SQLite dan dikirim ke frontend.

use std::str::FromStr;

use rust_decimal::Decimal;

use crate::error::AppError;

/// "3.20" → "3.2", "48000" → "48000". Satu nilai selalu punya satu bentuk teks,
/// sehingga UNIQUE di database dan perbandingan teks tetap benar.
pub fn canonical(value: Decimal) -> String {
    value.normalize().to_string()
}

/// Membaca nilai desimal yang sudah tersimpan (formatnya dijamin CHECK di skema).
pub fn parse_stored(value: &str) -> Result<Decimal, AppError> {
    Decimal::from_str(value)
        .map_err(|_| AppError::InvalidData(format!("Nilai desimal rusak di database: {value:?}")))
}

/// Format angka untuk pesan ke operator: titik desimal jadi koma ("3.2" → "3,2").
pub fn display(value: Decimal) -> String {
    canonical(value).replace('.', ",")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_removes_trailing_zeros_only() {
        let d = |s: &str| Decimal::from_str(s).unwrap();

        assert_eq!(canonical(d("3.20")), "3.2");
        assert_eq!(canonical(d("48000")), "48000");
        assert_eq!(canonical(d("48000.00")), "48000");
        assert_eq!(canonical(d("0.050")), "0.05");
        assert_eq!(display(d("3.2")), "3,2");
    }

    #[test]
    fn parse_stored_rejects_garbage() {
        assert!(parse_stored("12.5").is_ok());
        assert!(matches!(parse_stored("abc"), Err(AppError::InvalidData(_))));
    }
}
