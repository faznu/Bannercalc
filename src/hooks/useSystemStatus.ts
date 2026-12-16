import { useEffect, useState } from "react";
import { getSystemStatus } from "../services/system";
import { toAppError, type AppError } from "../services/tauri";
import type { SystemStatus } from "../types/system";

export function useSystemStatus() {
  const [status, setStatus] = useState<SystemStatus>();
  const [error, setError] = useState<AppError>();

  useEffect(() => {
    // StrictMode menjalankan effect dua kali saat dev; abaikan hasil dari effect yang sudah dibatalkan.
    let active = true;
    getSystemStatus()
      .then((result) => {
        if (active) setStatus(result);
      })
      .catch((e: unknown) => {
        if (active) setError(toAppError(e));
      });
    return () => {
      active = false;
    };
  }, []);

  return { status, error };
}
