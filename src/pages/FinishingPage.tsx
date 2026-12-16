import { useState, type FormEvent } from "react";
import { useFinishingTypes } from "../hooks/useFinishingTypes";
import {
  createFinishingType,
  setFinishingTypeActive,
  updateFinishingType,
} from "../services/finishingTypes";
import { toAppError, type AppError } from "../services/tauri";
import { FINISHING_UNIT_LABELS, type FinishingType, type FinishingUnit } from "../types/finishing";
import { formatDecimalId, formatRupiah } from "../utils/format";

/** `null` = form tertutup, `"new"` = tambah, FinishingType = ubah. */
type Editing = null | "new" | FinishingType;

const UNITS: FinishingUnit[] = ["per_point", "per_meter", "fixed"];

const inputClass =
  "mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm tabular-nums focus:border-teal-700 focus:ring-1 focus:ring-teal-700 focus:outline-none";

export function FinishingPage() {
  const { finishings, error: loadError, reload } = useFinishingTypes();
  const [editing, setEditing] = useState<Editing>(null);
  const [actionError, setActionError] = useState<AppError>();

  async function toggleActive(f: FinishingType) {
    setActionError(undefined);
    try {
      await setFinishingTypeActive(f.id, !f.isActive);
      await reload();
    } catch (e) {
      setActionError(toAppError(e));
    }
  }

  const pageError = loadError ?? actionError;

  return (
    <div className="mx-auto max-w-5xl px-8 py-8">
      <div className="flex items-start justify-between gap-4">
        <div>
          <h1 className="text-xl font-semibold tracking-tight">Finishing</h1>
          <p className="mt-1 text-sm text-slate-500">
            Jenis finishing beserta harga jual dan modal. Jumlah titik atau meter diisi per PCS saat
            menghitung pesanan; harga tetap dikenakan sekali per item.
          </p>
        </div>
        {editing === null && (
          <button
            type="button"
            onClick={() => setEditing("new")}
            className="shrink-0 rounded-md bg-teal-700 px-4 py-2 text-sm font-medium text-white hover:bg-teal-800"
          >
            Tambah finishing
          </button>
        )}
      </div>

      {editing !== null && (
        <FinishingForm
          key={editing === "new" ? "new" : editing.id}
          finishing={editing === "new" ? undefined : editing}
          onCancel={() => setEditing(null)}
          onSaved={async () => {
            setEditing(null);
            await reload();
          }}
        />
      )}

      {pageError && (
        <p role="alert" className="mt-6 rounded-md bg-red-50 px-4 py-3 text-sm text-red-700">
          {pageError.message}
        </p>
      )}

      <section className="mt-6 overflow-hidden rounded-lg border border-slate-200 bg-white">
        {!finishings ? (
          <p className="px-5 py-4 text-sm text-slate-500">Memuat finishing…</p>
        ) : finishings.length === 0 ? (
          <div className="px-5 py-10 text-center">
            <p className="text-sm font-medium">Belum ada finishing.</p>
            <p className="mt-1 text-sm text-slate-500">
              Tambahkan finishing, misalnya mata ayam per titik atau lipat press per meter.
            </p>
          </div>
        ) : (
          <table className="w-full text-left text-sm">
            <thead className="border-b border-slate-200 bg-slate-50 text-slate-500">
              <tr>
                <th scope="col" className="px-5 py-3 font-medium">Nama</th>
                <th scope="col" className="px-5 py-3 font-medium">Satuan</th>
                <th scope="col" className="px-5 py-3 text-right font-medium">Harga jual</th>
                <th scope="col" className="px-5 py-3 text-right font-medium">Modal</th>
                <th scope="col" className="px-5 py-3 font-medium">Status</th>
                <th scope="col" className="px-5 py-3">
                  <span className="sr-only">Aksi</span>
                </th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100 tabular-nums">
              {finishings.map((f) => {
                const suffix = FINISHING_UNIT_LABELS[f.unit].suffix;
                return (
                  <tr key={f.id} className={f.isActive ? "" : "text-slate-400"}>
                    <td className="px-5 py-3 font-medium">{f.name}</td>
                    <td className="px-5 py-3">{FINISHING_UNIT_LABELS[f.unit].option}</td>
                    <td className="px-5 py-3 text-right">
                      {formatRupiah(f.sellPrice)} / {suffix}
                    </td>
                    <td className="px-5 py-3 text-right">
                      {formatRupiah(f.costPrice)} / {suffix}
                    </td>
                    <td className="px-5 py-3">
                      <span
                        className={
                          f.isActive
                            ? "rounded-full bg-teal-50 px-2 py-0.5 text-xs font-medium text-teal-800"
                            : "rounded-full bg-slate-100 px-2 py-0.5 text-xs font-medium text-slate-500"
                        }
                      >
                        {f.isActive ? "Aktif" : "Nonaktif"}
                      </span>
                    </td>
                    <td className="space-x-3 px-5 py-3 text-right whitespace-nowrap">
                      <button
                        type="button"
                        onClick={() => setEditing(f)}
                        className="font-medium text-teal-700 hover:underline"
                        aria-label={`Ubah ${f.name}`}
                      >
                        Ubah
                      </button>
                      <button
                        type="button"
                        onClick={() => void toggleActive(f)}
                        className="font-medium text-slate-600 hover:underline"
                        aria-label={`${f.isActive ? "Nonaktifkan" : "Aktifkan"} ${f.name}`}
                      >
                        {f.isActive ? "Nonaktifkan" : "Aktifkan"}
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

function FinishingForm({
  finishing,
  onCancel,
  onSaved,
}: {
  finishing?: FinishingType;
  onCancel: () => void;
  onSaved: () => Promise<void>;
}) {
  const [name, setName] = useState(finishing?.name ?? "");
  const [unit, setUnit] = useState<FinishingUnit>(finishing?.unit ?? "per_point");
  // Isian awal memakai format yang diterima parser Rust (titik ribuan, koma desimal).
  const [sellPrice, setSellPrice] = useState(
    finishing ? formatDecimalId(finishing.sellPrice, true) : "",
  );
  const [costPrice, setCostPrice] = useState(
    finishing ? formatDecimalId(finishing.costPrice, true) : "",
  );
  const [error, setError] = useState<AppError>();
  const [saving, setSaving] = useState(false);

  async function submit(e: FormEvent) {
    e.preventDefault();
    setSaving(true);
    setError(undefined);
    try {
      const input = { name, unit, sellPrice, costPrice };
      if (finishing) await updateFinishingType(finishing.id, input);
      else await createFinishingType(input);
      await onSaved();
    } catch (err) {
      setError(toAppError(err));
      setSaving(false);
    }
  }

  const suffix = FINISHING_UNIT_LABELS[unit].suffix;

  return (
    <form
      onSubmit={(e) => void submit(e)}
      className="mt-6 rounded-lg border border-slate-200 bg-white p-5"
      aria-labelledby="finishing-form-title"
    >
      <h2 id="finishing-form-title" className="text-sm font-medium">
        {finishing ? `Ubah finishing: ${finishing.name}` : "Tambah finishing"}
      </h2>

      <div className="mt-4 grid gap-4 sm:grid-cols-3">
        <div>
          <label htmlFor="finishing-name" className="block text-sm font-medium text-slate-700">
            Nama finishing
          </label>
          <input
            id="finishing-name"
            value={name}
            onChange={(e) => setName(e.target.value)}
            maxLength={100}
            autoFocus
            className={inputClass}
          />
        </div>
        <div>
          <label htmlFor="finishing-sell" className="block text-sm font-medium text-slate-700">
            Harga jual (Rp / {suffix})
          </label>
          <input
            id="finishing-sell"
            value={sellPrice}
            onChange={(e) => setSellPrice(e.target.value)}
            inputMode="decimal"
            placeholder="contoh 500"
            className={inputClass}
          />
        </div>
        <div>
          <label htmlFor="finishing-cost" className="block text-sm font-medium text-slate-700">
            Modal (Rp / {suffix})
          </label>
          <input
            id="finishing-cost"
            value={costPrice}
            onChange={(e) => setCostPrice(e.target.value)}
            inputMode="decimal"
            placeholder="contoh 200"
            className={inputClass}
          />
        </div>
      </div>

      <fieldset className="mt-4">
        <legend className="text-sm font-medium text-slate-700">Satuan harga</legend>
        <div className="mt-2 flex flex-wrap gap-3">
          {UNITS.map((u) => (
            <label
              key={u}
              className={`flex cursor-pointer items-center gap-2 rounded-md border px-3 py-2 text-sm ${
                unit === u ? "border-teal-700 bg-teal-50 text-teal-800" : "border-slate-300"
              }`}
            >
              <input
                type="radio"
                name="finishing-unit"
                value={u}
                checked={unit === u}
                onChange={() => setUnit(u)}
                className="accent-teal-700"
              />
              {FINISHING_UNIT_LABELS[u].option}
            </label>
          ))}
        </div>
      </fieldset>

      {error && (
        <p role="alert" className="mt-3 text-sm text-red-700">
          {error.message}
        </p>
      )}

      <div className="mt-5 flex gap-3">
        <button
          type="submit"
          disabled={saving}
          className="rounded-md bg-teal-700 px-4 py-2 text-sm font-medium text-white hover:bg-teal-800 disabled:opacity-60"
        >
          {finishing ? "Simpan perubahan" : "Simpan finishing"}
        </button>
        <button
          type="button"
          onClick={onCancel}
          className="rounded-md border border-slate-300 px-4 py-2 text-sm font-medium text-slate-700 hover:bg-slate-50"
        >
          Batal
        </button>
      </div>
    </form>
  );
}
