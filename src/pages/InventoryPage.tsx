import { useCallback, useEffect, useState, type FormEvent } from "react";
import { inventoryOverview, recordRollPurchase, widthInventory } from "../services/inventory";
import { toAppError, type AppError } from "../services/tauri";
import {
  MOVEMENT_LABELS,
  type RollPurchaseResult,
  type WidthInventoryDetail,
  type WidthStock,
} from "../types/inventory";
import { formatDateTime, formatMeters, formatRupiah } from "../utils/format";

const inputClass =
  "mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm tabular-nums focus:border-teal-700 focus:ring-1 focus:ring-teal-700 focus:outline-none";

export function InventoryPage() {
  const [stocks, setStocks] = useState<WidthStock[]>();
  const [error, setError] = useState<AppError>();
  const [openId, setOpenId] = useState<number | null>(null);

  const reload = useCallback(async () => {
    try {
      setStocks(await inventoryOverview());
      setError(undefined);
    } catch (e) {
      setError(toAppError(e));
    }
  }, []);

  useEffect(() => {
    void reload();
  }, [reload]);

  if (openId !== null) {
    return (
      <WidthInventoryView
        widthOptionId={openId}
        onBack={() => {
          setOpenId(null);
          void reload();
        }}
      />
    );
  }

  return (
    <div className="mx-auto max-w-6xl px-8 py-8">
      <h1 className="text-xl font-semibold tracking-tight">Stok Roll</h1>
      <p className="mt-1 text-sm text-slate-500">
        Stok tiap lebar bahan dihitung sejak roll pertamanya dicatat. Pemakaian dipotong otomatis
        saat pesanan disimpan, roll terlama lebih dulu.
      </p>

      {error && (
        <p role="alert" className="mt-6 rounded-md bg-red-50 px-4 py-3 text-sm text-red-700">
          {error.message}
        </p>
      )}

      <section className="mt-6 overflow-hidden rounded-lg border border-slate-200 bg-white">
        {!stocks ? (
          <p className="px-5 py-4 text-sm text-slate-500">Memuat stok…</p>
        ) : stocks.length === 0 ? (
          <div className="px-5 py-10 text-center">
            <p className="text-sm font-medium">Belum ada lebar bahan.</p>
            <p className="mt-1 text-sm text-slate-500">Tambahkan material dan lebar di menu Material.</p>
          </div>
        ) : (
          <table className="w-full text-left text-sm">
            <thead className="border-b border-slate-200 bg-slate-50 text-slate-500">
              <tr>
                <th scope="col" className="px-5 py-3 font-medium">Bahan</th>
                <th scope="col" className="px-5 py-3 text-right font-medium">Roll</th>
                <th scope="col" className="px-5 py-3 text-right font-medium">Sisa</th>
                <th scope="col" className="px-5 py-3 text-right font-medium">Nilai persediaan</th>
                <th scope="col" className="px-5 py-3 text-right font-medium">Kekurangan</th>
                <th scope="col" className="px-5 py-3">
                  <span className="sr-only">Aksi</span>
                </th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100 tabular-nums">
              {stocks.map((s) => {
                const inactive = !s.materialActive || !s.widthActive;
                return (
                  <tr key={s.widthOptionId} className={inactive ? "text-slate-400" : ""}>
                    <td className="px-5 py-3">
                      <span className="font-medium">{s.materialName}</span> {formatMeters(s.widthM)} m
                      {inactive && <span className="ml-2 text-xs">(nonaktif)</span>}
                    </td>
                    {s.tracked ? (
                      <>
                        <td className="px-5 py-3 text-right">{s.rollCount}</td>
                        <td className="px-5 py-3 text-right">{formatMeters(s.remainingM)} m</td>
                        <td className="px-5 py-3 text-right">{formatRupiah(s.stockValue)}</td>
                        <td className="px-5 py-3 text-right">
                          {s.rollsToBuy > 0 ? (
                            <span className="font-medium text-amber-700">
                              {formatMeters(s.openShortageM)} m · beli {s.rollsToBuy} roll
                            </span>
                          ) : (
                            "—"
                          )}
                        </td>
                      </>
                    ) : (
                      <td colSpan={4} className="px-5 py-3 text-right text-slate-400">
                        Belum ada roll yang dicatat
                      </td>
                    )}
                    <td className="px-5 py-3 text-right">
                      <button
                        type="button"
                        onClick={() => setOpenId(s.widthOptionId)}
                        className="font-medium text-teal-700 hover:underline"
                        aria-label={`Kelola stok ${s.materialName} ${formatMeters(s.widthM)} m`}
                      >
                        Kelola
                      </button>
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        )}
      </section>
    </div>
  );
}

function WidthInventoryView({ widthOptionId, onBack }: { widthOptionId: number; onBack: () => void }) {
  const [detail, setDetail] = useState<WidthInventoryDetail>();
  const [error, setError] = useState<AppError>();

  const reload = useCallback(async () => {
    try {
      setDetail(await widthInventory(widthOptionId));
      setError(undefined);
    } catch (e) {
      setError(toAppError(e));
    }
  }, [widthOptionId]);

  useEffect(() => {
    void reload();
  }, [reload]);

  const s = detail?.stock;

  return (
    <div className="mx-auto max-w-6xl px-8 py-8">
      <button type="button" onClick={onBack} className="text-sm font-medium text-teal-700 hover:underline">
        ← Kembali ke ringkasan stok
      </button>
      {error && (
        <p role="alert" className="mt-4 rounded-md bg-red-50 px-4 py-3 text-sm text-red-700">
          {error.message}
        </p>
      )}
      {!detail || !s ? (
        !error && <p className="mt-6 text-sm text-slate-500">Memuat stok…</p>
      ) : (
        <>
          <h1 className="mt-3 text-xl font-semibold tracking-tight">
            Stok {s.materialName} {formatMeters(s.widthM)} m
          </h1>

          <dl className="mt-6 grid gap-4 text-sm tabular-nums sm:grid-cols-4">
            <Stat label="Sisa bahan" value={`${formatMeters(s.remainingM)} m`} hint={`${s.rollCount} roll`} />
            <Stat label="Nilai persediaan" value={formatRupiah(s.stockValue)} />
            <Stat label="Kekurangan pesanan" value={`${formatMeters(s.openShortageM)} m`} warn={s.rollsToBuy > 0} />
            <Stat
              label="Perlu beli"
              value={`${s.rollsToBuy} roll`}
              hint={`@ ${formatMeters(s.rollLengthM)} m`}
              warn={s.rollsToBuy > 0}
            />
          </dl>

          <PurchaseForm stock={s} onSaved={reload} />

          {detail.openShortages.length > 0 && (
            <Section title="Kekurangan yang menunggu pembelian">
              <table className="w-full text-left text-sm tabular-nums">
                <thead className="text-slate-500">
                  <tr>
                    <th className="px-5 py-2 font-medium">Pesanan</th>
                    <th className="px-5 py-2 font-medium">Tanggal</th>
                    <th className="px-5 py-2 text-right font-medium">Belum terpenuhi</th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-slate-100">
                  {detail.openShortages.map((x) => (
                    <tr key={x.id}>
                      <td className="px-5 py-2 font-medium">{x.orderNumber}</td>
                      <td className="px-5 py-2">{formatDateTime(x.createdAt)}</td>
                      <td className="px-5 py-2 text-right text-amber-700">
                        {formatMeters(x.remainingM)} m dari {formatMeters(x.shortageM)} m
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </Section>
          )}

          <Section title="Roll (terlama dipakai lebih dulu)">
            {detail.rolls.length === 0 ? (
              <p className="px-5 py-4 text-sm text-slate-500">Belum ada roll. Catat pembelian di atas.</p>
            ) : (
              <table className="w-full text-left text-sm tabular-nums">
                <thead className="text-slate-500">
                  <tr>
                    <th className="px-5 py-2 font-medium">Roll</th>
                    <th className="px-5 py-2 font-medium">Dibeli</th>
                    <th className="px-5 py-2 text-right font-medium">Panjang</th>
                    <th className="px-5 py-2 text-right font-medium">Sisa</th>
                    <th className="px-5 py-2 text-right font-medium">Harga beli</th>
                    <th className="px-5 py-2 text-right font-medium">Nilai sisa</th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-slate-100">
                  {detail.rolls.map((r) => (
                    <tr key={r.id} className={r.remainingLengthM === "0" ? "text-slate-400" : ""}>
                      <td className="px-5 py-2 font-medium">#{r.id}</td>
                      <td className="px-5 py-2">{formatDateTime(r.purchasedAt)}</td>
                      <td className="px-5 py-2 text-right">{formatMeters(r.rollLengthM)} m</td>
                      <td className="px-5 py-2 text-right">{formatMeters(r.remainingLengthM)} m</td>
                      <td className="px-5 py-2 text-right">{formatRupiah(r.purchasePrice)}</td>
                      <td className="px-5 py-2 text-right">{formatRupiah(r.stockValue)}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            )}
          </Section>

          <Section title="Pergerakan stok terbaru">
            {detail.movements.length === 0 ? (
              <p className="px-5 py-4 text-sm text-slate-500">Belum ada pergerakan.</p>
            ) : (
              <table className="w-full text-left text-sm tabular-nums">
                <thead className="text-slate-500">
                  <tr>
                    <th className="px-5 py-2 font-medium">Waktu</th>
                    <th className="px-5 py-2 font-medium">Jenis</th>
                    <th className="px-5 py-2 font-medium">Roll</th>
                    <th className="px-5 py-2 font-medium">Pesanan</th>
                    <th className="px-5 py-2 text-right font-medium">Panjang</th>
                  </tr>
                </thead>
                <tbody className="divide-y divide-slate-100">
                  {detail.movements.map((m) => {
                    const label = MOVEMENT_LABELS[m.movementType];
                    return (
                      <tr key={m.id}>
                        <td className="px-5 py-2">{formatDateTime(m.createdAt)}</td>
                        <td className="px-5 py-2">{label.label}</td>
                        <td className="px-5 py-2">#{m.rollId}</td>
                        <td className="px-5 py-2">{m.orderNumber ?? "—"}</td>
                        <td
                          className={`px-5 py-2 text-right font-medium ${
                            label.sign === "+" ? "text-teal-700" : "text-slate-700"
                          }`}
                        >
                          {label.sign}
                          {formatMeters(m.lengthM)} m
                        </td>
                      </tr>
                    );
                  })}
                </tbody>
              </table>
            )}
          </Section>
        </>
      )}
    </div>
  );
}

function Stat({ label, value, hint, warn }: { label: string; value: string; hint?: string; warn?: boolean }) {
  return (
    <div className="rounded-lg border border-slate-200 bg-white px-4 py-3">
      <dt className="text-slate-500">{label}</dt>
      <dd className={`mt-1 text-lg font-semibold ${warn ? "text-amber-700" : ""}`}>{value}</dd>
      {hint && <dd className="text-xs text-slate-500">{hint}</dd>}
    </div>
  );
}

function Section({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <section className="mt-6 overflow-hidden rounded-lg border border-slate-200 bg-white">
      <h2 className="border-b border-slate-200 px-5 py-3 text-sm font-medium">{title}</h2>
      {children}
    </section>
  );
}

function PurchaseForm({ stock, onSaved }: { stock: WidthStock; onSaved: () => Promise<void> }) {
  const [rollCount, setRollCount] = useState(stock.rollsToBuy > 0 ? String(stock.rollsToBuy) : "1");
  const [rollLengthM, setRollLengthM] = useState(formatMeters(stock.rollLengthM));
  const [purchasePrice, setPurchasePrice] = useState("");
  const [notes, setNotes] = useState("");
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<AppError>();
  const [result, setResult] = useState<RollPurchaseResult>();

  async function submit(e: FormEvent) {
    e.preventDefault();
    setSaving(true);
    setError(undefined);
    setResult(undefined);
    try {
      const r = await recordRollPurchase({
        widthOptionId: stock.widthOptionId,
        rollCount,
        rollLengthM,
        purchasePrice,
        notes,
      });
      setResult(r);
      setPurchasePrice("");
      setNotes("");
      setRollCount("1");
      // Kembali ke panjang standar agar panjang roll khusus tidak terbawa ke pembelian berikutnya.
      setRollLengthM(formatMeters(stock.rollLengthM));
      await onSaved();
    } catch (err) {
      setError(toAppError(err));
    } finally {
      setSaving(false);
    }
  }

  return (
    <form
      onSubmit={(e) => void submit(e)}
      aria-labelledby="purchase-title"
      className="mt-6 rounded-lg border border-slate-200 bg-white p-5"
    >
      <h2 id="purchase-title" className="text-sm font-medium">
        Catat pembelian roll
      </h2>
      <div className="mt-4 grid gap-4 sm:grid-cols-4">
        <Field id="purchase-count" label="Jumlah roll" value={rollCount} onChange={setRollCount} inputMode="numeric" />
        <Field id="purchase-length" label="Panjang per roll (m)" value={rollLengthM} onChange={setRollLengthM} />
        <Field
          id="purchase-price"
          label="Harga beli per roll (Rp)"
          value={purchasePrice}
          onChange={setPurchasePrice}
          placeholder="contoh 1.500.000"
        />
        <Field id="purchase-notes" label="Catatan (opsional)" value={notes} onChange={setNotes} inputMode="text" />
      </div>
      {error && (
        <p role="alert" className="mt-3 text-sm text-red-700">
          {error.message}
        </p>
      )}
      {result && (
        <p role="status" className="mt-3 rounded-md bg-teal-50 px-3 py-2 text-sm text-teal-800">
          {result.rollsCreated} roll dicatat.
          {result.fulfilledShortageM !== "0" &&
            ` Kekurangan pesanan ${formatMeters(result.fulfilledShortageM)} m langsung dipenuhi dari roll ini.`}
        </p>
      )}
      <button
        type="submit"
        disabled={saving}
        className="mt-4 rounded-md bg-teal-700 px-4 py-2 text-sm font-medium text-white hover:bg-teal-800 disabled:opacity-60"
      >
        {saving ? "Menyimpan…" : "Catat pembelian"}
      </button>
    </form>
  );
}

function Field({
  id,
  label,
  value,
  onChange,
  placeholder,
  inputMode = "decimal",
}: {
  id: string;
  label: string;
  value: string;
  onChange: (v: string) => void;
  placeholder?: string;
  inputMode?: "decimal" | "numeric" | "text";
}) {
  return (
    <div>
      <label htmlFor={id} className="block text-sm font-medium text-slate-700">
        {label}
      </label>
      <input
        id={id}
        value={value}
        onChange={(e) => onChange(e.target.value)}
        placeholder={placeholder}
        inputMode={inputMode}
        className={inputClass}
      />
    </div>
  );
}
