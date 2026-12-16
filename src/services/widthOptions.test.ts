import { beforeEach, describe, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import {
  createWidthOption,
  listWidthOptions,
  setWidthOptionActive,
  updateWidthOption,
} from "./widthOptions";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

describe("services/widthOptions", () => {
  beforeEach(() => {
    vi.mocked(invoke).mockReset();
    vi.mocked(invoke).mockResolvedValue({});
  });

  it("memanggil command Rust dengan nama dan argumen yang sesuai signature Rust", async () => {
    const input = { widthM: "3,2", rollLengthM: "50", sellPricePerM: "48.000", costPricePerM: "30.000" };
    const update = { rollLengthM: "60", sellPricePerM: "50.000", costPricePerM: "31.000" };

    await listWidthOptions(7);
    await createWidthOption(7, input);
    await updateWidthOption(9, update);
    await setWidthOptionActive(9, false);

    expect(vi.mocked(invoke).mock.calls).toEqual([
      ["list_width_options", { materialId: 7 }],
      ["create_width_option", { materialId: 7, input }],
      ["update_width_option", { id: 9, input: update }],
      ["set_width_option_active", { id: 9, active: false }],
    ]);
  });
});
