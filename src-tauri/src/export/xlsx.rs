//! Excel: satu sheet per tabel. Uang & angka ditulis sebagai angka (bisa dijumlah di Excel).

use rust_xlsxwriter::{Format, Workbook, XlsxError};

use super::{Cell, Table, id_date, tables};
use crate::error::AppError;
use crate::models::report::ProfitReport;

impl From<XlsxError> for AppError {
    fn from(e: XlsxError) -> Self {
        AppError::Export(format!("Gagal membuat file Excel: {e}"))
    }
}

pub fn render(report: &ProfitReport) -> Result<Vec<u8>, AppError> {
    let tables = tables(report)?;
    let mut wb = Workbook::new();
    let title = Format::new().set_bold().set_font_size(14);
    let bold = Format::new().set_bold();
    let header = Format::new().set_bold().set_background_color("#E7E5E4");
    // shortcut: Decimal → f64 di sel Excel; aman untuk Rupiah 2 desimal hingga ±10^13.
    let money = Format::new().set_num_format("#,##0.00");
    let number = Format::new().set_num_format("General");

    for (i, t) in tables.iter().enumerate() {
        let ws = wb.add_worksheet();
        ws.set_name(t.title)?;
        let mut row = 0u32;
        if i == 0 {
            ws.write_string_with_format(0, 0, "Laporan Keuntungan BannerCalc", &title)?;
            ws.write_string(
                1,
                0,
                format!(
                    "Periode {} s/d {} (WIB) · dibuat {}",
                    id_date(&report.from),
                    id_date(&report.to),
                    report.generated_at
                ),
            )?;
            ws.write_string(
                2,
                0,
                "Angka dari snapshot pesanan tersimpan; pesanan dibatalkan tidak dihitung.",
            )?;
            row = 4;
        }
        write_table(ws, row, t, &header, &bold, &money, &number)?;
        for (c, h) in t.headers.iter().enumerate() {
            let widest = t
                .rows
                .iter()
                .map(|r| match &r[c] {
                    Cell::Text(s) => s.chars().count(),
                    Cell::Money(_) | Cell::Number(_) => 14,
                })
                .max()
                .unwrap_or(0)
                .max(h.chars().count());
            ws.set_column_width(c as u16, (widest.min(50) + 2) as f64)?;
        }
        ws.set_freeze_panes(row + 1, 0)?;
    }
    Ok(wb.save_to_buffer()?)
}

fn write_table(
    ws: &mut rust_xlsxwriter::Worksheet,
    start: u32,
    t: &Table,
    header: &Format,
    bold: &Format,
    money: &Format,
    number: &Format,
) -> Result<(), AppError> {
    for (c, h) in t.headers.iter().enumerate() {
        ws.write_string_with_format(start, c as u16, *h, header)?;
    }
    for (r, cells) in t.rows.iter().enumerate() {
        let r = start + 1 + r as u32;
        for (c, cell) in cells.iter().enumerate() {
            let c = c as u16;
            match cell {
                Cell::Text(s) => ws.write_string(r, c, s)?,
                Cell::Money(d) => ws.write_with_format(r, c, *d, money)?,
                Cell::Number(d) => ws.write_with_format(r, c, *d, number)?,
            };
        }
    }
    if t.rows.is_empty() {
        ws.write_string_with_format(start + 1, 0, "Tidak ada data di periode ini.", bold)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::export::tests::sample_report;

    #[test]
    fn writes_a_zip_based_workbook() {
        let bytes = render(&sample_report()).unwrap();
        assert_eq!(&bytes[..2], b"PK");
        if let Ok(dir) = std::env::var("BANNERCALC_EXPORT_SAMPLE_DIR") {
            std::fs::write(format!("{dir}/sample.xlsx"), &bytes).unwrap();
        }
    }
}
