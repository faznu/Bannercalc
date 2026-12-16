// Cermin dari src-tauri/src/models/report.rs — ubah keduanya bersamaan. Desimal = string kanonik.

import type { FinishingUnit } from "./finishing";

/** Tanggal WIB `YYYY-MM-DD`, keduanya inklusif. */
export interface ReportQuery {
  from: string;
  to: string;
}

export type ExportFormat = "xlsx" | "pdf";

export interface ReportSummary {
  savedOrders: number;
  cancelledOrders: number;
  revenue: string;
  materialRevenue: string;
  finishingRevenue: string;
  cost: string;
  profit: string;
  /** `null` bila belum ada penjualan. */
  marginPercent: string | null;
}

export interface DayRow {
  date: string;
  orders: number;
  revenue: string;
  cost: string;
  profit: string;
}

export interface MaterialRow {
  materialName: string;
  widthM: string;
  items: number;
  lengthM: string;
  revenue: string;
  cost: string;
  profit: string;
}

export interface FinishingRow {
  finishingName: string;
  unit: FinishingUnit;
  quantity: string;
  revenue: string;
  cost: string;
  profit: string;
}

export interface OrderRow {
  orderNumber: string;
  createdAt: string;
  createdAtWib: string;
  customerName: string;
  revenue: string;
  cost: string;
  profit: string;
}

export interface InventorySummary {
  rollsPurchased: number;
  purchaseTotal: string;
  currentStockValue: string;
}

export interface ProfitReport {
  from: string;
  to: string;
  generatedAt: string;
  summary: ReportSummary;
  byDay: DayRow[];
  byMaterial: MaterialRow[];
  byFinishing: FinishingRow[];
  orders: OrderRow[];
  inventory: InventorySummary;
}
