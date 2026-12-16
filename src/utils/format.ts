// Format tampilan angka desimal kanonik dari Rust ("48000", "3.2") ke gaya Indonesia.
// Tidak memakai Number/float agar nilai uang tidak pernah kehilangan presisi.

export function formatDecimalId(value: string, groupThousands: boolean): string {
  const negative = value.startsWith("-");
  const [int, frac] = (negative ? value.slice(1) : value).split(".");
  const grouped = groupThousands ? int.replace(/\B(?=(\d{3})+(?!\d))/g, ".") : int;
  return `${negative ? "-" : ""}${grouped}${frac ? `,${frac}` : ""}`;
}

/** "48000" → "Rp48.000", "17500.5" → "Rp17.500,5" */
export function formatRupiah(value: string): string {
  const n = formatDecimalId(value, true);
  return n.startsWith("-") ? `-Rp${n.slice(1)}` : `Rp${n}`;
}

/** Timestamp UTC dari database → tanggal & jam lokal komputer, misalnya "16 Des 2026, 14.20". */
export function formatDateTime(isoUtc: string): string {
  return new Intl.DateTimeFormat("id-ID", { dateStyle: "medium", timeStyle: "short" }).format(
    new Date(isoUtc),
  );
}

/**
 * "3.2" → "3,2". Tanpa pemisah ribuan: "1000" tetap "1000", karena input panjang
 * membaca titik sebagai desimal ("1.000" = 1 m).
 */
export function formatMeters(value: string): string {
  return formatDecimalId(value, false);
}

/** Ukuran file untuk tampilan: 950 → "950 B", 12345 → "12,1 KB", 2500000 → "2,4 MB". */
export function formatBytes(bytes: number): string {
  const fmt = (n: number) => new Intl.NumberFormat("id-ID", { maximumFractionDigits: 1 }).format(n);
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${fmt(bytes / 1024)} KB`;
  return `${fmt(bytes / (1024 * 1024))} MB`;
}
