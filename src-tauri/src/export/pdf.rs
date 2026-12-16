//! Penulis PDF minimal (PDF 1.4, A4) tanpa dependency: hanya font standar PDF
//! (Helvetica untuk judul, Courier untuk tabel agar angka rata kanan tanpa tabel lebar huruf).
//! Teks dikodekan WinAnsi; karakter di luar Latin-1 menjadi "?".

use super::{Cell, Table, id_date, id_number, rupiah, tables};
use crate::error::AppError;
use crate::models::report::ProfitReport;

const PAGE_W: f32 = 595.0;
const PAGE_H: f32 = 842.0;
const LEFT: f32 = 40.0;
const TOP: f32 = 800.0;
const BOTTOM: f32 = 56.0;
const TABLE_PT: f32 = 9.0;
const ROW_H: f32 = 12.0;
/// Lebar baris tabel dalam karakter Courier 9 pt (0,6 × 9 = 5,4 pt per karakter).
const MAX_CHARS: usize = ((PAGE_W - 2.0 * LEFT) / (0.6 * TABLE_PT)) as usize;
const GAP: usize = 2;
const MIN_TEXT_COL: usize = 8;

/// Nama resource font di setiap halaman.
const HELV: &str = "F1";
const HELV_BOLD: &str = "F2";
const COURIER: &str = "F3";
const COURIER_BOLD: &str = "F4";
const FONTS: [(&str, &str); 4] = [
    (HELV, "Helvetica"),
    (HELV_BOLD, "Helvetica-Bold"),
    (COURIER, "Courier"),
    (COURIER_BOLD, "Courier-Bold"),
];

/// Karakter → byte WinAnsi. Latin-1 (0xA0–0xFF) sama dengan WinAnsi.
fn win_ansi(c: char) -> u8 {
    match c {
        ' '..='~' => c as u8,
        '\u{A0}'..='\u{FF}' => c as u32 as u8,
        '–' => 0x96,
        '—' => 0x97,
        '…' => 0x85,
        '‘' | '’' => b'\'',
        '“' | '”' => b'"',
        _ => b'?',
    }
}

fn pdf_string(s: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len() + 2);
    out.push(b'(');
    for c in s.chars() {
        let b = win_ansi(c);
        if matches!(b, b'(' | b')' | b'\\') {
            out.push(b'\\');
        }
        out.push(b);
    }
    out.push(b')');
    out
}

struct Doc {
    pages: Vec<Vec<u8>>,
    y: f32,
}

impl Doc {
    fn new() -> Self {
        Doc {
            pages: vec![Vec::new()],
            y: TOP,
        }
    }

    fn page(&mut self) -> &mut Vec<u8> {
        self.pages.last_mut().expect("selalu ada halaman")
    }

    fn new_page(&mut self) {
        self.pages.push(Vec::new());
        self.y = TOP;
    }

    /// Pindah halaman bila sisa ruang kurang dari `needed`. `true` bila pindah.
    fn ensure(&mut self, needed: f32) -> bool {
        if self.y - needed < BOTTOM {
            self.new_page();
            return true;
        }
        false
    }

    fn text_at(&mut self, font: &str, size: f32, x: f32, y: f32, s: &str) {
        let mut op = format!("BT /{font} {size} Tf {x:.2} {y:.2} Td ").into_bytes();
        op.extend(pdf_string(s));
        op.extend(b" Tj ET\n");
        self.page().extend(op);
    }

    /// Tulis satu baris lalu turunkan kursor sebesar `advance`.
    fn line(&mut self, font: &str, size: f32, advance: f32, s: &str) {
        self.y -= advance;
        let y = self.y;
        self.text_at(font, size, LEFT, y, s);
    }

    fn rule(&mut self, y: f32) {
        let op = format!("0.5 w {LEFT:.2} {y:.2} m {:.2} {y:.2} l S\n", PAGE_W - LEFT);
        self.page().extend(op.into_bytes());
    }
}

fn cell_text(c: &Cell) -> String {
    match c {
        Cell::Text(s) => s.clone(),
        Cell::Money(d) => rupiah(*d),
        Cell::Number(d) => id_number(*d, true),
    }
}

fn fit(s: &str, width: usize, right: bool) -> String {
    let n = s.chars().count();
    if n > width {
        let mut t: String = s.chars().take(width.saturating_sub(1)).collect();
        t.push('…');
        return t;
    }
    let pad = " ".repeat(width - n);
    if right {
        format!("{pad}{s}")
    } else {
        format!("{s}{pad}")
    }
}

/// Lebar kolom (karakter): selebar isi terpanjang, kolom teks dipersempit bila baris terlalu lebar.
fn column_widths(t: &Table, texts: &[Vec<String>]) -> Vec<usize> {
    let mut w: Vec<usize> = t.headers.iter().map(|h| h.chars().count()).collect();
    for row in texts {
        for (c, s) in row.iter().enumerate() {
            w[c] = w[c].max(s.chars().count());
        }
    }
    let is_text = |c: usize| t.rows.iter().all(|r| matches!(r[c], Cell::Text(_)));
    loop {
        let total: usize = w.iter().sum::<usize>() + GAP * (w.len().saturating_sub(1));
        if total <= MAX_CHARS {
            break;
        }
        let widest = (0..w.len())
            .filter(|&c| is_text(c) && w[c] > MIN_TEXT_COL)
            .max_by_key(|&c| w[c]);
        let Some(c) = widest else { break };
        w[c] -= (total - MAX_CHARS).min(w[c] - MIN_TEXT_COL);
    }
    w
}

fn draw_table(doc: &mut Doc, t: &Table) {
    doc.ensure(18.0 + 3.0 * ROW_H);
    doc.line(HELV_BOLD, 11.0, 24.0, t.title);
    doc.y -= 2.0;
    if t.rows.is_empty() {
        doc.line(HELV, 9.0, ROW_H, "Tidak ada data di periode ini.");
        return;
    }
    let texts: Vec<Vec<String>> = t
        .rows
        .iter()
        .map(|r| r.iter().map(cell_text).collect())
        .collect();
    let widths = column_widths(t, &texts);
    let right: Vec<bool> = (0..widths.len())
        .map(|c| t.rows.iter().any(|r| !matches!(r[c], Cell::Text(_))))
        .collect();
    let join = |cells: &mut dyn Iterator<Item = (usize, &str)>| -> String {
        cells
            .map(|(c, s)| fit(s, widths[c], right[c]))
            .collect::<Vec<_>>()
            .join(&" ".repeat(GAP))
    };
    let header = join(&mut t.headers.iter().enumerate().map(|(c, h)| (c, *h)));
    let draw_header = |doc: &mut Doc| {
        doc.line(COURIER_BOLD, TABLE_PT, ROW_H, &header);
        let y = doc.y - 3.0;
        doc.rule(y);
        doc.y -= 2.0;
    };
    draw_header(doc);
    for row in &texts {
        if doc.ensure(ROW_H) {
            draw_header(doc);
        }
        let s = join(&mut row.iter().enumerate().map(|(c, s)| (c, s.as_str())));
        doc.line(COURIER, TABLE_PT, ROW_H, &s);
    }
}

pub fn render(report: &ProfitReport) -> Result<Vec<u8>, AppError> {
    let tables = tables(report)?;
    let period = format!("{} s/d {}", id_date(&report.from), id_date(&report.to));
    let mut doc = Doc::new();
    doc.line(HELV_BOLD, 16.0, 0.0, "Laporan Keuntungan BannerCalc");
    doc.line(
        HELV,
        10.0,
        18.0,
        &format!("Periode {period} (WIB) · dibuat {}", report.generated_at),
    );
    doc.line(
        HELV,
        8.5,
        13.0,
        "Angka dari snapshot pesanan tersimpan; pesanan dibatalkan tidak dihitung. Modal = harga modal saat pesanan disimpan.",
    );
    doc.y -= 4.0;
    for t in &tables {
        draw_table(&mut doc, t);
    }

    let total = doc.pages.len();
    for i in 0..total {
        let footer = format!(
            "BannerCalc · Laporan {period} · Halaman {} dari {total}",
            i + 1
        );
        let x = PAGE_W - LEFT - footer.chars().count() as f32 * 0.6 * 8.0;
        let mut op = format!("BT /{COURIER} 8 Tf {x:.2} 30 Td ").into_bytes();
        op.extend(pdf_string(&footer));
        op.extend(b" Tj ET\n");
        doc.pages[i].extend(op);
    }
    Ok(assemble(
        &doc.pages,
        &format!("Laporan Keuntungan {period}"),
    ))
}

/// Susun objek PDF: 1 katalog, 2 pohon halaman, 3–6 font, 7 info, lalu (halaman, isi) per halaman.
fn assemble(pages: &[Vec<u8>], title: &str) -> Vec<u8> {
    let first_page = 8;
    let mut objects: Vec<Vec<u8>> = Vec::new();
    objects.push(b"<< /Type /Catalog /Pages 2 0 R >>".to_vec());
    let kids: Vec<String> = (0..pages.len())
        .map(|i| format!("{} 0 R", first_page + 2 * i))
        .collect();
    let fonts: Vec<String> = FONTS
        .iter()
        .enumerate()
        .map(|(i, (name, _))| format!("/{name} {} 0 R", 3 + i))
        .collect();
    objects.push(
        format!(
            "<< /Type /Pages /Kids [{}] /Count {} /MediaBox [0 0 {PAGE_W} {PAGE_H}] /Resources << /Font << {} >> >> >>",
            kids.join(" "),
            pages.len(),
            fonts.join(" ")
        )
        .into_bytes(),
    );
    for (_, base) in FONTS {
        objects.push(
            format!(
                "<< /Type /Font /Subtype /Type1 /BaseFont /{base} /Encoding /WinAnsiEncoding >>"
            )
            .into_bytes(),
        );
    }
    let mut info = b"<< /Title ".to_vec();
    info.extend(pdf_string(title));
    info.extend(b" /Producer (BannerCalc) >>");
    objects.push(info);
    for (i, content) in pages.iter().enumerate() {
        objects.push(
            format!(
                "<< /Type /Page /Parent 2 0 R /Contents {} 0 R >>",
                first_page + 2 * i + 1
            )
            .into_bytes(),
        );
        let mut stream = format!("<< /Length {} >>\nstream\n", content.len()).into_bytes();
        stream.extend(content);
        stream.extend(b"\nendstream");
        objects.push(stream);
    }

    let mut out = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut offsets = Vec::with_capacity(objects.len());
    for (i, obj) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.extend(format!("{} 0 obj\n", i + 1).into_bytes());
        out.extend(obj);
        out.extend(b"\nendobj\n");
    }
    let xref = out.len();
    out.extend(format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).into_bytes());
    for off in offsets {
        out.extend(format!("{off:010} 00000 n \n").into_bytes());
    }
    out.extend(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R /Info 7 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            objects.len() + 1
        )
        .into_bytes(),
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::export::tests::sample_report;

    #[test]
    fn encodes_and_escapes_pdf_strings() {
        assert_eq!(pdf_string("a(b)\\"), b"(a\\(b\\)\\\\)".to_vec());
        assert_eq!(pdf_string("Ö·€✓"), vec![b'(', 0xD6, 0xB7, b'?', b'?', b')']);
    }

    #[test]
    fn long_rows_shrink_text_columns_to_fit_the_page() {
        let t = &tables(&sample_report()).unwrap()[4];
        let texts: Vec<Vec<String>> = t
            .rows
            .iter()
            .map(|r| r.iter().map(cell_text).collect())
            .collect();
        let w = column_widths(t, &texts);
        assert!(w.iter().sum::<usize>() + GAP * (w.len() - 1) <= MAX_CHARS);
        assert_eq!(fit("Pelanggan panjang", 8, false), "Pelangg…");
        assert_eq!(fit("Rp12", 6, true), "  Rp12");
    }

    #[test]
    fn renders_a_multi_page_pdf_with_valid_xref() {
        let bytes = render(&sample_report()).unwrap();
        assert!(bytes.starts_with(b"%PDF-1.4"));
        assert!(bytes.ends_with(b"%%EOF\n"));
        let text = String::from_utf8_lossy(&bytes);
        let pages = text.matches("/Type /Page ").count();
        assert!(
            pages >= 2,
            "70 pesanan harus lebih dari satu halaman, dapat {pages}"
        );
        assert!(text.contains(&format!("/Count {pages}")));
        // startxref menunjuk tepat ke tabel xref
        let start: usize = text
            .rsplit("startxref\n")
            .next()
            .and_then(|s| s.lines().next())
            .and_then(|s| s.parse().ok())
            .unwrap();
        assert!(bytes[start..].starts_with(b"xref\n"));
        if let Ok(dir) = std::env::var("BANNERCALC_EXPORT_SAMPLE_DIR") {
            std::fs::write(format!("{dir}/sample.pdf"), &bytes).unwrap();
        }
    }
}
