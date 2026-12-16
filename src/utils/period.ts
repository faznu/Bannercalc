import type { ReportQuery } from "../types/report";

export type PeriodPreset = "today" | "last7" | "thisMonth" | "lastMonth";

export const PERIOD_PRESETS: readonly { id: PeriodPreset; label: string }[] = [
  { id: "today", label: "Hari ini" },
  { id: "last7", label: "7 hari terakhir" },
  { id: "thisMonth", label: "Bulan ini" },
  { id: "lastMonth", label: "Bulan lalu" },
];

const WIB_OFFSET_MS = 7 * 60 * 60 * 1000;

/** Tanggal UTC (getter UTC) → "YYYY-MM-DD". */
const iso = (d: Date) => d.toISOString().slice(0, 10);

/**
 * Rentang tanggal WIB untuk preset. Laporan memakai WIB (sama dengan nomor pesanan),
 * jadi tidak bergantung zona waktu komputer.
 */
export function presetRange(preset: PeriodPreset, now: Date = new Date()): ReportQuery {
  const wib = new Date(now.getTime() + WIB_OFFSET_MS);
  const y = wib.getUTCFullYear();
  const m = wib.getUTCMonth();
  const today = iso(wib);
  switch (preset) {
    case "today":
      return { from: today, to: today };
    case "last7":
      return { from: iso(new Date(Date.UTC(y, m, wib.getUTCDate() - 6))), to: today };
    case "thisMonth":
      return { from: iso(new Date(Date.UTC(y, m, 1))), to: today };
    case "lastMonth":
      return { from: iso(new Date(Date.UTC(y, m - 1, 1))), to: iso(new Date(Date.UTC(y, m, 0))) };
  }
}

/** "2026-12-02" → "02-12-2026" */
export function formatIsoDate(isoDate: string): string {
  const [y, m, d] = isoDate.split("-");
  return d && m && y ? `${d}-${m}-${y}` : isoDate;
}
