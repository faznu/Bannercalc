use crate::error::AppError;
use crate::models::report::ReportQuery;

/// Rentang laporan terpanjang (hari).
pub const MAX_REPORT_DAYS: i64 = 366;

/// Periode yang sudah divalidasi (tanggal WIB `YYYY-MM-DD`, inklusif).
#[derive(Debug, Clone, PartialEq)]
pub struct ReportPeriod {
    pub from: String,
    pub to: String,
}

pub fn validate_report_query(q: &ReportQuery) -> Result<ReportPeriod, AppError> {
    let from = q.from.trim();
    let to = q.to.trim();
    let start = day_number("Tanggal awal", from)?;
    let end = day_number("Tanggal akhir", to)?;
    if start > end {
        return Err(AppError::Validation(
            "Tanggal awal tidak boleh setelah tanggal akhir.".into(),
        ));
    }
    if end - start + 1 > MAX_REPORT_DAYS {
        return Err(AppError::Validation(format!(
            "Periode laporan maksimal {MAX_REPORT_DAYS} hari."
        )));
    }
    Ok(ReportPeriod {
        from: from.to_string(),
        to: to.to_string(),
    })
}

/// Nomor hari sejak 1970-01-01 untuk tanggal kalender yang valid (algoritma days-from-civil).
fn day_number(label: &str, s: &str) -> Result<i64, AppError> {
    let invalid = || AppError::Validation(format!("{label} tidak valid (format YYYY-MM-DD)."));
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return Err(invalid());
    }
    let num = |r: std::ops::Range<usize>| -> Result<i64, AppError> {
        let part = &s[r];
        if !part.bytes().all(|c| c.is_ascii_digit()) {
            return Err(invalid());
        }
        part.parse().map_err(|_| invalid())
    };
    let (y, m, d) = (num(0..4)?, num(5..7)?, num(8..10)?);
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let days_in_month = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return Err(invalid()),
    };
    if !(2000..=2999).contains(&y) || d < 1 || d > days_in_month {
        return Err(invalid());
    }
    let (y, m) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * m + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Ok(era * 146_097 + doe - 719_468)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn q(from: &str, to: &str) -> ReportQuery {
        ReportQuery {
            from: from.into(),
            to: to.into(),
        }
    }

    #[test]
    fn day_numbers_match_the_calendar() {
        assert_eq!(day_number("x", "2000-01-01").unwrap(), 10_957);
        assert_eq!(
            day_number("x", "2026-12-16").unwrap() - day_number("x", "2026-12-01").unwrap(),
            15
        );
        assert_eq!(
            day_number("x", "2024-03-01").unwrap() - day_number("x", "2024-02-28").unwrap(),
            2,
            "2024 kabisat"
        );
    }

    #[test]
    fn accepts_valid_periods_including_single_day_and_full_year() {
        assert!(validate_report_query(&q("2026-12-16", "2026-12-16")).is_ok());
        assert!(validate_report_query(&q("2024-01-01", "2024-12-31")).is_ok());
    }

    #[test]
    fn rejects_invalid_dates_reversed_and_too_long_periods() {
        for (from, to) in [
            ("2026-02-30", "2026-03-01"),
            ("2026-13-01", "2026-12-31"),
            ("2026-1-1", "2026-12-31"),
            ("16-12-2026", "2026-12-31"),
            ("", "2026-12-31"),
            ("2026-12-16", "2026-12-15"),
            ("2025-01-01", "2026-01-02"),
            ("2023-02-29", "2023-03-01"),
        ] {
            assert!(validate_report_query(&q(from, to)).is_err(), "{from}..{to}");
        }
    }
}
