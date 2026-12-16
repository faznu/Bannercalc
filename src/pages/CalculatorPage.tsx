import { useEffect, useState } from "react";
import { useFinishingTypes } from "../hooks/useFinishingTypes";
import { useMaterials } from "../hooks/useMaterials";
import { StockShortageNotice } from "../components/StockShortageNotice";
import { useOrderQuote } from "../hooks/useOrderQuote";
import { saveOrder } from "../services/orders";
import { toAppError, type AppError } from "../services/tauri";
import { listWidthOptions } from "../services/widthOptions";
import type { ItemDraft } from "../types/calculator";
import { FINISHING_UNIT_LABELS, type FinishingType } from "../types/finishing";
import type { Material } from "../types/material";
import type { OrderDetail } from "../types/order";
import type { ItemQuoteOutcome, OrderQuote } from "../types/pricing";
import type { WidthOption } from "../types/widthOption";
import { isReadyToQuote, newItemDraft, toOrderRequest } from "../utils/calculator";
import { formatMeters, formatRupiah } from "../utils/format";

const inputClass =
  "mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm tabular-nums focus:border-teal-700 focus:ring-1 focus:ring-teal-700 focus:outline-none";

export function CalculatorPage() {
  const { materials: allMaterials, error: materialsError } = useMaterials();
  const { finishings: allFinishings, error: finishingsError } = useFinishingTypes();
  const materials = allMaterials?.filter((m) => m.isActive);
  const finishings = allFinishings?.filter((f) => f.isActive) ?? [];

  const [drafts, setDrafts] = useState<ItemDraft[]>(() => [newItemDraft(null)]);
  const [widthsByMaterial, setWidthsByMaterial] = useState<Record<number, WidthOption[]>>({});
  const [catalogError, setCatalogError] = useState<AppError>();
  const [showCost, setShowCost] = useState(false);
  const { quote, outcomes, error: quoteError, pending } = useOrderQuote(drafts);

  // Item tanpa material otomatis memakai material aktif pertama.
  const firstMaterialId = materials?.[0]?.id ?? null;
  useEffect(() => {
    if (firstMaterialId === null) return;
    setDrafts((ds) =>
      ds.some((d) => d.materialId === null)
        ? ds.map((d) => (d.materialId === null ? { ...d, materialId: firstMaterialId } : d))
        : ds,
    );
  }, [firstMaterialId]);

  // Muat daftar lebar untuk setiap material yang dipakai (sekali per material).
  const materialIdsKey = [...new Set(drafts.map((d) => d.materialId))].join(",");
  useEffect(() => {
    const ids = materialIdsKey
      .split(",")
      .filter((s) => s !== "" && s !== "null")
      .map(Number)
      .filter((id) => !(id in widthsByMaterial));
    for (const id of ids) {
      listWidthOptions(id)
        .then((ws) => setWidthsByMaterial((m) => ({ ...m, [id]: ws })))
        .catch((e: unknown) => setCatalogError(toAppError(e)));
    }
  }, [materialIdsKey, widthsByMaterial]);

  const update = (key: number, patch: Partial<ItemDraft>) =>
    setDrafts((ds) => ds.map((d) => (d.key === key ? { ...d, ...patch } : d)));

  const pageError = materialsError ?? finishingsError ?? catalogError ?? quoteError;

  return (
    <div className="mx-auto max-w-6xl px-8 py-8">
      <h1 className="text-xl font-semibold tracking-tight">Kalkulator Harga</h1>
      <p className="mt-1 text-sm text-slate-500">
        Harga dihitung otomatis oleh sistem dari harga bahan dan finishing yang berlaku.
      </p>

      {pageError && (
        <p role="alert" className="mt-6 rounded-md bg-red-50 px-4 py-3 text-sm text-red-700">
          {pageError.message}
        </p>
      )}

      {materials && materials.length === 0 && (
        <p className="mt-6 rounded-md bg-amber-50 px-4 py-3 text-sm text-amber-800">
          Belum ada material aktif. Tambahkan material dan lebar bahan di menu Material.
        </p>
      )}

      <div className="mt-6 grid items-start gap-6 lg:grid-cols-[1fr_20rem]">
        <div className="space-y-4">
          {drafts.map((d, i) => (
            <ItemCard
              key={d.key}
              index={i}
              draft={d}
              materials={materials ?? []}
              widths={d.materialId !== null ? widthsByMaterial[d.materialId] : undefined}
              finishings={finishings}
              outcome={outcomes.get(d.key)}
              showCost={showCost}
              canRemove={drafts.length > 1}
              onChange={(patch) => update(d.key, patch)}
              onRemove={() => setDrafts((ds) => ds.filter((x) => x.key !== d.key))}
            />
          ))}
          <button
            type="button"
            onClick={() =>
              setDrafts((ds) => [...ds, newItemDraft(ds[ds.length - 1]?.materialId ?? firstMaterialId)])
            }
            className="w-full rounded-lg border border-dashed border-slate-300 px-4 py-3 text-sm font-medium text-teal-700 hover:border-teal-700 hover:bg-white"
          >
            + Tambah item
          </button>
        </div>

        <aside
          aria-label="Ringkasan harga"
          className="sticky top-6 rounded-lg border border-slate-200 bg-white p-5"
        >
          <h2 className="text-sm font-medium">Ringkasan</h2>
          <dl className={`mt-4 space-y-2 text-sm tabular-nums ${pending ? "opacity-60" : ""}`}>
            <SummaryRow label="Harga bahan" value={quote?.materialTotal} />
            <SummaryRow label="Finishing" value={quote?.finishingTotal} />
            <div className="border-t border-slate-200 pt-3">
              <dt className="text-slate-500">Total harga jual</dt>
              <dd className="mt-1 text-2xl font-semibold tracking-tight" data-testid="grand-total">
                {quote ? formatRupiah(quote.grandTotal) : "—"}
              </dd>
            </div>
            {showCost && (
              <>
                <SummaryRow label="Estimasi modal" value={quote?.costTotal} />
                <SummaryRow label="Estimasi keuntungan" value={quote?.profit} />
              </>
            )}
          </dl>
          {quote && quote.invalidItems > 0 && (
            <p className="mt-3 text-xs text-amber-700">
              {quote.invalidItems} item belum valid dan belum masuk total.
            </p>
          )}
          {drafts.some((d) => !isReadyToQuote(d)) && (
            <p className="mt-3 text-xs text-slate-500">Item yang belum lengkap belum masuk total.</p>
          )}
          <SaveOrderPanel
            drafts={drafts}
            quote={quote}
            pending={pending}
            onSaved={() => setDrafts([newItemDraft(firstMaterialId)])}
          />
          <div className="mt-3 flex flex-col gap-2">
            <button
              type="button"
              onClick={() => setShowCost((s) => !s)}
              aria-pressed={showCost}
              className="rounded-md border border-slate-300 px-3 py-2 text-sm font-medium text-slate-700 hover:bg-slate-50"
            >
              {showCost ? "Sembunyikan modal" : "Tampilkan modal"}
            </button>
            <button
              type="button"
              onClick={() => setDrafts([newItemDraft(firstMaterialId)])}
              className="rounded-md px-3 py-2 text-sm font-medium text-slate-500 hover:bg-slate-50"
            >
              Mulai hitungan baru
            </button>
          </div>
        </aside>
      </div>
    </div>
  );
}

function SummaryRow({ label, value }: { label: string; value?: string }) {
  return (
    <div className="flex justify-between gap-4">
      <dt className="text-slate-500">{label}</dt>
      <dd className="font-medium">{value ? formatRupiah(value) : "—"}</dd>
    </div>
  );
}

function ItemCard({
  index,
  draft,
  materials,
  widths,
  finishings,
  outcome,
  showCost,
  canRemove,
  onChange,
  onRemove,
}: {
  index: number;
  draft: ItemDraft;
  materials: Material[];
  widths?: WidthOption[];
  finishings: FinishingType[];
  outcome?: ItemQuoteOutcome;
  showCost: boolean;
  canRemove: boolean;
  onChange: (patch: Partial<ItemDraft>) => void;
  onRemove: () => void;
}) {
  const id = (name: string) => `item-${draft.key}-${name}`;
  const selectableWidths = widths?.filter((w) => w.isActive && w.sellPricePerM !== null);
  const chosen = new Set(draft.finishings.map((f) => f.finishingTypeId));
  const finishingById = new Map(finishings.map((f) => [f.id, f]));
  const q = outcome?.quote ?? undefined;
  const ready = isReadyToQuote(draft);
  // Keliling dari hasil hitung valid terakhir (dihitung Rust). Tetap tersedia saat item sedang
  // tidak valid, misalnya tepat setelah finishing per meter ditambahkan dan jumlahnya masih kosong.
  const [lastPerimeterM, setLastPerimeterM] = useState<string>();
  useEffect(() => {
    if (q) setLastPerimeterM(q.suggestedPerimeterM);
  }, [q]);
  const setFinishingQty = (finishingTypeId: number, quantityPerPcs: string) =>
    onChange({
      finishings: draft.finishings.map((x) =>
        x.finishingTypeId === finishingTypeId ? { ...x, quantityPerPcs } : x,
      ),
    });

  return (
    <section
      aria-labelledby={id("title")}
      className="rounded-lg border border-slate-200 bg-white p-5"
    >
      <div className="flex items-center justify-between">
        <h2 id={id("title")} className="text-sm font-medium">
          Item {index + 1}
        </h2>
        {canRemove && (
          <button
            type="button"
            onClick={onRemove}
            className="text-sm font-medium text-slate-500 hover:text-red-700"
            aria-label={`Hapus item ${index + 1}`}
          >
            Hapus
          </button>
        )}
      </div>

      <div className="mt-4">
        <label htmlFor={id("material")} className="block text-sm font-medium text-slate-700">
          Material
        </label>
        <select
          id={id("material")}
          value={draft.materialId ?? ""}
          onChange={(e) =>
            onChange({
              materialId: e.target.value === "" ? null : Number(e.target.value),
              widthOptionId: null,
            })
          }
          className={inputClass}
        >
          <option value="" disabled>
            Pilih material
          </option>
          {materials.map((m) => (
            <option key={m.id} value={m.id}>
              {m.name}
            </option>
          ))}
        </select>
      </div>

      <fieldset className="mt-4">
        <legend className="text-sm font-medium text-slate-700">Lebar bahan</legend>
        {draft.materialId === null ? null : !selectableWidths ? (
          <p className="mt-2 text-sm text-slate-500">Memuat lebar bahan…</p>
        ) : selectableWidths.length === 0 ? (
          <p className="mt-2 text-sm text-amber-700">
            Material ini belum punya lebar aktif dengan harga. Atur di menu Material → Lebar & harga.
          </p>
        ) : (
          <div className="mt-2 flex flex-wrap gap-2">
            {selectableWidths.map((w) => (
              <label
                key={w.id}
                className={`flex cursor-pointer items-center gap-2 rounded-md border px-3 py-2 text-sm tabular-nums ${
                  draft.widthOptionId === w.id
                    ? "border-teal-700 bg-teal-50 text-teal-800"
                    : "border-slate-300"
                }`}
              >
                <input
                  type="radio"
                  name={id("width")}
                  checked={draft.widthOptionId === w.id}
                  onChange={() => onChange({ widthOptionId: w.id })}
                  className="accent-teal-700"
                />
                <span className="font-medium">{formatMeters(w.widthM)} m</span>
                <span className="text-slate-500">
                  {formatRupiah(w.sellPricePerM as string)}/m
                </span>
              </label>
            ))}
          </div>
        )}
      </fieldset>

      <div className="mt-4 grid gap-4 sm:grid-cols-3">
        <TextField
          id={id("length")}
          label="Panjang banner (m)"
          value={draft.lengthM}
          placeholder="contoh 2"
          onChange={(v) => onChange({ lengthM: v })}
        />
        <TextField
          id={id("width-banner")}
          label="Lebar banner (m)"
          value={draft.widthM}
          placeholder="contoh 1"
          onChange={(v) => onChange({ widthM: v })}
        />
        <TextField
          id={id("qty")}
          label="Jumlah (PCS)"
          value={draft.quantity}
          inputMode="numeric"
          onChange={(v) => onChange({ quantity: v })}
        />
      </div>

      <div className="mt-4">
        <p className="text-sm font-medium text-slate-700">Finishing</p>
        {draft.finishings.length > 0 && (
          <ul className="mt-2 divide-y divide-slate-100 rounded-md border border-slate-200">
            {draft.finishings.map((f) => {
              const type = finishingById.get(f.finishingTypeId);
              const line = q?.finishings.find((l) => l.finishingTypeId === f.finishingTypeId);
              const unit = type?.unit;
              return (
                <li key={f.finishingTypeId} className="flex flex-wrap items-center gap-3 px-3 py-2 text-sm">
                  <span className="min-w-28 font-medium">{type?.name ?? "Finishing nonaktif"}</span>
                  {unit && unit !== "fixed" ? (
                    <span className="flex items-center gap-2">
                      <input
                        aria-label={`Jumlah ${type?.name} per PCS`}
                        value={f.quantityPerPcs}
                        onChange={(e) => setFinishingQty(f.finishingTypeId, e.target.value)}
                        inputMode="decimal"
                        className="w-20 rounded-md border border-slate-300 px-2 py-1 text-sm tabular-nums focus:border-teal-700 focus:outline-none"
                      />
                      <span className="text-slate-500">
                        {FINISHING_UNIT_LABELS[unit].suffix} / PCS
                      </span>
                      {unit === "per_meter" && lastPerimeterM && (
                        <button
                          type="button"
                          onClick={() =>
                            setFinishingQty(f.finishingTypeId, formatMeters(lastPerimeterM))
                          }
                          className="text-xs font-medium text-teal-700 hover:underline"
                        >
                          Pakai keliling {formatMeters(lastPerimeterM)} m
                        </button>
                      )}
                    </span>
                  ) : (
                    <span className="text-slate-500">Harga tetap per item</span>
                  )}
                  <span className="ml-auto tabular-nums">
                    {line ? formatRupiah(line.subtotal) : ""}
                  </span>
                  <button
                    type="button"
                    onClick={() =>
                      onChange({
                        finishings: draft.finishings.filter(
                          (x) => x.finishingTypeId !== f.finishingTypeId,
                        ),
                      })
                    }
                    className="text-slate-400 hover:text-red-700"
                    aria-label={`Hapus finishing ${type?.name ?? ""}`}
                  >
                    ×
                  </button>
                </li>
              );
            })}
          </ul>
        )}
        <div className="mt-2 flex flex-wrap gap-2">
          {finishings
            .filter((f) => !chosen.has(f.id))
            .map((f) => (
              <button
                key={f.id}
                type="button"
                onClick={() =>
                  onChange({
                    finishings: [
                      ...draft.finishings,
                      {
                        finishingTypeId: f.id,
                        // Isian awal: 4 titik (sudut banner) atau keliling satu PCS; operator bisa mengubah.
                        quantityPerPcs:
                          f.unit === "per_point"
                            ? "4"
                            : f.unit === "per_meter" && lastPerimeterM
                              ? formatMeters(lastPerimeterM)
                              : "",
                      },
                    ],
                  })
                }
                className="rounded-full border border-slate-300 px-3 py-1 text-xs font-medium text-slate-600 hover:border-teal-700 hover:text-teal-700"
              >
                + {f.name}
              </button>
            ))}
        </div>
      </div>

      <div className="mt-5 rounded-md bg-slate-50 px-4 py-3 text-sm tabular-nums" aria-live="polite">
        {draft.widthOptionId === null ? (
          <p className="text-slate-500">Pilih material dan lebar bahan.</p>
        ) : !ready ? (
          <p className="text-slate-500">Isi panjang, lebar, dan jumlah PCS.</p>
        ) : outcome?.error ? (
          <p role="alert" className="text-red-700">
            {outcome.error.message}
          </p>
        ) : q ? (
          <div className="space-y-1">
            <p className="flex justify-between gap-4">
              <span className="text-slate-500">
                Bahan {formatMeters(q.material.materialLengthM)} m ×{" "}
                {formatRupiah(q.material.sellPricePerM)}
              </span>
              <span>{formatRupiah(q.material.materialSubtotal)}</span>
            </p>
            <p className="flex justify-between gap-4">
              <span className="text-slate-500">Finishing</span>
              <span>{formatRupiah(q.finishingSubtotal)}</span>
            </p>
            <p className="flex justify-between gap-4 font-semibold">
              <span>Total item</span>
              <span>{formatRupiah(q.lineTotal)}</span>
            </p>
            {showCost && (
              <p className="flex justify-between gap-4 text-slate-500">
                <span>Modal {formatRupiah(q.lineCost)}</span>
                <span>Untung {formatRupiah(q.lineProfit)}</span>
              </p>
            )}
          </div>
        ) : (
          <p className="text-slate-500">Menghitung…</p>
        )}
      </div>
    </section>
  );
}

function TextField({
  id,
  label,
  value,
  placeholder,
  inputMode = "decimal",
  onChange,
}: {
  id: string;
  label: string;
  value: string;
  placeholder?: string;
  inputMode?: "decimal" | "numeric";
  onChange: (value: string) => void;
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
        inputMode={inputMode}
        placeholder={placeholder}
        className={inputClass}
      />
    </div>
  );
}

/** Simpan pesanan. Rust menghitung ulang semua angka saat menyimpan. */
function SaveOrderPanel({
  drafts,
  quote,
  pending,
  onSaved,
}: {
  drafts: ItemDraft[];
  quote?: OrderQuote;
  pending: boolean;
  onSaved: () => void;
}) {
  const [customerName, setCustomerName] = useState("");
  const [notes, setNotes] = useState("");
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<AppError>();
  const [saved, setSaved] = useState<OrderDetail>();

  // Semua item harus lengkap dan valid menurut hasil hitung terbaru.
  const allValid =
    drafts.every(isReadyToQuote) &&
    !!quote &&
    !pending &&
    quote.invalidItems === 0 &&
    quote.validItems === drafts.length;

  async function save() {
    setSaving(true);
    setError(undefined);
    try {
      const order = await saveOrder({
        customerName,
        notes,
        items: toOrderRequest(drafts).requests,
      });
      setSaved(order);
      setCustomerName("");
      setNotes("");
      onSaved();
    } catch (e) {
      setError(toAppError(e));
    } finally {
      setSaving(false);
    }
  }

  return (
    <div className="mt-5 border-t border-slate-200 pt-4">
      <label htmlFor="order-customer" className="block text-sm font-medium text-slate-700">
        Nama pelanggan <span className="font-normal text-slate-400">(opsional)</span>
      </label>
      <input
        id="order-customer"
        value={customerName}
        onChange={(e) => setCustomerName(e.target.value)}
        maxLength={100}
        className={inputClass}
      />
      <label htmlFor="order-notes" className="mt-3 block text-sm font-medium text-slate-700">
        Catatan <span className="font-normal text-slate-400">(opsional)</span>
      </label>
      <input
        id="order-notes"
        value={notes}
        onChange={(e) => setNotes(e.target.value)}
        maxLength={500}
        className={inputClass}
      />
      <button
        type="button"
        disabled={!allValid || saving}
        onClick={() => void save()}
        className="mt-4 w-full rounded-md bg-teal-700 px-4 py-2 text-sm font-medium text-white hover:bg-teal-800 disabled:cursor-not-allowed disabled:opacity-50"
      >
        {saving ? "Menyimpan…" : "Simpan pesanan"}
      </button>
      {!allValid && !saving && (
        <p className="mt-2 text-xs text-slate-500">Lengkapi semua item yang valid untuk menyimpan.</p>
      )}
      {error && (
        <p role="alert" className="mt-2 text-sm text-red-700">
          {error.message}
        </p>
      )}
      {saved && !error && (
        <div className="mt-2 space-y-2">
          <p role="status" className="rounded-md bg-teal-50 px-3 py-2 text-sm text-teal-800">
            Pesanan {saved.orderNumber} tersimpan ({formatRupiah(saved.grandTotal)}). Lihat di menu Pesanan.
          </p>
          <StockShortageNotice shortages={saved.stockShortages} />
        </div>
      )}
    </div>
  );
}
