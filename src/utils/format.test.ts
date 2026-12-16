import { describe, expect, it } from "vitest";
import { formatBytes, formatDecimalId, formatMeters, formatRupiah } from "./format";

describe("format angka Indonesia", () => {
  it("memformat Rupiah dengan titik ribuan dan koma desimal", () => {
    expect(formatRupiah("48000")).toBe("Rp48.000");
    expect(formatRupiah("288000")).toBe("Rp288.000");
    expect(formatRupiah("1250000")).toBe("Rp1.250.000");
    expect(formatRupiah("17500.5")).toBe("Rp17.500,5");
    expect(formatRupiah("0")).toBe("Rp0");
    expect(formatRupiah("-10000")).toBe("-Rp10.000");
  });

  it("menjaga presisi nilai yang tidak muat di float", () => {
    expect(formatDecimalId("12345678901234567890.12345", true)).toBe(
      "12.345.678.901.234.567.890,12345",
    );
  });

  it("memformat meter dengan koma desimal tanpa pemisah ribuan", () => {
    expect(formatMeters("3.2")).toBe("3,2");
    expect(formatMeters("1")).toBe("1");
    expect(formatMeters("1000")).toBe("1000");
  });
});

describe("formatBytes", () => {
  it("memilih satuan yang sesuai", () => {
    expect(formatBytes(950)).toBe("950 B");
    expect(formatBytes(12345)).toBe("12,1 KB");
    expect(formatBytes(2_500_000)).toBe("2,4 MB");
  });
});
