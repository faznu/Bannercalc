import type { ExportFormat, ProfitReport, ReportQuery } from "../types/report";
import { call } from "./tauri";

export const profitReport = (query: ReportQuery) => call<ProfitReport>("profit_report", { query });

/** Membuka dialog "Simpan sebagai" di Rust. Hasil: path file, atau `null` bila dibatalkan. */
export const exportProfitReport = (query: ReportQuery, format: ExportFormat) =>
  call<string | null>("export_profit_report", { query, format });
