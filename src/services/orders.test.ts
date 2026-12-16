import { beforeEach, describe, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import { cancelOrder, getOrder, listOrders, saveOrder } from "./orders";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

describe("services/orders", () => {
  beforeEach(() => {
    vi.mocked(invoke).mockReset();
    vi.mocked(invoke).mockResolvedValue({});
  });

  it("memanggil command Rust dengan nama dan argumen yang sesuai signature Rust", async () => {
    const request = {
      customerName: "Toko Maju",
      notes: "",
      items: [
        { widthOptionId: 1, bannerLengthM: "2", bannerWidthM: "1", quantity: "3", finishings: [] },
      ],
    };
    // Nilai status harus sama dengan serde rename_all = "snake_case" di Rust.
    const query = { search: "maju", status: "cancelled" as const };

    await saveOrder(request);
    await listOrders(query);
    await getOrder(7);
    await cancelOrder(7);

    expect(vi.mocked(invoke).mock.calls).toEqual([
      ["save_order", { request }],
      ["list_orders", { query }],
      ["get_order", { id: 7 }],
      ["cancel_order", { id: 7 }],
    ]);
  });
});
