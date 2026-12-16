import { useState, type ReactNode } from "react";
import { useProfitReport } from "../hooks/useProfitReport";
import { exportProfitReport } from "../services/reports";
import { toAppError, type AppError } from "../services/tauri";
import { FINISHING_UNIT_LABELS } from "../types/finishing";
import type { ExportFormat, ProfitReport, ReportQuery } from "../types/report";
import { formatDecimalId, formatMeters, formatRupiah } from "../utils/format";
import { formatIsoDate, PERIOD_PRESETS, presetRange, type PeriodPreset } from "../utils/period";

const dateInputClass =
  "mt-1 rounded-md border border-slate-300 px-3 py-2 text-sm tabular-nums focus:border-teal-700 focus:ring-1 focus:ring-teal-700 focus:outline-none";

type ExportState =
  | { kind: "idle" }
  | { kind: "busy"; format: ExportFormat }
  | { kind: "saved"; path: string }
  | { kind: "error"; error: AppError };

export function ReportsPage() {
  const [period, setPeriod] = useState<ReportQuery>(() => presetRange("thisMonth"));
  const [preset, setPreset] = useState<PeriodPreset | null>("thisMonth");
  const { report, error } = useProfitReport(period);
  const [exportState, setExportState] = useState<ExportState>({ kind: "idle" });

  const choosePreset = (p: PeriodPreset) => {
    setPreset(p);
    setPeriod(presetRange(p));
    setExportState({ kind: "idle" });
  };
  const setDate = (key: keyof ReportQuery, value: string) => {
    setPreset(null);
    setPeriod((prev) => ({ ...prev, [key]: value }));
    setExportState({ kind: "idle" });
  };

  const runExport = async (format: ExportFormat) => {
    setExportState({ kind: "busy", format });
    try {
      const path = await exportProfitReport(period, format);
      setExportState(path ? { kind: "saved", path } : { kind: "idle" });
    } catch (e) {
      setExportState({ kind: "error", error: toAppError(e) });
    }
  };

  const busy = exportState.kind === "busy";
  const canExport = !!report && !error && !busy;

  return (
    <div className="mx-auto max-w-6xl px-8 py-8">
      <h1 className="text-xl font-semibold tracking-tight">Laporan Keuntungan</h1>
      <p className="mt-1 text-sm text-slate-500">
        Dihitung dari snapshot harga dan modal saat pesanan disimpan. Pesanan dibatalkan tidak
        dihitung. Tanggal mengikuti WIB.
      </p>

      <section
        aria-label="Periode laporan"
        className="mt-6 flex flex-wrap items-end gap-4 rounded-lg border border-slate-200 bg-white px-5 py-4"
      >
        <div>
          <span className="text-sm font-medium">Periode</span>
          <div role="group" aria-label="Pilihan periode" className="mt-1 flex rounded-md border border-slate-300">
            {PERIOD_PRESETS.map((p, i) => (
              <button
                key={p.id}
                type="button"
                aria-pressed={preset === p.id}
                onClick={() => choosePreset(p.id)}
                className={`px-3 py-2 text-sm focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-teal-700 ${
                  i > 0 ? "border-l border-slate-300" : ""
                } ${preset === p.id ? "bg-teal-700 font-medium text-white" : "hover:bg-slate-50"}`}
              >
                {p.label}
              </button>
            ))}
          </div>
        </div>
        <label className="text-sm font-medium">
          Dari tanggal
          <input
            type="date"
            className={`block ${dateInputClass}`}
            value={period.from}
            onChange={(e) => setDate("from", e.target.value)}
          />
        </label>
        <label className="text-sm font-medium">
          Sampai tanggal
          <input
            type="date"
            className={`block ${dateInputClass}`}
            value={period.to}
            onChange={(e) => setDate("to", e.target.value)}
          />
        </label>
        <div className="ml-auto flex gap-2">
          <button
            type="button"
            disabled={!canExport}
            onClick={() => void runExport("xlsx")}
            className="rounded-md border border-slate-300 bg-white px-4 py-2 text-sm font-medium hover:bg-slate-50 disabled:opacity-60"
          >
            {exportState.kind === "busy" && exportState.format === "xlsx" ? "Menyimpan…" : "Export Excel"}
          </button>
          <button
            type="button"
            disabled={!canExport}
            onClick={() => void runExport("pdf")}
            className="rounded-md bg-teal-700 px-4 py-2 text-sm font-medium text-white hover:bg-teal-800 disabled:opacity-60"
          >
            {exportState.kind === "busy" && exportState.format === "pdf" ? "Menyimpan…" : "Export PDF"}
          </button>
        </div>
      </section>

      {exportState.kind === "saved" && (
        <p role="status" className="mt-4 rounded-md bg-teal-50 px-4 py-3 text-sm text-teal-800">
          Laporan disimpan ke <span className="font-mono break-all">{exportState.path}</span>
        </p>
      )}
      {exportState.kind === "error" && (
        <p role="alert" className="mt-4 rounded-md bg-red-50 px-4 py-3 text-sm text-red-700">
          Export gagal: {exportState.error.message}
        </p>
      )}
      {error && (
        <p role="alert" className="mt-4 rounded-md bg-red-50 px-4 py-3 text-sm text-red-700">
          {error.message}
        </p>
      )}

      {!report && !error && <p className="mt-6 text-sm text-slate-500">Memuat laporan…</p>}
      {report && !error && <ReportView report={report} />}
    </div>
  );
}

function ReportView({ report }: { report: ProfitReport }) {
  const s = report.summary;
  const profitNegative = s.profit.startsWith("-");
  return (
    <>
      <p className="mt-6 text-sm text-slate-500">
        {formatIsoDate(report.from)} s/d {formatIsoDate(report.to)} · {s.savedOrders} pesanan
        tersimpan
        {s.cancelledOrders > 0 && `, ${s.cancelledOrders} dibatalkan (tidak dihitung)`}
      </p>
      <dl className="mt-3 grid grid-cols-2 gap-4 lg:grid-cols-4">
        <Stat label="Penjualan" value={formatRupiah(s.revenue)}>
          Bahan {formatRupiah(s.materialRevenue)} · Finishing {formatRupiah(s.finishingRevenue)}
        </Stat>
        <Stat label="Modal" value={formatRupiah(s.cost)} />
        <Stat
          label="Keuntungan"
          value={formatRupiah(s.profit)}
          valueClass={profitNegative ? "text-red-700" : "text-teal-800"}
        />
        <Stat
          label="Margin"
          value={s.marginPercent === null ? "–" : `${formatDecimalId(s.marginPercent, false)}%`}
        >
          {s.marginPercent === null && "Belum ada penjualan"}
        </Stat>
        <Stat
          label="Pembelian roll di periode ini"
          value={formatRupiah(report.inventory.purchaseTotal)}
        >
          {report.inventory.rollsPurchased} roll
        </Stat>
        <Stat label="Nilai stok saat ini" value={formatRupiah(report.inventory.currentStockValue)}>
          Per {report.generatedAt} WIB
        </Stat>
      </dl>

      <Section title="Per hari" empty={report.byDay.length === 0}>
        <Table headers={["Tanggal", "Pesanan", "Penjualan", "Modal", "Keuntungan"]} numericFrom={1}>
          {report.byDay.map((d) => (
            <tr key={d.date}>
              <Td>{formatIsoDate(d.date)}</Td>
              <Td num>{d.orders}</Td>
              <MoneyCells revenue={d.revenue} cost={d.cost} profit={d.profit} />
            </tr>
          ))}
        </Table>
      </Section>

      <Section title="Per bahan" empty={report.byMaterial.length === 0}>
        <Table
          headers={["Bahan", "Lebar", "Item", "Panjang", "Penjualan", "Modal", "Keuntungan"]}
          numericFrom={1}
        >
          {report.byMaterial.map((m) => (
            <tr key={`${m.materialName}|${m.widthM}`}>
              <Td>{m.materialName}</Td>
              <Td num>{formatMeters(m.widthM)} m</Td>
              <Td num>{m.items}</Td>
              <Td num>{formatMeters(m.lengthM)} m</Td>
              <MoneyCells revenue={m.revenue} cost={m.cost} profit={m.profit} />
            </tr>
          ))}
        </Table>
      </Section>

      <Section title="Per finishing" empty={report.byFinishing.length === 0}>
        <Table headers={["Finishing", "Jumlah", "Penjualan", "Modal", "Keuntungan"]} numericFrom={1}>
          {report.byFinishing.map((f) => (
            <tr key={`${f.finishingName}|${f.unit}`}>
              <Td>{f.finishingName}</Td>
              <Td num>
                {formatDecimalId(f.quantity, true)} {FINISHING_UNIT_LABELS[f.unit].suffix}
              </Td>
              <MoneyCells revenue={f.revenue} cost={f.cost} profit={f.profit} />
            </tr>
          ))}
        </Table>
      </Section>

      <Section title={`Pesanan (${report.orders.length})`} empty={report.orders.length === 0}>
        <Table
          headers={["No. pesanan", "Waktu (WIB)", "Pelanggan", "Penjualan", "Modal", "Keuntungan"]}
          numericFrom={3}
        >
          {report.orders.map((o) => (
            <tr key={o.orderNumber}>
              <Td mono>{o.orderNumber}</Td>
              <Td>{o.createdAtWib}</Td>
              <Td>{o.customerName || <span className="text-slate-400">—</span>}</Td>
              <MoneyCells revenue={o.revenue} cost={o.cost} profit={o.profit} />
            </tr>
          ))}
        </Table>
      </Section>
    </>
  );
}

function Stat({
  label,
  value,
  valueClass = "",
  children,
}: {
  label: string;
  value: string;
  valueClass?: string;
  children?: ReactNode;
}) {
  return (
    <div className="rounded-lg border border-slate-200 bg-white px-5 py-4">
      <dt className="text-sm text-slate-500">{label}</dt>
      <dd className={`mt-1 text-xl font-semibold tabular-nums ${valueClass}`}>{value}</dd>
      {children && <dd className="mt-1 text-xs text-slate-500 tabular-nums">{children}</dd>}
    </div>
  );
}

function Section({ title, empty, children }: { title: string; empty: boolean; children: ReactNode }) {
  return (
    <section className="mt-6 overflow-hidden rounded-lg border border-slate-200 bg-white">
      <h2 className="border-b border-slate-200 px-5 py-3 text-sm font-medium">{title}</h2>
      {empty ? (
        <p className="px-5 py-4 text-sm text-slate-500">Tidak ada data di periode ini.</p>
      ) : (
        children
      )}
    </section>
  );
}

function Table({
  headers,
  numericFrom,
  children,
}: {
  headers: string[];
  numericFrom: number;
  children: ReactNode;
}) {
  return (
    <table className="w-full text-left text-sm">
      <thead className="bg-slate-50 text-slate-500">
        <tr>
          {headers.map((h, i) => (
            <th
              key={h}
              scope="col"
              className={`px-5 py-2 font-medium ${i >= numericFrom ? "text-right" : ""}`}
            >
              {h}
            </th>
          ))}
        </tr>
      </thead>
      <tbody className="divide-y divide-slate-100">{children}</tbody>
    </table>
  );
}

function Td({ num, mono, children }: { num?: boolean; mono?: boolean; children: ReactNode }) {
  return (
    <td
      className={`px-5 py-2 ${num ? "text-right tabular-nums" : ""} ${mono ? "font-mono text-xs" : ""}`}
    >
      {children}
    </td>
  );
}

function MoneyCells({ revenue, cost, profit }: { revenue: string; cost: string; profit: string }) {
  return (
    <>
      <Td num>{formatRupiah(revenue)}</Td>
      <Td num>{formatRupiah(cost)}</Td>
      <Td num>
        <span className={profit.startsWith("-") ? "text-red-700" : ""}>{formatRupiah(profit)}</span>
      </Td>
    </>
  );
}
