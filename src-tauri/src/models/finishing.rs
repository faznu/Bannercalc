use serde::{Deserialize, Serialize};

// Cermin src/types/finishing.ts — ubah keduanya bersamaan.

/// Satuan harga finishing. Disimpan sebagai TEXT: 'per_point', 'per_meter', 'fixed'
/// (sesuai CHECK di migrasi 0002).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "TEXT", rename_all = "snake_case")]
pub enum FinishingUnit {
    /// Per titik, misalnya mata ayam.
    PerPoint,
    /// Per meter, misalnya lipat press, slobokan, jahit/kelim.
    PerMeter,
    /// Harga tetap per item.
    Fixed,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct FinishingType {
    pub id: i64,
    pub name: String,
    pub unit: FinishingUnit,
    pub sell_price: String,
    pub cost_price: String,
    pub is_active: bool,
    pub created_at: String,
    pub updated_at: String,
}

/// Input operator; harga berupa teks apa adanya dan diparse di validators.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FinishingTypeInput {
    pub name: String,
    pub unit: FinishingUnit,
    pub sell_price: String,
    pub cost_price: String,
}

/// Input finishing yang sudah divalidasi.
#[derive(Debug, Clone, PartialEq)]
pub struct ValidFinishingType {
    pub name: String,
    pub unit: FinishingUnit,
    pub sell_price: rust_decimal::Decimal,
    pub cost_price: rust_decimal::Decimal,
}
