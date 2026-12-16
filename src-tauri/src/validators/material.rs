use crate::error::AppError;
use crate::models::material::MaterialInput;

pub const NAME_MAX_CHARS: usize = 100;
pub const DESCRIPTION_MAX_CHARS: usize = 500;

/// Merapikan dan memvalidasi input material.
pub fn validate_material(input: MaterialInput) -> Result<MaterialInput, AppError> {
    let name = clean_name("Nama material", &input.name, NAME_MAX_CHARS)?;
    let description = input.description.trim().to_string();
    if description.chars().count() > DESCRIPTION_MAX_CHARS {
        return Err(AppError::Validation(format!(
            "Deskripsi maksimal {DESCRIPTION_MAX_CHARS} karakter."
        )));
    }
    Ok(MaterialInput { name, description })
}

/// Nama master data (material, finishing): spasi ganda disatukan agar "Vinyl  280" dan
/// "Vinyl 280" tidak tersimpan sebagai dua data; wajib diisi; panjang dihitung per karakter.
pub fn clean_name(label: &str, raw: &str, max_chars: usize) -> Result<String, AppError> {
    let name = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() {
        return Err(AppError::Validation(format!("{label} wajib diisi.")));
    }
    if name.chars().count() > max_chars {
        return Err(AppError::Validation(format!(
            "{label} maksimal {max_chars} karakter."
        )));
    }
    Ok(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(name: &str, description: &str) -> MaterialInput {
        MaterialInput {
            name: name.into(),
            description: description.into(),
        }
    }

    #[test]
    fn trims_and_collapses_whitespace() {
        let clean = validate_material(input("  Vinyl   280 ", "  bahan outdoor  ")).unwrap();

        assert_eq!(clean, input("Vinyl 280", "bahan outdoor"));
    }

    #[test]
    fn rejects_empty_or_blank_name() {
        for name in ["", "   ", "\t\n"] {
            let err = validate_material(input(name, "")).unwrap_err();
            assert!(matches!(err, AppError::Validation(_)), "nama {name:?}");
        }
    }

    #[test]
    fn enforces_length_limits_in_characters() {
        // Karakter non-ASCII dihitung per karakter, bukan per byte.
        let max_name = "é".repeat(NAME_MAX_CHARS);
        assert!(validate_material(input(&max_name, "")).is_ok());
        assert!(validate_material(input(&format!("{max_name}x"), "")).is_err());

        let long_description = "a".repeat(DESCRIPTION_MAX_CHARS + 1);
        assert!(validate_material(input("Vinyl 280", &long_description)).is_err());
    }
}
