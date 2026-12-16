import type { FinishingType, FinishingTypeInput } from "../types/finishing";
import { call } from "./tauri";

export const listFinishingTypes = () => call<FinishingType[]>("list_finishing_types");

export const createFinishingType = (input: FinishingTypeInput) =>
  call<FinishingType>("create_finishing_type", { input });

export const updateFinishingType = (id: number, input: FinishingTypeInput) =>
  call<FinishingType>("update_finishing_type", { id, input });

export const setFinishingTypeActive = (id: number, active: boolean) =>
  call<FinishingType>("set_finishing_type_active", { id, active });
