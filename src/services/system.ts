import type { SystemStatus } from "../types/system";
import { call } from "./tauri";

export const getSystemStatus = () => call<SystemStatus>("get_system_status");
