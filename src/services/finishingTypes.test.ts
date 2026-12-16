import { beforeEach, describe, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import {
  createFinishingType,
  listFinishingTypes,
  setFinishingTypeActive,
  updateFinishingType,
} from "./finishingTypes";
import type { FinishingTypeInput } from "../types/finishing";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

describe("services/finishingTypes", () => {
  beforeEach(() => {
    vi.mocked(invoke).mockReset();
    vi.mocked(invoke).mockResolvedValue({});
  });

  it("memanggil command Rust dengan nama dan argumen yang sesuai signature Rust", async () => {
    // Nilai unit harus sama dengan serde rename_all = "snake_case" di Rust.
    const input: FinishingTypeInput = {
      name: "Mata ayam",
      unit: "per_point",
      sellPrice: "500",
      costPrice: "200",
    };

    await listFinishingTypes();
    await createFinishingType(input);
    await updateFinishingType(4, input);
    await setFinishingTypeActive(4, false);

    expect(vi.mocked(invoke).mock.calls).toEqual([
      ["list_finishing_types", undefined],
      ["create_finishing_type", { input }],
      ["update_finishing_type", { id: 4, input }],
      ["set_finishing_type_active", { id: 4, active: false }],
    ]);
  });
});
