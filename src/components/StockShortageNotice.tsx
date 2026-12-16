import type { OrderStockShortage } from "../types/inventory";
import { formatMeters } from "../utils/format";

/** Peringatan stok roll kurang untuk sebuah pesanan. Angka berasal dari Rust. */
export function StockShortageNotice({ shortages }: { shortages: OrderStockShortage[] }) {
  if (shortages.length === 0) return null;
  return (
    <div role="status" className="rounded-md bg-amber-50 px-3 py-2 text-sm text-amber-800">
      <p className="font-medium">Stok bahan kurang</p>
      <ul className="mt-1 space-y-0.5">
        {shortages.map((s) => (
          <li key={s.orderItemId}>
            {s.materialName} {formatMeters(s.widthM)} m: kurang {formatMeters(s.remainingM)} m — beli{" "}
            {s.rollsToBuy} roll. Kekurangan dipotong otomatis saat pembelian roll dicatat.
          </li>
        ))}
      </ul>
    </div>
  );
}
