use serde::{Deserialize, Serialize};

use crate::models::finishing::FinishingUnit;

// Cermin src/types/report.ts — ubah keduanya bersamaan. Desimal = string kanonik.

/// Periode laporan: tanggal WIB `YYYY-MM-DD`, keduanya inklusif.
#[derive(Debug, Deserialize, Clone)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ReportQuery {
    pub from: String,
    pub to: String,
}

#[derive(Debug, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ExportFormat {
    Xlsx,
    Pdf,
}

#[derive(Debug, Serialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ReportSummary {
    /// Pesanan berstatus tersimpan (yang dihitung).
    pub saved_orders: u32,
    /// Pesanan dibatalkan di periode ini (tidak dihitung).
    pub cancelled_orders: u32,
    pub revenue: String,
    pub material_revenue: String,
    pub finishing_revenue: String,
    /// Modal dari snapshot pesanan (bahan + finishing).
    pub cost: String,
    pub profit: String,
    /// Keuntungan ÷ penjualan × 100, 2 desimal; `None` bila belum ada penjualan.
    pub margin_percent: Option<String>,
}

#[derive(Debug, Serialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DayRow {
    /// Tanggal WIB `YYYY-MM-DD`.
    pub date: String,
    pub orders: u32,
    pub revenue: String,
    pub cost: String,
    pub profit: String,
}

#[derive(Debug, Serialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MaterialRow {
    pub material_name: String,
    pub width_m: String,
    pub items: u32,
    pub length_m: String,
    pub revenue: String,
    pub cost: String,
    pub profit: String,
}

#[derive(Debug, Serialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FinishingRow {
    pub finishing_name: String,
    pub unit: FinishingUnit,
    pub quantity: String,
    pub revenue: String,
    pub cost: String,
    pub profit: String,
}

#[derive(Debug, Serialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct OrderRow {
    pub order_number: String,
    pub created_at: String,
    /// Waktu WIB `DD-MM-YYYY HH:MM` (dipakai export).
    pub created_at_wib: String,
    pub customer_name: String,
    pub revenue: String,
    pub cost: String,
    pub profit: String,
}

#[derive(Debug, Serialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct InventorySummary {
    /// Roll yang dibeli di periode ini.
    pub rolls_purchased: u32,
    pub purchase_total: String,
    /// Nilai persediaan saat laporan dibuat (bukan per akhir periode).
    pub current_stock_value: String,
}

#[derive(Debug, Serialize, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ProfitReport {
    pub from: String,
    pub to: String,
    /// Waktu laporan dibuat, WIB `DD-MM-YYYY HH:MM`.
    pub generated_at: String,
    pub summary: ReportSummary,
    pub by_day: Vec<DayRow>,
    pub by_material: Vec<MaterialRow>,
    pub by_finishing: Vec<FinishingRow>,
    /// Pesanan tersimpan di periode ini, urut waktu.
    pub orders: Vec<OrderRow>,
    pub inventory: InventorySummary,
}
