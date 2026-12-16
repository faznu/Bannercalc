import { useState, type FormEvent } from "react";
import { useMaterials } from "../hooks/useMaterials";
import { createMaterial, setMaterialActive, updateMaterial } from "../services/materials";
import { toAppError, type AppError } from "../services/tauri";
import type { Material } from "../types/material";
import { MaterialWidthsPage } from "./MaterialWidthsPage";

/** `null` = form tertutup, `"new"` = tambah, Material = edit. */
type Editing = null | "new" | Material;

export function MaterialsPage() {
  const { materials, error: loadError, reload } = useMaterials();
  const [editing, setEditing] = useState<Editing>(null);
  const [actionError, setActionError] = useState<AppError>();
  const [widthsOf, setWidthsOf] = useState<Material | null>(null);

  if (widthsOf) {
    return <MaterialWidthsPage material={widthsOf} onBack={() => setWidthsOf(null)} />;
  }

  async function toggleActive(m: Material) {
    setActionError(undefined);
    try {
      await setMaterialActive(m.id, !m.isActive);
      await reload();
    } catch (e) {
      setActionError(toAppError(e));
    }
  }

  return (
    <div className="mx-auto max-w-5xl px-8 py-8">
      <div className="flex items-start justify-between gap-4">
        <div>
          <h1 className="text-xl font-semibold tracking-tight">Material</h1>
          <p className="mt-1 text-sm text-slate-500">
            Daftar bahan cetak. Material nonaktif tetap tersimpan untuk riwayat pesanan.
          </p>
        </div>
        {editing === null && (
          <button
            type="button"
            onClick={() => setEditing("new")}
            className="rounded-md bg-teal-700 px-4 py-2 text-sm font-medium text-white hover:bg-teal-800 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-teal-700"
          >
            Tambah material
          </button>
        )}
      </div>

      {editing !== null && (
        <MaterialForm
          key={editing === "new" ? "new" : editing.id}
          material={editing === "new" ? undefined : editing}
          onCancel={() => setEditing(null)}
          onSaved={async () => {
            setEditing(null);
            await reload();
          }}
        />
      )}

      {(loadError ?? actionError) && (
        <p role="alert" className="mt-6 rounded-md bg-red-50 px-4 py-3 text-sm text-red-700">
          {(loadError ?? actionError)?.message}
        </p>
      )}

      <section className="mt-6 overflow-hidden rounded-lg border border-slate-200 bg-white">
        {!materials ? (
          <p className="px-5 py-4 text-sm text-slate-500">Memuat material…</p>
        ) : materials.length === 0 ? (
          <div className="px-5 py-10 text-center">
            <p className="text-sm font-medium">Belum ada material.</p>
            <p className="mt-1 text-sm text-slate-500">
              Tambahkan bahan pertama, misalnya Vinyl 280.
            </p>
          </div>
        ) : (
          <table className="w-full text-left text-sm">
            <thead className="border-b border-slate-200 bg-slate-50 text-slate-500">
              <tr>
                <th scope="col" className="px-5 py-3 font-medium">Nama</th>
                <th scope="col" className="px-5 py-3 font-medium">Deskripsi</th>
                <th scope="col" className="px-5 py-3 font-medium">Status</th>
                <th scope="col" className="px-5 py-3">
                  <span className="sr-only">Aksi</span>
                </th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100">
              {materials.map((m) => (
                <tr key={m.id} className={m.isActive ? "" : "text-slate-400"}>
                  <td className="px-5 py-3 font-medium">{m.name}</td>
                  <td className="px-5 py-3">{m.description || "—"}</td>
                  <td className="px-5 py-3">
                    <span
                      className={
                        m.isActive
                          ? "rounded-full bg-teal-50 px-2 py-0.5 text-xs font-medium text-teal-800"
                          : "rounded-full bg-slate-100 px-2 py-0.5 text-xs font-medium text-slate-500"
                      }
                    >
                      {m.isActive ? "Aktif" : "Nonaktif"}
                    </span>
                  </td>
                  <td className="space-x-3 px-5 py-3 text-right whitespace-nowrap">
                    <button
                      type="button"
                      onClick={() => setWidthsOf(m)}
                      className="font-medium text-teal-700 hover:underline"
                      aria-label={`Lebar & harga ${m.name}`}
                    >
                      Lebar & harga
                    </button>
                    <button
                      type="button"
                      onClick={() => setEditing(m)}
                      className="font-medium text-teal-700 hover:underline"
                      aria-label={`Edit ${m.name}`}
                    >
                      Edit
                    </button>
                    <button
                      type="button"
                      onClick={() => void toggleActive(m)}
                      className="font-medium text-slate-600 hover:underline"
                      aria-label={`${m.isActive ? "Nonaktifkan" : "Aktifkan"} ${m.name}`}
                    >
                      {m.isActive ? "Nonaktifkan" : "Aktifkan"}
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

function MaterialForm({
  material,
  onCancel,
  onSaved,
}: {
  material?: Material;
  onCancel: () => void;
  onSaved: () => Promise<void>;
}) {
  const [name, setName] = useState(material?.name ?? "");
  const [description, setDescription] = useState(material?.description ?? "");
  const [error, setError] = useState<AppError>();
  const [saving, setSaving] = useState(false);

  async function submit(e: FormEvent) {
    e.preventDefault();
    setSaving(true);
    setError(undefined);
    try {
      const input = { name, description };
      if (material) await updateMaterial(material.id, input);
      else await createMaterial(input);
      await onSaved();
    } catch (err) {
      setError(toAppError(err));
      setSaving(false);
    }
  }

  return (
    <form
      onSubmit={(e) => void submit(e)}
      className="mt-6 rounded-lg border border-slate-200 bg-white p-5"
      aria-labelledby="material-form-title"
    >
      <h2 id="material-form-title" className="text-sm font-medium">
        {material ? `Edit material: ${material.name}` : "Tambah material"}
      </h2>

      <div className="mt-4 grid gap-4 sm:grid-cols-2">
        <div>
          <label htmlFor="material-name" className="block text-sm font-medium text-slate-700">
            Nama material
          </label>
          <input
            id="material-name"
            value={name}
            onChange={(e) => setName(e.target.value)}
            maxLength={100}
            autoFocus
            required
            aria-invalid={error?.code === "VALIDATION" || error?.code === "CONFLICT"}
            aria-describedby={error ? "material-form-error" : undefined}
            className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm focus:border-teal-700 focus:ring-1 focus:ring-teal-700 focus:outline-none"
          />
        </div>
        <div>
          <label htmlFor="material-description" className="block text-sm font-medium text-slate-700">
            Deskripsi <span className="font-normal text-slate-400">(opsional)</span>
          </label>
          <input
            id="material-description"
            value={description}
            onChange={(e) => setDescription(e.target.value)}
            maxLength={500}
            className="mt-1 w-full rounded-md border border-slate-300 px-3 py-2 text-sm focus:border-teal-700 focus:ring-1 focus:ring-teal-700 focus:outline-none"
          />
        </div>
      </div>

      {error && (
        <p id="material-form-error" role="alert" className="mt-3 text-sm text-red-700">
          {error.message}
        </p>
      )}

      <div className="mt-5 flex gap-3">
        <button
          type="submit"
          disabled={saving}
          className="rounded-md bg-teal-700 px-4 py-2 text-sm font-medium text-white hover:bg-teal-800 disabled:opacity-60"
        >
          {material ? "Simpan perubahan" : "Simpan material"}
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
