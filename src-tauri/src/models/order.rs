use serde::{Deserialize, Serialize};

use crate::models::finishing::FinishingUnit;
use crate::models::pricing::ItemQuoteRequest;

// Cermin src/types/order.ts — ubah keduanya bersamaan.
// Desimal berupa string kanonik; semua nilai detail berasal dari snapshot saat pesanan disimpan.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "TEXT", rename_all = "snake_case")]
pub enum OrderStatus {
    Saved,
    Cancelled,
}

/// Permintaan simpan pesanan dari kalkulator. Angka TIDAK dikirim frontend: Rust menghitung ulang.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SaveOrderRequest {
    #[serde(default)]
    pub customer_name: String,
    #[serde(default)]
    pub notes: String,
    pub items: Vec<ItemQuoteRequest>,
}

#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OrderListQuery {
    /// Dicari di nomor pesanan dan nama pelanggan (tanpa membedakan huruf besar/kecil).
    #[serde(default)]
    pub search: String,
    pub status: Option<OrderStatus>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct OrderSummary {
    pub id: i64,
    pub order_number: String,
    pub customer_name: String,
    pub status: OrderStatus,
    pub grand_total: String,
    pub item_count: i64,
    pub created_at: String,
    pub cancelled_at: Option<String>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct OrderFinishingDetail {
    pub finishing_name: String,
    pub unit: FinishingUnit,
    pub sell_price: String,
    pub cost_price: String,
    /// Jumlah yang ditagihkan (titik/meter total, atau 1 untuk harga tetap).
    pub quantity: String,
    pub subtotal: String,
    pub cost_subtotal: String,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct OrderItemDetail {
    pub id: i64,
    pub material_name: String,
    pub material_width_m: String,
    pub sell_price_per_m: String,
    pub cost_price_per_m: String,
    pub banner_length_m: String,
    pub banner_width_m: String,
    pub quantity: i64,
    pub material_length_m: String,
    pub material_subtotal: String,
    pub material_cost: String,
    pub finishing_subtotal: String,
    pub finishing_cost: String,
    pub line_total: String,
    #[sqlx(skip)]
    pub finishings: Vec<OrderFinishingDetail>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct OrderDetail {
    pub id: i64,
    pub order_number: String,
    pub customer_name: String,
    pub status: OrderStatus,
    pub notes: String,
    pub material_total: String,
    pub finishing_total: String,
    pub grand_total: String,
    pub cost_total: String,
    /// grand_total − cost_total, dihitung Rust saat dibaca.
    #[sqlx(skip)]
    pub profit: String,
    pub created_at: String,
    pub cancelled_at: Option<String>,
    #[sqlx(skip)]
    pub items: Vec<OrderItemDetail>,
    /// Kekurangan stok roll yang masih menunggu pembelian (Phase 7).
    #[sqlx(skip)]
    pub stock_shortages: Vec<crate::models::inventory::OrderStockShortage>,
}
