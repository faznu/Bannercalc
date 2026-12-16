import { beforeEach, describe, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import { quoteOrder } from "./pricing";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

describe("services/pricing", () => {
  beforeEach(() => {
    vi.mocked(invoke).mockReset();
    vi.mocked(invoke).mockResolvedValue({});
  });

  it("memanggil quote_order dengan argumen items sesuai signature Rust", async () => {
    const items = [
      {
        widthOptionId: 1,
        bannerLengthM: "2",
        bannerWidthM: "1",
        quantity: "3",
        finishings: [{ finishingTypeId: 2, quantityPerPcs: "4" }],
      },
    ];

    await quoteOrder(items);

    expect(vi.mocked(invoke).mock.calls).toEqual([["quote_order", { items }]]);
  });
});
