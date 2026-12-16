import { useEffect, useState } from "react";
import { StockShortageNotice } from "../components/StockShortageNotice";
import { useOrders } from "../hooks/useOrders";
import { cancelOrder, getOrder } from "../services/orders";
import { toAppError, type AppError } from "../services/tauri";
import { FINISHING_UNIT_LABELS } from "../types/finishing";
import type { OrderDetail, OrderStatus } from "../types/order";
import { formatDateTime, formatMeters, formatRupiah } from "../utils/format";

const STATUS_FILTERS: { value: OrderStatus | null; label: string }[] = [
  { value: null, label: "Semua" },
  { value: "saved", label: "Tersimpan" },
  { value: "cancelled", label: "Dibatalkan" },
];

function StatusBadge({ status }: { status: OrderStatus }) {
  return status === "saved" ? (
    <span className="rounded-full bg-teal-50 px-2 py-0.5 text-xs font-medium text-teal-800">
      Tersimpan
    </span>
  ) : (
    <span className="rounded-full bg-red-50 px-2 py-0.5 text-xs font-medium text-red-700">
      Dibatalkan
    </span>
  );
}

export function OrdersPage() {
  const [search, setSearch] = useState("");
  const [status, setStatus] = useState<OrderStatus | null>(null);
  const [openId, setOpenId] = useState<number | null>(null);
  const { orders, error, reload } = useOrders({ search, status });

  if (openId !== null) {
    return (
      <OrderDetailView
        id={openId}
        onBack={() => {
          setOpenId(null);
          void reload();
        }}
      />
    );
  }

  return (
    <div className="mx-auto max-w-5xl px-8 py-8">
      <h1 className="text-xl font-semibold tracking-tight">Pesanan</h1>
      <p className="mt-1 text-sm text-slate-500">
        Riwayat transaksi. Pesanan baru disimpan dari halaman Kalkulator.
      </p>

      <div className="mt-6 flex flex-wrap items-end gap-4">
        <div className="min-w-64 flex-1">
          <label htmlFor="order-search" className="block text-sm font-medium text-slate-700">
            Cari nomor pesanan atau pelanggan
          </label>
          <input
            id="order-search"
            value={search}
            onChange={(e) => setSearch(e.target.value)}
            placeholder="contoh BC-20261216 atau Toko Maju"
            className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm focus:border-teal-700 focus:ring-1 focus:ring-teal-700 focus:outline-none"
          />
        </div>
        <div role="group" aria-label="Filter status" className="flex gap-1 rounded-md border border-slate-300 bg-white p-1">
          {STATUS_FILTERS.map((f) => (
            <button
              key={f.label}
              type="button"
              aria-pressed={status === f.value}
              onClick={() => setStatus(f.value)}
              className={`rounded px-3 py-1.5 text-sm ${
                status === f.value ? "bg-teal-50 font-medium text-teal-800" : "text-slate-600 hover:bg-slate-50"
              }`}
            >
              {f.label}
            </button>
          ))}
        </div>
      </div>

      {error && (
        <p role="alert" className="mt-6 rounded-md bg-red-50 px-4 py-3 text-sm text-red-700">
          {error.message}
        </p>
      )}

      <section className="mt-6 overflow-hidden rounded-lg border border-slate-200 bg-white">
        {!orders ? (
          <p className="px-5 py-4 text-sm text-slate-500">Memuat pesanan…</p>
        ) : orders.length === 0 ? (
          <div className="px-5 py-10 text-center">
            <p className="text-sm font-medium">
              {search || status ? "Tidak ada pesanan yang cocok." : "Belum ada pesanan."}
            </p>
            <p className="mt-1 text-sm text-slate-500">
              {search || status
                ? "Ubah kata kunci atau filter status."
                : "Hitung harga di Kalkulator lalu tekan Simpan pesanan."}
            </p>
          </div>
        ) : (
          <table className="w-full text-left text-sm">
            <thead className="border-b border-slate-200 bg-slate-50 text-slate-500">
              <tr>
                <th scope="col" className="px-5 py-3 font-medium">No. pesanan</th>
                <th scope="col" className="px-5 py-3 font-medium">Tanggal</th>
                <th scope="col" className="px-5 py-3 font-medium">Pelanggan</th>
                <th scope="col" className="px-5 py-3 text-right font-medium">Item</th>
                <th scope="col" className="px-5 py-3 text-right font-medium">Total</th>
                <th scope="col" className="px-5 py-3 font-medium">Status</th>
                <th scope="col" className="px-5 py-3">
                  <span className="sr-only">Aksi</span>
                </th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100 tabular-nums">
              {orders.map((o) => (
                <tr key={o.id} className={o.status === "cancelled" ? "text-slate-400" : ""}>
                  <td className="px-5 py-3 font-medium">{o.orderNumber}</td>
                  <td className="px-5 py-3">{formatDateTime(o.createdAt)}</td>
                  <td className="px-5 py-3">{o.customerName || "—"}</td>
                  <td className="px-5 py-3 text-right">{o.itemCount}</td>
                  <td className="px-5 py-3 text-right">{formatRupiah(o.grandTotal)}</td>
                  <td className="px-5 py-3">
                    <StatusBadge status={o.status} />
                  </td>
                  <td className="px-5 py-3 text-right">
                    <button
                      type="button"
                      onClick={() => setOpenId(o.id)}
                      className="font-medium text-teal-700 hover:underline"
                      aria-label={`Lihat pesanan ${o.orderNumber}`}
                    >
                      Lihat
                    </button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </section>
    </div>
  );
}

function OrderDetailView({ id, onBack }: { id: number; onBack: () => void }) {
  const [order, setOrder] = useState<OrderDetail>();
  const [error, setError] = useState<AppError>();
  const [showCost, setShowCost] = useState(false);
  const [confirming, setConfirming] = useState(false);
  const [cancelling, setCancelling] = useState(false);

  useEffect(() => {
    getOrder(id).then(setOrder, (e: unknown) => setError(toAppError(e)));
  }, [id]);

  async function cancel() {
    setCancelling(true);
    setError(undefined);
    try {
      setOrder(await cancelOrder(id));
      setConfirming(false);
    } catch (e) {
      setError(toAppError(e));
    } finally {
      setCancelling(false);
    }
  }

  return (
    <div className="mx-auto max-w-5xl px-8 py-8">
      <button type="button" onClick={onBack} className="text-sm font-medium text-teal-700 hover:underline">
        ← Kembali ke daftar pesanan
      </button>

      {error && (
        <p role="alert" className="mt-4 rounded-md bg-red-50 px-4 py-3 text-sm text-red-700">
          {error.message}
        </p>
      )}

      {!order ? (
        !error && <p className="mt-6 text-sm text-slate-500">Memuat pesanan…</p>
      ) : (
        <>
          <div className="mt-3 flex flex-wrap items-start justify-between gap-4">
            <div>
              <h1 className="flex items-center gap-3 text-xl font-semibold tracking-tight">
                {order.orderNumber} <StatusBadge status={order.status} />
              </h1>
              <p className="mt-1 text-sm text-slate-500">
                {formatDateTime(order.createdAt)}
                {order.customerName && ` · ${order.customerName}`}
                {order.cancelledAt && ` · dibatalkan ${formatDateTime(order.cancelledAt)}`}
              </p>
              {order.notes && <p className="mt-2 text-sm">Catatan: {order.notes}</p>}
              {order.status === "saved" && order.stockShortages.length > 0 && (
                <div className="mt-3">
                  <StockShortageNotice shortages={order.stockShortages} />
                </div>
              )}
            </div>
            <button
              type="button"
              onClick={() => setShowCost((s) => !s)}
              aria-pressed={showCost}
              className="rounded-md border border-slate-300 px-3 py-2 text-sm font-medium text-slate-700 hover:bg-slate-50"
            >
              {showCost ? "Sembunyikan modal" : "Tampilkan modal"}
            </button>
          </div>

          <div className="mt-6 space-y-4">
            {order.items.map((item, i) => (
              <section key={item.id} className="rounded-lg border border-slate-200 bg-white p-5 text-sm tabular-nums">
                <h2 className="font-medium">
                  Item {i + 1}: {item.materialName} {formatMeters(item.materialWidthM)} m
                </h2>
                <p className="mt-1 text-slate-500">
                  Banner {formatMeters(item.bannerLengthM)} × {formatMeters(item.bannerWidthM)} m ×{" "}
                  {item.quantity} PCS
                </p>
                <dl className="mt-3 space-y-1">
                  <div className="flex justify-between gap-4">
                    <dt className="text-slate-500">
                      Bahan {formatMeters(item.materialLengthM)} m × {formatRupiah(item.sellPricePerM)}
                    </dt>
                    <dd>{formatRupiah(item.materialSubtotal)}</dd>
                  </div>
                  {item.finishings.map((f) => (
                    <div key={f.finishingName} className="flex justify-between gap-4">
                      <dt className="text-slate-500">
                        {f.finishingName} {formatMeters(f.quantity)} {FINISHING_UNIT_LABELS[f.unit].suffix} ×{" "}
                        {formatRupiah(f.sellPrice)}
                      </dt>
                      <dd>{formatRupiah(f.subtotal)}</dd>
                    </div>
                  ))}
                  <div className="flex justify-between gap-4 border-t border-slate-100 pt-2 font-semibold">
                    <dt>Total item</dt>
                    <dd>{formatRupiah(item.lineTotal)}</dd>
                  </div>
                </dl>
              </section>
            ))}
          </div>

          <section aria-label="Total pesanan" className="mt-6 rounded-lg border border-slate-200 bg-white p-5 text-sm tabular-nums">
            <dl className="space-y-2">
              <div className="flex justify-between"><dt className="text-slate-500">Harga bahan</dt><dd>{formatRupiah(order.materialTotal)}</dd></div>
              <div className="flex justify-between"><dt className="text-slate-500">Finishing</dt><dd>{formatRupiah(order.finishingTotal)}</dd></div>
              <div className="flex justify-between border-t border-slate-200 pt-2 text-base font-semibold">
                <dt>Total harga jual</dt><dd>{formatRupiah(order.grandTotal)}</dd>
              </div>
              {showCost && (
                <>
                  <div className="flex justify-between"><dt className="text-slate-500">Modal</dt><dd>{formatRupiah(order.costTotal)}</dd></div>
                  <div className="flex justify-between"><dt className="text-slate-500">Keuntungan</dt><dd>{formatRupiah(order.profit)}</dd></div>
                </>
              )}
            </dl>
          </section>

          {order.status === "saved" &&
            (confirming ? (
              <div role="alertdialog" aria-labelledby="cancel-title" className="mt-6 rounded-lg border border-red-200 bg-red-50 p-5 text-sm">
                <p id="cancel-title" className="font-medium text-red-800">
                  Batalkan pesanan {order.orderNumber}?
                </p>
                <p className="mt-1 text-red-700">
                  Pesanan tetap tersimpan di riwayat dengan status Dibatalkan dan tidak bisa diaktifkan kembali.
                  Bahan yang sudah dipotong dari stok roll dikembalikan.
                </p>
                <div className="mt-4 flex gap-3">
                  <button
                    type="button"
                    disabled={cancelling}
                    onClick={() => void cancel()}
                    className="rounded-md bg-red-700 px-4 py-2 font-medium text-white hover:bg-red-800 disabled:opacity-60"
                  >
                    Ya, batalkan {order.orderNumber}
                  </button>
                  <button
                    type="button"
                    onClick={() => setConfirming(false)}
                    className="rounded-md border border-slate-300 bg-white px-4 py-2 font-medium text-slate-700 hover:bg-slate-50"
                  >
                    Jangan batalkan
                  </button>
                </div>
              </div>
            ) : (
              <button
                type="button"
                onClick={() => setConfirming(true)}
                className="mt-6 rounded-md border border-red-300 px-4 py-2 text-sm font-medium text-red-700 hover:bg-red-50"
              >
                Batalkan pesanan
              </button>
            ))}
        </>
      )}
    </div>
  );
}
