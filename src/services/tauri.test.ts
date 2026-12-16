import { describe, expect, it } from "vitest";
import { AppError, toAppError } from "./tauri";

describe("toAppError", () => {
  it("memakai code dan message dari error Rust", () => {
    const err = toAppError({ code: "DATABASE", message: "Kesalahan database: locked" });

    expect(err).toBeInstanceOf(AppError);
    expect(err.code).toBe("DATABASE");
    expect(err.message).toBe("Kesalahan database: locked");
  });

  it("membungkus error string dari Tauri sebagai UNKNOWN", () => {
    const err = toAppError("Command get_x not found");

    expect(err.code).toBe("UNKNOWN");
    expect(err.message).toBe("Command get_x not found");
  });

  it("membungkus Error JavaScript dan meneruskan AppError apa adanya", () => {
    expect(toAppError(new Error("IPC gagal")).message).toBe("IPC gagal");

    const original = new AppError("IO", "disk penuh");
    expect(toAppError(original)).toBe(original);
  });

  it("tidak menganggap objek dengan code bukan string sebagai error Rust", () => {
    const err = toAppError({ code: 500, message: "x" });

    expect(err.code).toBe("UNKNOWN");
  });
});
