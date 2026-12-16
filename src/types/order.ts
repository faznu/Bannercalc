// Cermin dari src-tauri/src/models/order.rs — ubah keduanya bersamaan.
// Desimal berupa string kanonik dari Rust; isi detail adalah snapshot saat pesanan disimpan.

import type { FinishingUnit } from "./finishing";
import type { OrderStockShortage } from "./inventory";
import type { ItemQuoteRequest } from "./pricing";

export type OrderStatus = "saved" | "cancelled";

export interface SaveOrderRequest {
  customerName: string;
  notes: string;
  /** Hanya isian; semua angka dihitung ulang oleh Rust saat menyimpan. */
  items: ItemQuoteRequest[];
}

export interface OrderListQuery {
  search: string;
  status: OrderStatus | null;
}

export interface OrderSummary {
  id: number;
  orderNumber: string;
  customerName: string;
  status: OrderStatus;
  grandTotal: string;
  itemCount: number;
  createdAt: string;
  cancelledAt: string | null;
}

export interface OrderFinishingDetail {
  finishingName: string;
  unit: FinishingUnit;
  sellPrice: string;
  costPrice: string;
  quantity: string;
  subtotal: string;
  costSubtotal: string;
}

export interface OrderItemDetail {
  id: number;
  materialName: string;
  materialWidthM: string;
  sellPricePerM: string;
  costPricePerM: string;
  bannerLengthM: string;
  bannerWidthM: string;
  quantity: number;
  materialLengthM: string;
  materialSubtotal: string;
  materialCost: string;
  finishingSubtotal: string;
  finishingCost: string;
  lineTotal: string;
  finishings: OrderFinishingDetail[];
}

export interface OrderDetail {
  id: number;
  orderNumber: string;
  customerName: string;
  status: OrderStatus;
  notes: string;
  materialTotal: string;
  finishingTotal: string;
  grandTotal: string;
  costTotal: string;
  profit: string;
  createdAt: string;
  cancelledAt: string | null;
  items: OrderItemDetail[];
  /** Kekurangan stok roll yang masih menunggu pembelian. */
  stockShortages: OrderStockShortage[];
}
