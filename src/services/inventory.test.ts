import { beforeEach, describe, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import { inventoryOverview, recordRollPurchase, widthInventory } from "./inventory";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

describe("services/inventory", () => {
  beforeEach(() => {
    vi.mocked(invoke).mockReset();
    vi.mocked(invoke).mockResolvedValue({});
  });

  it("memanggil command Rust dengan nama dan argumen yang sesuai signature Rust", async () => {
    const input = {
      widthOptionId: 3,
      rollCount: "2",
      rollLengthM: "50",
      purchasePrice: "1.500.000",
      notes: "",
    };

    await inventoryOverview();
    await widthInventory(3);
    await recordRollPurchase(input);

    expect(vi.mocked(invoke).mock.calls).toEqual([
      ["inventory_overview", undefined],
      ["width_inventory", { widthOptionId: 3 }],
      ["record_roll_purchase", { input }],
    ]);
  });
});
