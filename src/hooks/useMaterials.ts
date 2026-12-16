import { useCallback, useEffect, useState } from "react";
import { listMaterials } from "../services/materials";
import { toAppError, type AppError } from "../services/tauri";
import type { Material } from "../types/material";

export function useMaterials() {
  const [materials, setMaterials] = useState<Material[]>();
  const [error, setError] = useState<AppError>();

  const reload = useCallback(async () => {
    try {
      setMaterials(await listMaterials());
      setError(undefined);
    } catch (e) {
      setError(toAppError(e));
    }
  }, []);

  useEffect(() => {
    void reload();
  }, [reload]);

  return { materials, error, reload };
}
