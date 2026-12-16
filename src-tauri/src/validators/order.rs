use crate::error::AppError;

pub const CUSTOMER_NAME_MAX_CHARS: usize = 100;
pub const NOTES_MAX_CHARS: usize = 500;

/// Nama pelanggan boleh kosong; spasi ganda disatukan.
pub fn clean_customer_name(raw: &str) -> Result<String, AppError> {
    let name = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.chars().count() > CUSTOMER_NAME_MAX_CHARS {
        return Err(AppError::Validation(format!(
            "Nama pelanggan maksimal {CUSTOMER_NAME_MAX_CHARS} karakter."
        )));
    }
    Ok(name)
}

pub fn clean_notes(raw: &str) -> Result<String, AppError> {
    let notes = raw.trim().to_string();
    if notes.chars().count() > NOTES_MAX_CHARS {
        return Err(AppError::Validation(format!(
            "Catatan maksimal {NOTES_MAX_CHARS} karakter."
        )));
    }
    Ok(notes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn customer_name_is_optional_and_normalized() {
        assert_eq!(clean_customer_name("  ").unwrap(), "");
        assert_eq!(clean_customer_name(" Toko   Maju ").unwrap(), "Toko Maju");
        assert!(clean_customer_name(&"a".repeat(101)).is_err());
    }

    #[test]
    fn notes_are_trimmed_and_limited() {
        assert_eq!(clean_notes("  ambil besok \n").unwrap(), "ambil besok");
        assert!(clean_notes(&"a".repeat(501)).is_err());
    }
}
