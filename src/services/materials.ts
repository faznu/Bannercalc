import type { Material, MaterialInput } from "../types/material";
import { call } from "./tauri";

export const listMaterials = () => call<Material[]>("list_materials");

export const createMaterial = (input: MaterialInput) =>
  call<Material>("create_material", { input });

export const updateMaterial = (id: number, input: MaterialInput) =>
  call<Material>("update_material", { id, input });

export const setMaterialActive = (id: number, active: boolean) =>
  call<Material>("set_material_active", { id, active });
