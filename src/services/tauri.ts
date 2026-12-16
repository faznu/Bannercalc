import { invoke, type InvokeArgs } from "@tauri-apps/api/core";

/** Error dari backend Rust berbentuk `{ code, message }` (lihat src-tauri/src/error.rs). */
export class AppError extends Error {
  readonly code: string;

  constructor(code: string, message: string) {
    super(message);
    this.name = "AppError";
    this.code = code;
  }
}

export function toAppError(e: unknown): AppError {
  if (e instanceof AppError) return e;
  if (
    typeof e === "object" &&
    e !== null &&
    "code" in e &&
    "message" in e &&
    typeof e.code === "string" &&
    typeof e.message === "string"
  ) {
    return new AppError(e.code, e.message);
  }
  if (e instanceof Error) return new AppError("UNKNOWN", e.message);
  return new AppError("UNKNOWN", String(e));
}

/** Semua pemanggilan command Rust lewat sini agar kegagalan selalu berupa AppError. */
export async function call<T>(command: string, args?: InvokeArgs): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (e) {
    throw toAppError(e);
  }
}
