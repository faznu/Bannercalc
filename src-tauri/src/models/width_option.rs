use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

// Cermin src/types/widthOption.ts — ubah keduanya bersamaan.
// Nilai desimal dikirim sebagai string kanonik ("3.2", "48000").

/// Pilihan lebar bahan beserta harga yang sedang berlaku.
#[derive(Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct WidthOption {
    pub id: i64,
    pub material_id: i64,
    pub width_m: String,
    pub roll_length_m: String,
    pub is_active: bool,
    /// `None` hanya bila belum ada harga sama sekali.
    pub sell_price_per_m: Option<String>,
    pub cost_price_per_m: Option<String>,
    pub price_effective_from: Option<String>,
}

/// Input operator saat menambah lebar (teks apa adanya; diparse di validators).
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WidthOptionInput {
    pub width_m: String,
    pub roll_length_m: String,
    pub sell_price_per_m: String,
    pub cost_price_per_m: String,
}

/// Input operator saat mengubah lebar. Nilai lebar sendiri tidak bisa diubah:
/// lebar yang salah dinonaktifkan lalu dibuat baru.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WidthOptionUpdateInput {
    pub roll_length_m: String,
    pub sell_price_per_m: String,
    pub cost_price_per_m: String,
}

/// Lebar baru yang sudah divalidasi.
#[derive(Debug, Clone, PartialEq)]
pub struct NewWidthOption {
    pub width_m: Decimal,
    pub roll_length_m: Decimal,
    pub sell_price_per_m: Decimal,
    pub cost_price_per_m: Decimal,
}

/// Perubahan lebar yang sudah divalidasi.
#[derive(Debug, Clone, PartialEq)]
pub struct WidthOptionChanges {
    pub roll_length_m: Decimal,
    pub sell_price_per_m: Decimal,
    pub cost_price_per_m: Decimal,
}
