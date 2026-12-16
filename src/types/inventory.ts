// Cermin dari src-tauri/src/models/inventory.rs — ubah keduanya bersamaan.
// Desimal berupa string kanonik dari Rust; jangan diubah ke Number.

export type MovementType = "purchase" | "usage" | "reversal" | "adjustment_in" | "adjustment_out";

export const MOVEMENT_LABELS: Record<MovementType, { label: string; sign: "+" | "−" }> = {
  purchase: { label: "Pembelian", sign: "+" },
  usage: { label: "Pemakaian", sign: "−" },
  reversal: { label: "Pengembalian (batal)", sign: "+" },
  adjustment_in: { label: "Penyesuaian", sign: "+" },
  adjustment_out: { label: "Penyesuaian", sign: "−" },
};

export interface RollPurchaseInput {
  widthOptionId: number;
  rollCount: string;
  rollLengthM: string;
  /** Harga beli satu roll. */
  purchasePrice: string;
  notes: string;
}

export interface RollPurchaseResult {
  rollsCreated: number;
  fulfilledShortageM: string;
}

export interface WidthStock {
  widthOptionId: number;
  materialName: string;
  materialActive: boolean;
  widthM: string;
  widthActive: boolean;
  rollLengthM: string;
  tracked: boolean;
  rollCount: number;
  remainingM: string;
  stockValue: string;
  openShortageM: string;
  rollsToBuy: number;
}

export interface RollInfo {
  id: number;
  rollLengthM: string;
  remainingLengthM: string;
  purchasePrice: string;
  stockValue: string;
  purchasedAt: string;
  notes: string;
}

export interface MovementInfo {
  id: number;
  rollId: number;
  movementType: MovementType;
  lengthM: string;
  orderNumber: string | null;
  notes: string;
  createdAt: string;
}

export interface ShortageInfo {
  id: number;
  orderNumber: string;
  shortageM: string;
  remainingM: string;
  createdAt: string;
}

export interface WidthInventoryDetail {
  stock: WidthStock;
  rolls: RollInfo[];
  movements: MovementInfo[];
  openShortages: ShortageInfo[];
}

export interface OrderStockShortage {
  orderItemId: number;
  materialName: string;
  widthM: string;
  remainingM: string;
  rollsToBuy: number;
}
