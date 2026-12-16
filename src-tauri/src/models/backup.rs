use serde::Serialize;

// Cermin src/types/backup.ts — ubah keduanya bersamaan.

#[derive(Debug, Serialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BackupFile {
    pub file_name: String,
    pub size_bytes: u64,
}

#[derive(Debug, Serialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LastRestore {
    /// Nama file backup yang dipulihkan.
    pub source_file: String,
    /// Timestamp UTC saat database hasil pemulihan pertama kali dibuka.
    pub restored_at: String,
}

#[derive(Debug, Serialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BackupOverview {
    pub backup_dir: String,
    /// File di folder backup (otomatis & salinan pengaman), terbaru dulu.
    pub files: Vec<BackupFile>,
    pub last_restore: Option<LastRestore>,
    /// Pemulihan yang sudah dikonfirmasi tetapi gagal diterapkan saat start.
    pub pending_restore_failed: bool,
}

#[derive(Debug, Serialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BackupResult {
    pub path: String,
    pub size_bytes: u64,
}

/// Isi file backup yang sudah divalidasi dan disiapkan, untuk dikonfirmasi operator.
#[derive(Debug, Serialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RestorePreview {
    pub file_name: String,
    /// Versi skema di file backup sebelum dinaikkan ke versi aplikasi ini.
    pub schema_version: i64,
    pub materials: i64,
    pub orders: i64,
    pub rolls: i64,
    /// Timestamp UTC pesanan terakhir di backup, bila ada.
    pub latest_order_at: Option<String>,
    /// Jumlah pesanan di database yang sedang dipakai (akan diganti).
    pub current_orders: i64,
}
