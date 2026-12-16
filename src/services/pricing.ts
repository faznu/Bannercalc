import type { ItemQuoteRequest, OrderQuote } from "../types/pricing";
import { call } from "./tauri";

/** Hitung pesanan multi-item. Semua perhitungan dan penjumlahan dilakukan di Rust. */
export const quoteOrder = (items: ItemQuoteRequest[]) => call<OrderQuote>("quote_order", { items });
