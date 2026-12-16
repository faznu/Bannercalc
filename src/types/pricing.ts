// Cermin dari src-tauri/src/models/pricing.rs — ubah keduanya bersamaan.
// Semua angka desimal berupa string kanonik dari Rust; jangan diubah ke Number.

import type { FinishingUnit } from "./finishing";

export interface FinishingRequest {
  finishingTypeId: number;
  /** Teks apa adanya dari form; diabaikan untuk finishing harga tetap. */
  quantityPerPcs: string;
}

export interface ItemQuoteRequest {
  widthOptionId: number;
  bannerLengthM: string;
  bannerWidthM: string;
  quantity: string;
  finishings: FinishingRequest[];
}

export interface MaterialQuote {
  widthOptionId: number;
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
  materialProfit: string;
}

export interface FinishingQuoteLine {
  finishingTypeId: number;
  name: string;
  unit: FinishingUnit;
  sellPrice: string;
  costPrice: string;
  quantityPerPcs: string;
  billedQuantity: string;
  subtotal: string;
  costSubtotal: string;
}

export interface ItemQuote {
  material: MaterialQuote;
  finishings: FinishingQuoteLine[];
  suggestedPerimeterM: string;
  finishingSubtotal: string;
  finishingCost: string;
  lineTotal: string;
  lineCost: string;
  lineProfit: string;
}

export interface ItemQuoteOutcome {
  quote: ItemQuote | null;
  error: { code: string; message: string } | null;
}

export interface OrderQuote {
  items: ItemQuoteOutcome[];
  validItems: number;
  invalidItems: number;
  materialTotal: string;
  finishingTotal: string;
  grandTotal: string;
  costTotal: string;
  profit: string;
}
