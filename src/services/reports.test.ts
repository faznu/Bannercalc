import { beforeEach, describe, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import { exportProfitReport, profitReport } from "./reports";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn() }));

describe("services/reports", () => {
  beforeEach(() => {
    vi.mocked(invoke).mockReset();
    vi.mocked(invoke).mockResolvedValue(null);
  });

  it("memanggil command Rust dengan nama dan argumen yang sesuai signature Rust", async () => {
    const query = { from: "2026-12-01", to: "2026-12-16" };

    await profitReport(query);
    await exportProfitReport(query, "xlsx");
    await exportProfitReport(query, "pdf");

    expect(vi.mocked(invoke).mock.calls).toEqual([
      ["profit_report", { query }],
      ["export_profit_report", { query, format: "xlsx" }],
      ["export_profit_report", { query, format: "pdf" }],
    ]);
  });
});
