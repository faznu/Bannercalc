// Cermin dari src-tauri/src/models/width_option.rs — ubah keduanya bersamaan.
// Desimal berupa string kanonik dari Rust ("3.2", "48000"); jangan diubah ke Number.

export interface WidthOption {
  id: number;
  materialId: number;
  widthM: string;
  rollLengthM: string;
  isActive: boolean;
  sellPricePerM: string | null;
  costPricePerM: string | null;
  priceEffectiveFrom: string | null;
}

/** Teks apa adanya dari form; diparse dan divalidasi di Rust. */
export interface WidthOptionInput {
  widthM: string;
  rollLengthM: string;
  sellPricePerM: string;
  costPricePerM: string;
}

export type WidthOptionUpdateInput = Omit<WidthOptionInput, "widthM">;
