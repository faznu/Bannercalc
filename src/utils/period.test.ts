import { describe, expect, it } from "vitest";
import { formatIsoDate, presetRange } from "./period";

describe("presetRange", () => {
  // 16 Des 2026 14:20 WIB
  const now = new Date("2026-12-16T07:20:00Z");

  it("menghitung preset dalam WIB", () => {
    expect(presetRange("today", now)).toEqual({ from: "2026-12-16", to: "2026-12-16" });
    expect(presetRange("last7", now)).toEqual({ from: "2026-12-10", to: "2026-12-16" });
    expect(presetRange("thisMonth", now)).toEqual({ from: "2026-12-01", to: "2026-12-16" });
    expect(presetRange("lastMonth", now)).toEqual({ from: "2026-11-01", to: "2026-11-30" });
  });

  it("memakai tanggal WIB, bukan UTC, di sekitar tengah malam", () => {
    // 1 Jan 2027 00:30 WIB = 31 Des 2026 17:30 UTC
    const newYear = new Date("2026-12-31T17:30:00Z");
    expect(presetRange("today", newYear)).toEqual({ from: "2027-01-01", to: "2027-01-01" });
    expect(presetRange("lastMonth", newYear)).toEqual({ from: "2026-12-01", to: "2026-12-31" });
    expect(presetRange("last7", newYear)).toEqual({ from: "2026-12-26", to: "2027-01-01" });
  });

  it("menangani Februari kabisat", () => {
    expect(presetRange("lastMonth", new Date("2028-03-05T00:00:00Z"))).toEqual({
      from: "2028-02-01",
      to: "2028-02-29",
    });
  });
});

describe("formatIsoDate", () => {
  it("membalik urutan tanggal", () => {
    expect(formatIsoDate("2026-12-02")).toBe("02-12-2026");
  });
});
