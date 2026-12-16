import type { OrderDetail, OrderListQuery, OrderSummary, SaveOrderRequest } from "../types/order";
import { call } from "./tauri";

export const saveOrder = (request: SaveOrderRequest) =>
  call<OrderDetail>("save_order", { request });

export const listOrders = (query: OrderListQuery) => call<OrderSummary[]>("list_orders", { query });

export const getOrder = (id: number) => call<OrderDetail>("get_order", { id });

export const cancelOrder = (id: number) => call<OrderDetail>("cancel_order", { id });
