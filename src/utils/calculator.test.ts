import { describe, expect, it } from "vitest";
import { isReadyToQuote, newItemDraft, toOrderRequest } from "./calculator";

describe("toOrderRequest", () => {
  it("mengirim teks isian apa adanya ke Rust dan menjaga urutan kunci", () => {
    const a = {
      ...newItemDraft(1),
      widthOptionId: 10,
      lengthM: "2",
      widthM: "1",
      quantity: "3",
      finishings: [{ finishingTypeId: 5, quantityPerPcs: "4" }],
    };
    const b = { ...newItemDraft(1), widthOptionId: 11, lengthM: "1,5", widthM: "2", quantity: "2" };

    const { requests, keys } = toOrderRequest([a, b]);

    expect(keys).toEqual([a.key, b.key]);
    expect(requests).toEqual([
      {
        widthOptionId: 10,
        bannerLengthM: "2",
        bannerWidthM: "1",
        quantity: "3",
        finishings: [{ finishingTypeId: 5, quantityPerPcs: "4" }],
      },
      { widthOptionId: 11, bannerLengthM: "1,5", bannerWidthM: "2", quantity: "2", finishings: [] },
    ]);
  });

  it("melewati item yang belum lengkap", () => {
    const noWidth = { ...newItemDraft(1), lengthM: "2", widthM: "1" };
    const noLength = { ...newItemDraft(1), widthOptionId: 10, widthM: "1" };
    const blankQty = { ...newItemDraft(1), widthOptionId: 10, lengthM: "2", widthM: "1", quantity: " " };
    const ready = { ...newItemDraft(1), widthOptionId: 10, lengthM: "2", widthM: "1" };

    expect([noWidth, noLength, blankQty, ready].map(isReadyToQuote)).toEqual([false, false, false, true]);
    expect(toOrderRequest([noWidth, noLength, blankQty, ready]).keys).toEqual([ready.key]);
  });

  it("memberi kunci unik untuk setiap item baru", () => {
    expect(newItemDraft(null).key).not.toBe(newItemDraft(null).key);
  });
});
