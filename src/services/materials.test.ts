import { beforeEach, describe, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import { createMaterial, listMaterials, setMaterialActive, updateMaterial } from "./materials";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

const input = { name: "Vinyl 280", description: "Bahan outdoor" };

describe("services/materials", () => {
  beforeEach(() => {
    vi.mocked(invoke).mockReset();
    vi.mocked(invoke).mockResolvedValue({});
  });

  it("memanggil command Rust dengan nama dan argumen yang sesuai signature Rust", async () => {
    await listMaterials();
    await createMaterial(input);
    await updateMaterial(3, input);
    await setMaterialActive(3, false);

    expect(vi.mocked(invoke).mock.calls).toEqual([
      ["list_materials", undefined],
      ["create_material", { input }],
      ["update_material", { id: 3, input }],
      ["set_material_active", { id: 3, active: false }],
    ]);
  });

  it("meneruskan error validasi dari Rust sebagai AppError", async () => {
    vi.mocked(invoke).mockRejectedValue({
      code: "VALIDATION",
      message: "Nama material wajib diisi.",
    });

    await expect(createMaterial({ name: " ", description: "" })).rejects.toMatchObject({
      name: "AppError",
      code: "VALIDATION",
      message: "Nama material wajib diisi.",
    });
  });
});
