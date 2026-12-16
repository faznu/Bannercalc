import { useEffect, useState } from "react";
import { profitReport } from "../services/reports";
import { toAppError, type AppError } from "../services/tauri";
import type { ProfitReport, ReportQuery } from "../types/report";

/** Laporan keuntungan untuk periode; hasil permintaan lama diabaikan bila periode sudah berganti. */
export function useProfitReport({ from, to }: ReportQuery) {
  const [report, setReport] = useState<ProfitReport>();
  const [error, setError] = useState<AppError>();

  useEffect(() => {
    let stale = false;
    profitReport({ from, to }).then(
      (r) => {
        if (stale) return;
        setReport(r);
        setError(undefined);
      },
      (e) => {
        if (stale) return;
        setReport(undefined);
        setError(toAppError(e));
      },
    );
    return () => {
      stale = true;
    };
  }, [from, to]);

  return { report, error };
}
