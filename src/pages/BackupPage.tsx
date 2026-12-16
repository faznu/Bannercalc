import { useCallback, useEffect, useState } from "react";
import {
  backupDatabase,
  backupOverview,
  cancelRestore,
  commitRestore,
  stageRestore,
} from "../services/backup";
import { toAppError, type AppError } from "../services/tauri";
import type { BackupOverview, BackupResult, RestorePreview } from "../types/backup";
import { formatBytes, formatDateTime } from "../utils/format";

const primaryButton =
  "rounded-md bg-teal-700 px-4 py-2 text-sm font-medium text-white hover:bg-teal-800 disabled:opacity-60";
const secondaryButton =
  "rounded-md border border-slate-300 bg-white px-4 py-2 text-sm font-medium hover:bg-slate-50 disabled:opacity-60";

type Busy = "backup" | "stage" | "commit" | null;

export function BackupPage() {
  const [overview, setOverview] = useState<BackupOverview>();
  const [error, setError] = useState<AppError>();
  const [busy, setBusy] = useState<Busy>(null);
  const [saved, setSaved] = useState<BackupResult>();
  const [preview, setPreview] = useState<RestorePreview>();

  const reload = useCallback(async () => {
    try {
      setOverview(await backupOverview());
    } catch (e) {
      setError(toAppError(e));
    }
  }, []);

  useEffect(() => {
    void reload();
  }, [reload]);

  const run = async (kind: Exclude<Busy, null>, action: () => Promise<void>) => {
    setBusy(kind);
    setError(undefined);
    try {
      await action();
    } catch (e) {
      setError(toAppError(e));
    } finally {
      setBusy(null);
    }
  };

  const makeBackup = () =>
    run("backup", async () => {
      setSaved(undefined);
      const result = await backupDatabase();
      if (result) setSaved(result);
    });

  const chooseBackup = () =>
    run("stage", async () => {
      setSaved(undefined);
      setPreview((await stageRestore()) ?? undefined);
    });

  const cancel = () =>
    run("stage", async () => {
      await cancelRestore();
      setPreview(undefined);
    });

  // Aplikasi dibuka ulang oleh Rust setelah ini; busy dibiarkan agar tombol tidak bisa diklik lagi.
  const confirmRestore = async () => {
    setBusy("commit");
    setError(undefined);
    try {
      await commitRestore();
    } catch (e) {
      setError(toAppError(e));
      setBusy(null);
    }
  };

  return (
    <div className="mx-auto max-w-4xl px-8 py-8">
      <h1 className="text-xl font-semibold tracking-tight">Backup & Pemulihan</h1>
      <p className="mt-1 text-sm text-slate-500">
        Simpan salinan database ke flashdisk atau folder lain secara berkala. Semua data (material,
        harga, pesanan, stok) ada di satu file.
      </p>

      {error && (
        <p role="alert" className="mt-6 rounded-md bg-red-50 px-4 py-3 text-sm text-red-700">
          {error.message}
        </p>
      )}
      {overview?.pendingRestoreFailed && (
        <p role="alert" className="mt-6 rounded-md bg-red-50 px-4 py-3 text-sm text-red-700">
          Pemulihan yang sudah dikonfirmasi belum bisa diterapkan; data lama masih dipakai. Tutup
          semua jendela BannerCalc lalu buka lagi. Bila tetap gagal, lihat file log aplikasi.
        </p>
      )}
      {overview?.lastRestore && (
        <p role="status" className="mt-6 rounded-md bg-slate-100 px-4 py-3 text-sm text-slate-700">
          Data dipulihkan dari <span className="font-medium">{overview.lastRestore.sourceFile}</span>{" "}
          pada {formatDateTime(overview.lastRestore.restoredAt)}.
        </p>
      )}

      <section className="mt-6 rounded-lg border border-slate-200 bg-white px-5 py-4">
        <h2 className="text-sm font-medium">Buat backup</h2>
        <p className="mt-1 text-sm text-slate-500">
          Pilih lokasi penyimpanan. Backup bisa dibuat kapan saja, termasuk saat ada pesanan
          tersimpan hari ini.
        </p>
        <button
          type="button"
          className={`mt-3 ${primaryButton}`}
          disabled={busy !== null}
          onClick={() => void makeBackup()}
        >
          {busy === "backup" ? "Menyimpan…" : "Buat backup…"}
        </button>
        {saved && (
          <p role="status" className="mt-3 rounded-md bg-teal-50 px-3 py-2 text-sm text-teal-800">
            Backup disimpan ke <span className="font-mono break-all">{saved.path}</span> (
            {formatBytes(saved.sizeBytes)}).
          </p>
        )}
      </section>

      <section className="mt-6 rounded-lg border border-slate-200 bg-white px-5 py-4">
        <h2 className="text-sm font-medium">Pulihkan dari backup</h2>
        <p className="mt-1 text-sm text-slate-500">
          Mengganti seluruh data dengan isi file backup. Isi backup ditampilkan dulu sebelum
          dipulihkan, dan data sekarang disalin otomatis ke folder backup sebelum diganti.
        </p>
        {!preview ? (
          <button
            type="button"
            className={`mt-3 ${secondaryButton}`}
            disabled={busy !== null}
            onClick={() => void chooseBackup()}
          >
            {busy === "stage" ? "Memeriksa file…" : "Pilih file backup…"}
          </button>
        ) : (
          <RestoreConfirm
            preview={preview}
            busy={busy}
            onConfirm={() => void confirmRestore()}
            onCancel={() => void cancel()}
          />
        )}
      </section>

      <section className="mt-6 overflow-hidden rounded-lg border border-slate-200 bg-white">
        <div className="border-b border-slate-200 px-5 py-3">
          <h2 className="text-sm font-medium">Backup otomatis & salinan pengaman</h2>
          <p className="mt-1 text-sm text-slate-500">
            Backup otomatis dibuat sekali sehari saat aplikasi dibuka; 7 terakhir disimpan. Folder:{" "}
            <span className="font-mono text-xs break-all">{overview?.backupDir ?? "…"}</span>
          </p>
        </div>
        {!overview ? (
          <p className="px-5 py-4 text-sm text-slate-500">Memuat…</p>
        ) : overview.files.length === 0 ? (
          <p className="px-5 py-4 text-sm text-slate-500">Belum ada file backup di folder ini.</p>
        ) : (
          <ul className="divide-y divide-slate-100 text-sm">
            {overview.files.map((f) => (
              <li key={f.fileName} className="flex justify-between gap-4 px-5 py-2">
                <span className="font-mono text-xs break-all">{f.fileName}</span>
                <span className="text-slate-500 tabular-nums">{formatBytes(f.sizeBytes)}</span>
              </li>
            ))}
          </ul>
        )}
      </section>
    </div>
  );
}

function RestoreConfirm({
  preview,
  busy,
  onConfirm,
  onCancel,
}: {
  preview: RestorePreview;
  busy: Busy;
  onConfirm: () => void;
  onCancel: () => void;
}) {
  const rows: [string, string][] = [
    ["File", preview.fileName],
    ["Material", String(preview.materials)],
    ["Pesanan", String(preview.orders)],
    ["Roll stok", String(preview.rolls)],
    ["Pesanan terakhir", preview.latestOrderAt ? formatDateTime(preview.latestOrderAt) : "—"],
    ["Versi skema backup", String(preview.schemaVersion)],
  ];
  return (
    <div className="mt-3 rounded-md border border-amber-300 bg-amber-50 px-4 py-3">
      <p className="text-sm font-medium text-amber-900">Backup valid. Isi backup:</p>
      <dl className="mt-2 grid grid-cols-[10rem_1fr] gap-x-4 gap-y-1 text-sm">
        {rows.map(([label, value]) => (
          <div key={label} className="contents">
            <dt className="text-slate-600">{label}</dt>
            <dd className="font-medium break-all tabular-nums">{value}</dd>
          </div>
        ))}
      </dl>
      <p className="mt-3 text-sm text-amber-900">
        Data sekarang ({preview.currentOrders} pesanan) akan diganti dengan isi backup ini.
        Salinannya disimpan dulu di folder backup. Aplikasi akan dibuka ulang.
      </p>
      <div className="mt-3 flex gap-2">
        <button
          type="button"
          className="rounded-md bg-red-700 px-4 py-2 text-sm font-medium text-white hover:bg-red-800 disabled:opacity-60"
          disabled={busy !== null}
          onClick={onConfirm}
        >
          {busy === "commit" ? "Memulihkan…" : `Pulihkan dari ${preview.fileName}`}
        </button>
        <button type="button" className={secondaryButton} disabled={busy !== null} onClick={onCancel}>
          Batal
        </button>
      </div>
    </div>
  );
}
