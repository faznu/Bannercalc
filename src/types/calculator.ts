// Isian form kalkulator (state UI, belum divalidasi). Validasi & perhitungan ada di Rust.

export interface FinishingDraft {
  finishingTypeId: number;
  quantityPerPcs: string;
}

export interface ItemDraft {
  /** Kunci stabil untuk React dan untuk mencocokkan hasil hitung. */
  key: number;
  materialId: number | null;
  widthOptionId: number | null;
  lengthM: string;
  widthM: string;
  quantity: string;
  finishings: FinishingDraft[];
}
