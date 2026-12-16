import type { ItemDraft } from "../types/calculator";
import type { ItemQuoteRequest } from "../types/pricing";

let nextKey = 1;

export function newItemDraft(materialId: number | null): ItemDraft {
  return {
    key: nextKey++,
    materialId,
    widthOptionId: null,
    lengthM: "",
    widthM: "",
    quantity: "1",
    finishings: [],
  };
}

/** Item siap dihitung bila lebar bahan dipilih dan ukuran serta PCS sudah diisi. */
export function isReadyToQuote(d: ItemDraft): boolean {
  return (
    d.widthOptionId !== null &&
    d.lengthM.trim() !== "" &&
    d.widthM.trim() !== "" &&
    d.quantity.trim() !== ""
  );
}

/**
 * Ubah isian form menjadi permintaan `quote_order`. Item yang belum lengkap tidak dikirim,
 * agar operator tidak melihat pesan "wajib diisi" saat baru mulai mengetik.
 * `keys[i]` adalah kunci draft untuk `requests[i]`.
 */
export function toOrderRequest(drafts: ItemDraft[]): { requests: ItemQuoteRequest[]; keys: number[] } {
  const ready = drafts.filter(isReadyToQuote);
  return {
    keys: ready.map((d) => d.key),
    requests: ready.map((d) => ({
      widthOptionId: d.widthOptionId as number,
      bannerLengthM: d.lengthM,
      bannerWidthM: d.widthM,
      quantity: d.quantity,
      finishings: d.finishings.map((f) => ({
        finishingTypeId: f.finishingTypeId,
        quantityPerPcs: f.quantityPerPcs,
      })),
    })),
  };
}
