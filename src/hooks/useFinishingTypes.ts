import { useCallback, useEffect, useState } from "react";
import { listFinishingTypes } from "../services/finishingTypes";
import { toAppError, type AppError } from "../services/tauri";
import type { FinishingType } from "../types/finishing";

export function useFinishingTypes() {
  const [finishings, setFinishings] = useState<FinishingType[]>();
  const [error, setError] = useState<AppError>();

  const reload = useCallback(async () => {
    try {
      setFinishings(await listFinishingTypes());
      setError(undefined);
    } catch (e) {
      setError(toAppError(e));
    }
  }, []);

  useEffect(() => {
    void reload();
  }, [reload]);

  return { finishings, error, reload };
}
