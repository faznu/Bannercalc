import type { WidthOption, WidthOptionInput, WidthOptionUpdateInput } from "../types/widthOption";
import { call } from "./tauri";

export const listWidthOptions = (materialId: number) =>
  call<WidthOption[]>("list_width_options", { materialId });

export const createWidthOption = (materialId: number, input: WidthOptionInput) =>
  call<WidthOption>("create_width_option", { materialId, input });

export const updateWidthOption = (id: number, input: WidthOptionUpdateInput) =>
  call<WidthOption>("update_width_option", { id, input });

export const setWidthOptionActive = (id: number, active: boolean) =>
  call<WidthOption>("set_width_option_active", { id, active });
