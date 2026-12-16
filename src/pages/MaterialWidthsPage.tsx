import { useState, type FormEvent } from "react";
import { useWidthOptions } from "../hooks/useWidthOptions";
import { toAppError, type AppError } from "../services/tauri";
import {
  createWidthOption,
  setWidthOptionActive,
  updateWidthOption,
} from "../services/widthOptions";
import type { Material } from "../types/material";
import type { WidthOption } from "../types/widthOption";
import { formatDecimalId, formatMeters, formatRupiah } from "../utils/format";

/** `null` = form tertutup, `"new"` = tambah, WidthOption = ubah. */
type Editing = null | "new" | WidthOption;

const inputClass =
  "mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm tabular-nums focus:border-teal-700 focus:ring-1 focus:ring-teal-700 focus:outline-none disabled:bg-slate-50 disabled:text-slate-500";

export function MaterialWidthsPage({
  material,
  onBack,
}: {
  material: Material;
  onBack: () => void;
}) {
  const { widths, error: loadError, reload } = useWidthOptions(material.id);
  const [editing, setEditing] = useState<Editing>(null);
  const [actionError, setActionError] = useState<AppError>();

  async function toggleActive(w: WidthOption) {
    setActionError(undefined);
    try {
      await setWidthOptionActive(w.id, !w.isActive);
      await reload();
    } catch (e) {
      setActionError(toAppError(e));
    }
  }

  const pageError = loadError ?? actionError;

  return (
    <div className="mx-auto max-w-5xl px-8 py-8">
      <button
        type="button"
        onClick={onBack}
        className="text-sm font-medium text-teal-700 hover:underline"
      >
        ← Kembali ke daftar material
      </button>
      <div className="mt-3 flex items-start justify-between gap-4">
        <div>
          <h1 className="text-xl font-semibold tracking-tight">Lebar & harga: {material.name}</h1>
          <p className="mt-1 text-sm text-slate-500">
            Harga per meter lari untuk tiap lebar bahan. Perubahan harga berlaku untuk perhitungan
            berikutnya; transaksi lama tidak berubah.
          </p>
        </div>
        {editing === null && (
          <button
            type="button"
            onClick={() => setEditing("new")}
            className="shrink-0 rounded-md bg-teal-700 px-4 py-2 text-sm font-medium text-white hover:bg-teal-800"
          >
            Tambah lebar
          </button>
        )}
      </div>

      {editing !== null && (
        <WidthForm
          key={editing === "new" ? "new" : editing.id}
          materialId={material.id}
          width={editing === "new" ? undefined : editing}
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
        {!widths ? (
          <p className="px-5 py-4 text-sm text-slate-500">Memuat lebar bahan…</p>
        ) : widths.length === 0 ? (
          <div className="px-5 py-10 text-center">
            <p className="text-sm font-medium">Belum ada lebar bahan.</p>
            <p className="mt-1 text-sm text-slate-500">
              Tambahkan lebar beserta harganya, misalnya 3,2 m dengan harga Rp48.000 per meter.
            </p>
          </div>
        ) : (
          <table className="w-full text-left text-sm">
            <thead className="border-b border-slate-200 bg-slate-50 text-slate-500">
              <tr>
                <th scope="col" className="px-5 py-3 font-medium">Lebar</th>
                <th scope="col" className="px-5 py-3 font-medium">Panjang roll</th>
                <th scope="col" className="px-5 py-3 text-right font-medium">Harga jual / m</th>
                <th scope="col" className="px-5 py-3 text-right font-medium">Modal / m</th>
                <th scope="col" className="px-5 py-3 font-medium">Status</th>
                <th scope="col" className="px-5 py-3">
                  <span className="sr-only">Aksi</span>
                </th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100 tabular-nums">
              {widths.map((w) => (
                <tr key={w.id} className={w.isActive ? "" : "text-slate-400"}>
                  <td className="px-5 py-3 font-medium">{formatMeters(w.widthM)} m</td>
                  <td className="px-5 py-3">{formatMeters(w.rollLengthM)} m</td>
                  <td className="px-5 py-3 text-right">
                    {w.sellPricePerM ? formatRupiah(w.sellPricePerM) : "—"}
                  </td>
                  <td className="px-5 py-3 text-right">
                    {w.costPricePerM ? formatRupiah(w.costPricePerM) : "—"}
                  </td>
                  <td className="px-5 py-3">
                    <span
                      className={
                        w.isActive
                          ? "rounded-full bg-teal-50 px-2 py-0.5 text-xs font-medium text-teal-800"
                          : "rounded-full bg-slate-100 px-2 py-0.5 text-xs font-medium text-slate-500"
                      }
                    >
                      {w.isActive ? "Aktif" : "Nonaktif"}
                    </span>
                  </td>
                  <td className="space-x-3 px-5 py-3 text-right whitespace-nowrap">
                    <button
                      type="button"
                      onClick={() => setEditing(w)}
                      className="font-medium text-teal-700 hover:underline"
                      aria-label={`Ubah lebar ${formatMeters(w.widthM)} m`}
                    >
                      Ubah
                    </button>
                    <button
                      type="button"
                      onClick={() => void toggleActive(w)}
                      className="font-medium text-slate-600 hover:underline"
                      aria-label={`${w.isActive ? "Nonaktifkan" : "Aktifkan"} lebar ${formatMeters(w.widthM)} m`}
                    >
                      {w.isActive ? "Nonaktifkan" : "Aktifkan"}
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

function WidthForm({
  materialId,
  width,
  onCancel,
  onSaved,
}: {
  materialId: number;
  width?: WidthOption;
  onCancel: () => void;
  onSaved: () => Promise<void>;
}) {
  // Isian awal memakai format yang sama dengan yang diterima parser Rust.
  const [widthM, setWidthM] = useState(width ? formatMeters(width.widthM) : "");
  const [rollLengthM, setRollLengthM] = useState(width ? formatMeters(width.rollLengthM) : "");
  const [sellPricePerM, setSellPricePerM] = useState(
    width?.sellPricePerM ? formatDecimalId(width.sellPricePerM, true) : "",
  );
  const [costPricePerM, setCostPricePerM] = useState(
    width?.costPricePerM ? formatDecimalId(width.costPricePerM, true) : "",
  );
  const [error, setError] = useState<AppError>();
  const [saving, setSaving] = useState(false);

  async function submit(e: FormEvent) {
    e.preventDefault();
    setSaving(true);
    setError(undefined);
    try {
      const prices = { rollLengthM, sellPricePerM, costPricePerM };
      if (width) await updateWidthOption(width.id, prices);
      else await createWidthOption(materialId, { widthM, ...prices });
      await onSaved();
    } catch (err) {
      setError(toAppError(err));
      setSaving(false);
    }
  }

  const fields: [id: string, label: string, hint: string, value: string, set: (v: string) => void][] = [
    ["width-roll", "Panjang roll (m)", "contoh 50", rollLengthM, setRollLengthM],
    ["width-sell", "Harga jual / meter (Rp)", "contoh 48.000", sellPricePerM, setSellPricePerM],
    ["width-cost", "Modal / meter (Rp)", "contoh 30.000", costPricePerM, setCostPricePerM],
  ];

  return (
    <form
      onSubmit={(e) => void submit(e)}
      className="mt-6 rounded-lg border border-slate-200 bg-white p-5"
      aria-labelledby="width-form-title"
    >
      <h2 id="width-form-title" className="text-sm font-medium">
        {width ? `Ubah lebar ${formatMeters(width.widthM)} m` : "Tambah lebar"}
      </h2>

      <div className="mt-4 grid gap-4 sm:grid-cols-4">
        <div>
          <label htmlFor="width-m" className="block text-sm font-medium text-slate-700">
            Lebar bahan (m)
          </label>
          <input
            id="width-m"
            value={widthM}
            onChange={(e) => setWidthM(e.target.value)}
            disabled={!!width}
            autoFocus={!width}
            inputMode="decimal"
            placeholder="contoh 3,2"
            className={inputClass}
          />
        </div>
        {fields.map(([id, label, hint, value, set], i) => (
          <div key={id}>
            <label htmlFor={id} className="block text-sm font-medium text-slate-700">
              {label}
            </label>
            <input
              id={id}
              value={value}
              onChange={(e) => set(e.target.value)}
              autoFocus={!!width && i === 0}
              inputMode="decimal"
              placeholder={hint}
              className={inputClass}
            />
          </div>
        ))}
      </div>

      {width && (
        <p className="mt-3 text-xs text-slate-500">
          Lebar tidak bisa diubah. Jika salah, nonaktifkan lalu tambahkan lebar yang benar.
        </p>
      )}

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
          {width ? "Simpan perubahan" : "Simpan lebar"}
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
