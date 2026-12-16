import { useSystemStatus } from "../hooks/useSystemStatus";
import type { SystemStatus } from "../types/system";

export function DashboardPage() {
  const { status, error } = useSystemStatus();

  return (
    <div className="mx-auto max-w-3xl px-8 py-8">
      <h1 className="text-xl font-semibold tracking-tight">Dashboard</h1>
      <p className="mt-1 text-sm text-slate-500">Status aplikasi dan database lokal.</p>

      <section
        aria-labelledby="system-status-title"
        className="mt-6 rounded-lg border border-slate-200 bg-white"
      >
        <h2
          id="system-status-title"
          className="border-b border-slate-200 px-5 py-3 text-sm font-medium"
        >
          Status Sistem
        </h2>
        {error ? (
          <div role="alert" className="px-5 py-4 text-sm text-red-700">
            <p className="font-medium">Status sistem tidak dapat dimuat.</p>
            <p className="mt-1 font-mono text-xs break-all">
              [{error.code}] {error.message}
            </p>
          </div>
        ) : status ? (
          <StatusList status={status} />
        ) : (
          <p className="px-5 py-4 text-sm text-slate-500">Memuat status…</p>
        )}
      </section>
    </div>
  );
}

function StatusList({ status }: { status: SystemStatus }) {
  const db = status.database;
  const rows: [label: string, value: string][] = [
    ["Versi aplikasi", status.appVersion],
    ["Versi SQLite", db.sqliteVersion],
    ["Versi skema database", String(db.schemaVersion)],
    ["Mode jurnal", db.journalMode.toUpperCase()],
    ["Foreign key", db.foreignKeys ? "Aktif" : "Nonaktif"],
    ["Lokasi database", db.path],
  ];

  return (
    <dl className="divide-y divide-slate-100">
      {rows.map(([label, value]) => (
        <div key={label} className="grid grid-cols-[12rem_1fr] gap-4 px-5 py-3 text-sm">
          <dt className="text-slate-500">{label}</dt>
          <dd className="font-medium break-all tabular-nums">{value}</dd>
        </div>
      ))}
    </dl>
  );
}
