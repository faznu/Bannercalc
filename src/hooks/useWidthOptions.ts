import { useCallback, useEffect, useState } from "react";
import { toAppError, type AppError } from "../services/tauri";
import { listWidthOptions } from "../services/widthOptions";
import type { WidthOption } from "../types/widthOption";

export function useWidthOptions(materialId: number) {
  const [widths, setWidths] = useState<WidthOption[]>();
  const [error, setError] = useState<AppError>();

  const reload = useCallback(async () => {
    try {
      setWidths(await listWidthOptions(materialId));
      setError(undefined);
    } catch (e) {
      setError(toAppError(e));
    }
  }, [materialId]);

  useEffect(() => {
    void reload();
  }, [reload]);

  return { widths, error, reload };
}
