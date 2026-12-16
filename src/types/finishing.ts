// Cermin dari src-tauri/src/models/finishing.rs — ubah keduanya bersamaan.

export type FinishingUnit = "per_point" | "per_meter" | "fixed";

export const FINISHING_UNIT_LABELS: Record<FinishingUnit, { option: string; suffix: string }> = {
  per_point: { option: "Per titik", suffix: "titik" },
  per_meter: { option: "Per meter", suffix: "m" },
  fixed: { option: "Harga tetap (per item)", suffix: "item" },
};

export interface FinishingType {
  id: number;
  name: string;
  unit: FinishingUnit;
  /** Desimal kanonik dari Rust, misalnya "500". */
  sellPrice: string;
  costPrice: string;
  isActive: boolean;
  createdAt: string;
  updatedAt: string;
}

/** Harga berupa teks apa adanya dari form; diparse dan divalidasi di Rust. */
export interface FinishingTypeInput {
  name: string;
  unit: FinishingUnit;
  sellPrice: string;
  costPrice: string;
}
