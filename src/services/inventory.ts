import type {
  RollPurchaseInput,
  RollPurchaseResult,
  WidthInventoryDetail,
  WidthStock,
} from "../types/inventory";
import { call } from "./tauri";

export const inventoryOverview = () => call<WidthStock[]>("inventory_overview");

export const widthInventory = (widthOptionId: number) =>
  call<WidthInventoryDetail>("width_inventory", { widthOptionId });

export const recordRollPurchase = (input: RollPurchaseInput) =>
  call<RollPurchaseResult>("record_roll_purchase", { input });
