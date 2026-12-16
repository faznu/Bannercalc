import { useCallback, useEffect, useState } from "react";
import { listOrders } from "../services/orders";
import { toAppError, type AppError } from "../services/tauri";
import type { OrderListQuery, OrderSummary } from "../types/order";

/** Daftar pesanan; pencarian dijalankan 250 ms setelah operator berhenti mengetik. */
export function useOrders(query: OrderListQuery) {
  const [orders, setOrders] = useState<OrderSummary[]>();
  const [error, setError] = useState<AppError>();
  const { search, status } = query;

  const reload = useCallback(async () => {
    try {
      setOrders(await listOrders({ search, status }));
      setError(undefined);
    } catch (e) {
      setError(toAppError(e));
    }
  }, [search, status]);

  useEffect(() => {
    const timer = setTimeout(() => void reload(), 250);
    return () => clearTimeout(timer);
  }, [reload]);

  return { orders, error, reload };
}
