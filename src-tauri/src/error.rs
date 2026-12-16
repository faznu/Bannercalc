use serde::ser::{Serialize, SerializeStruct, Serializer};

/// Error aplikasi. Dikirim ke frontend sebagai `{ code, message }` (lihat src/services/tauri.ts).
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Kesalahan database: {0}")]
    Database(#[from] sqlx::Error),
    #[error("Migrasi database gagal: {0}")]
    Migration(#[from] sqlx::migrate::MigrateError),
    #[error("Kesalahan file: {0}")]
    Io(#[from] std::io::Error),
    /// Input dari frontend tidak valid; pesan siap ditampilkan ke operator.
    #[error("{0}")]
    Validation(String),
    #[error("{0}")]
    NotFound(String),
    /// Bentrok dengan data yang ada, misalnya nama material ganda.
    #[error("{0}")]
    Conflict(String),
    /// Data tersimpan atau hasil hitung tidak masuk akal (misalnya overflow); tanda bug, bukan salah input.
    #[error("{0}")]
    InvalidData(String),
    /// Gagal membuat atau menulis file export.
    #[error("{0}")]
    Export(String),
}

impl AppError {
    fn code(&self) -> &'static str {
        match self {
            Self::Database(_) => "DATABASE",
            Self::Migration(_) => "MIGRATION",
            Self::Io(_) => "IO",
            Self::Validation(_) => "VALIDATION",
            Self::NotFound(_) => "NOT_FOUND",
            Self::Conflict(_) => "CONFLICT",
            Self::InvalidData(_) => "INVALID_DATA",
            Self::Export(_) => "EXPORT",
        }
    }
}

impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut s = serializer.serialize_struct("AppError", 2)?;
        s.serialize_field("code", self.code())?;
        s.serialize_field("message", &self.to_string())?;
        s.end()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_as_code_and_message_for_frontend() {
        let err = AppError::Io(std::io::Error::other("disk penuh"));

        let json = serde_json::to_value(&err).unwrap();

        assert_eq!(
            json,
            serde_json::json!({ "code": "IO", "message": "Kesalahan file: disk penuh" })
        );
    }

    #[test]
    fn validation_message_reaches_frontend_unchanged() {
        let err = AppError::Validation("Nama material wajib diisi.".into());

        let json = serde_json::to_value(&err).unwrap();

        assert_eq!(
            json,
            serde_json::json!({ "code": "VALIDATION", "message": "Nama material wajib diisi." })
        );
    }
}
