use serde::{Deserialize, Serialize};

use crate::models::finishing::FinishingUnit;

// Cermin src/types/pricing.ts (dibuat bersama kalkulator di Phase 5).

/// Permintaan hitung harga bahan untuk satu item.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MaterialQuoteRequest {
    pub width_option_id: i64,
    pub banner_length_m: String,
    pub banner_width_m: String,
    pub quantity: String,
}

/// Hasil hitung harga bahan. Semua desimal berupa string kanonik.
#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MaterialQuote {
    pub width_option_id: i64,
    pub material_name: String,
    pub material_width_m: String,
    pub sell_price_per_m: String,
    pub cost_price_per_m: String,
    pub banner_length_m: String,
    pub banner_width_m: String,
    pub quantity: u32,
    pub material_length_m: String,
    pub material_subtotal: String,
    pub material_cost: String,
    pub material_profit: String,
}

/// Permintaan hitung satu item lengkap: bahan + finishing.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ItemQuoteRequest {
    pub width_option_id: i64,
    pub banner_length_m: String,
    pub banner_width_m: String,
    pub quantity: String,
    #[serde(default)]
    pub finishings: Vec<FinishingRequest>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FinishingRequest {
    pub finishing_type_id: i64,
    /// Jumlah titik/meter per PCS; diabaikan untuk finishing harga tetap.
    #[serde(default)]
    pub quantity_per_pcs: String,
}

/// Satu baris finishing hasil hitung, beserta salinan harga saat dihitung.
#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FinishingQuoteLine {
    pub finishing_type_id: i64,
    pub name: String,
    pub unit: FinishingUnit,
    pub sell_price: String,
    pub cost_price: String,
    pub quantity_per_pcs: String,
    pub billed_quantity: String,
    pub subtotal: String,
    pub cost_subtotal: String,
}

/// Hasil hitung satu item: total harga = harga bahan + total finishing.
#[derive(Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ItemQuote {
    pub material: MaterialQuote,
    pub finishings: Vec<FinishingQuoteLine>,
    /// Saran isian finishing per meter: keliling satu PCS.
    pub suggested_perimeter_m: String,
    pub finishing_subtotal: String,
    pub finishing_cost: String,
    pub line_total: String,
    pub line_cost: String,
    pub line_profit: String,
}

/// Hasil hitung satu item di dalam pesanan: berhasil (`quote`) atau gagal (`error`).
/// Item yang gagal tidak menggagalkan item lain, sehingga kalkulator bisa menampilkan
/// pesan per item sambil operator mengetik.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ItemQuoteOutcome {
    pub quote: Option<ItemQuote>,
    pub error: Option<crate::error::AppError>,
}

/// Hasil hitung pesanan multi-item. Total hanya menjumlahkan item yang berhasil;
/// `invalid_items` > 0 berarti total belum mencakup semua item.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OrderQuote {
    pub items: Vec<ItemQuoteOutcome>,
    pub valid_items: u32,
    pub invalid_items: u32,
    pub material_total: String,
    pub finishing_total: String,
    pub grand_total: String,
    pub cost_total: String,
    pub profit: String,
}
