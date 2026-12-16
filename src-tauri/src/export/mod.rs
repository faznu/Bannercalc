//! Export laporan keuntungan. Laporan diubah sekali menjadi tabel (`tables`), lalu
//! ditulis ke Excel (`xlsx`) atau PDF (`pdf`). Keduanya menghasilkan byte di memori;
//! command yang menulis ke file pilihan pengguna.

pub mod pdf;
pub mod xlsx;

use rust_decimal::Decimal;

use crate::error::AppError;
use crate::models::decimal::parse_stored;
use crate::models::finishing::FinishingUnit;
use crate::models::report::ProfitReport;

#[derive(Debug, Clone, PartialEq)]
pub enum Cell {
    Text(String),
    Money(Decimal),
    /// Panjang, jumlah, persentase — angka tanpa simbol mata uang.
    Number(Decimal),
}

#[derive(Debug, Clone)]
pub struct Table {
    pub title: &'static str,
    pub headers: Vec<&'static str>,
    pub rows: Vec<Vec<Cell>>,
}

/// "2026-12-02" → "02-12-2026"
pub fn id_date(iso: &str) -> String {
    match (iso.get(0..4), iso.get(5..7), iso.get(8..10)) {
        (Some(y), Some(m), Some(d)) => format!("{d}-{m}-{y}"),
        _ => iso.to_string(),
    }
}

/// Format Indonesia seperti `formatDecimalId` di frontend: "1234567.5" → "1.234.567,5".
pub fn id_number(d: Decimal, group_thousands: bool) -> String {
    let s = d.normalize().to_string();
    let (neg, s) = s
        .strip_prefix('-')
        .map_or((false, s.as_str()), |r| (true, r));
    let (int, frac) = s.split_once('.').unwrap_or((s, ""));
    let mut grouped = String::with_capacity(int.len() + int.len() / 3);
    for (i, c) in int.chars().enumerate() {
        if group_thousands && i > 0 && (int.len() - i) % 3 == 0 {
            grouped.push('.');
        }
        grouped.push(c);
    }
    let sign = if neg { "-" } else { "" };
    if frac.is_empty() {
        format!("{sign}{grouped}")
    } else {
        format!("{sign}{grouped},{frac}")
    }
}

/// "48000" → "Rp48.000"; negatif "-Rp5.000".
pub fn rupiah(d: Decimal) -> String {
    let n = id_number(d, true);
    match n.strip_prefix('-') {
        Some(rest) => format!("-Rp{rest}"),
        None => format!("Rp{n}"),
    }
}

fn unit_label(u: FinishingUnit) -> &'static str {
    match u {
        FinishingUnit::PerPoint => "titik",
        FinishingUnit::PerMeter => "meter",
        FinishingUnit::Fixed => "tetap",
    }
}

pub fn file_name(report: &ProfitReport, extension: &str) -> String {
    format!(
        "laporan-keuntungan_{}_{}.{extension}",
        report.from, report.to
    )
}

pub fn tables(r: &ProfitReport) -> Result<Vec<Table>, AppError> {
    let money = |s: &str| parse_stored(s).map(Cell::Money);
    let number = |s: &str| parse_stored(s).map(Cell::Number);
    let text = |s: &str| Cell::Text(s.to_string());
    let count = |n: u32| Cell::Number(Decimal::from(n));
    let s = &r.summary;

    let summary = vec![
        vec![text("Pesanan tersimpan"), count(s.saved_orders)],
        vec![
            text("Pesanan dibatalkan (tidak dihitung)"),
            count(s.cancelled_orders),
        ],
        vec![text("Penjualan bahan"), money(&s.material_revenue)?],
        vec![text("Penjualan finishing"), money(&s.finishing_revenue)?],
        vec![text("Total penjualan"), money(&s.revenue)?],
        vec![text("Total modal"), money(&s.cost)?],
        vec![text("Keuntungan"), money(&s.profit)?],
        vec![
            text("Margin (%)"),
            match &s.margin_percent {
                Some(m) => number(m)?,
                None => text("-"),
            },
        ],
        vec![
            text("Roll dibeli di periode ini"),
            count(r.inventory.rolls_purchased),
        ],
        vec![
            text("Total pembelian roll"),
            money(&r.inventory.purchase_total)?,
        ],
        vec![
            text("Nilai stok saat laporan dibuat"),
            money(&r.inventory.current_stock_value)?,
        ],
    ];

    let mut by_day = Vec::with_capacity(r.by_day.len());
    for d in &r.by_day {
        by_day.push(vec![
            text(&id_date(&d.date)),
            count(d.orders),
            money(&d.revenue)?,
            money(&d.cost)?,
            money(&d.profit)?,
        ]);
    }
    let mut by_material = Vec::with_capacity(r.by_material.len());
    for m in &r.by_material {
        by_material.push(vec![
            text(&m.material_name),
            number(&m.width_m)?,
            count(m.items),
            number(&m.length_m)?,
            money(&m.revenue)?,
            money(&m.cost)?,
            money(&m.profit)?,
        ]);
    }
    let mut by_finishing = Vec::with_capacity(r.by_finishing.len());
    for f in &r.by_finishing {
        by_finishing.push(vec![
            text(&f.finishing_name),
            text(unit_label(f.unit)),
            number(&f.quantity)?,
            money(&f.revenue)?,
            money(&f.cost)?,
            money(&f.profit)?,
        ]);
    }
    let mut orders = Vec::with_capacity(r.orders.len());
    for o in &r.orders {
        orders.push(vec![
            text(&o.order_number),
            text(&o.created_at_wib),
            text(&o.customer_name),
            money(&o.revenue)?,
            money(&o.cost)?,
            money(&o.profit)?,
        ]);
    }

    Ok(vec![
        Table {
            title: "Ringkasan",
            headers: vec!["Keterangan", "Nilai"],
            rows: summary,
        },
        Table {
            title: "Per Hari",
            headers: vec!["Tanggal", "Pesanan", "Penjualan", "Modal", "Keuntungan"],
            rows: by_day,
        },
        Table {
            title: "Per Bahan",
            headers: vec![
                "Bahan",
                "Lebar (m)",
                "Item",
                "Panjang (m)",
                "Penjualan",
                "Modal",
                "Keuntungan",
            ],
            rows: by_material,
        },
        Table {
            title: "Per Finishing",
            headers: vec![
                "Finishing",
                "Satuan",
                "Jumlah",
                "Penjualan",
                "Modal",
                "Keuntungan",
            ],
            rows: by_finishing,
        },
        Table {
            title: "Pesanan",
            headers: vec![
                "No. pesanan",
                "Waktu (WIB)",
                "Pelanggan",
                "Penjualan",
                "Modal",
                "Keuntungan",
            ],
            rows: orders,
        },
    ])
}

#[cfg(test)]
pub(crate) mod tests {
    use std::str::FromStr;

    use super::*;
    use crate::models::report::*;

    pub fn sample_report() -> ProfitReport {
        ProfitReport {
            from: "2026-12-01".into(),
            to: "2026-12-16".into(),
            generated_at: "16-12-2026 14:20".into(),
            summary: ReportSummary {
                saved_orders: 2,
                cancelled_orders: 1,
                revenue: "624000".into(),
                material_revenue: "608000".into(),
                finishing_revenue: "16000".into(),
                cost: "390400".into(),
                profit: "233600".into(),
                margin_percent: Some("37.44".into()),
            },
            by_day: vec![DayRow {
                date: "2026-12-02".into(),
                orders: 2,
                revenue: "624000".into(),
                cost: "390400".into(),
                profit: "233600".into(),
            }],
            by_material: vec![MaterialRow {
                material_name: "Vinyl 340 (Ömer & Co)".into(),
                width_m: "3.2".into(),
                items: 2,
                length_m: "12.5".into(),
                revenue: "608000".into(),
                cost: "375000".into(),
                profit: "233000".into(),
            }],
            by_finishing: vec![FinishingRow {
                finishing_name: "Mata ayam".into(),
                unit: FinishingUnit::PerPoint,
                quantity: "32".into(),
                revenue: "16000".into(),
                cost: "15400".into(),
                profit: "600".into(),
            }],
            orders: (1..=70)
                .map(|i| OrderRow {
                    order_number: format!("BC-20261202-{i:04}"),
                    created_at: "2026-12-02T03:00:00.000Z".into(),
                    created_at_wib: "02-12-2026 10:00".into(),
                    customer_name: format!("Pelanggan (uji) \\ nomor {i} dengan nama yang panjang"),
                    revenue: "8914.29".into(),
                    cost: "5577.14".into(),
                    profit: "3337.15".into(),
                })
                .collect(),
            inventory: InventorySummary {
                rolls_purchased: 1,
                purchase_total: "1500000".into(),
                current_stock_value: "1620000".into(),
            },
        }
    }

    #[test]
    fn formats_like_the_frontend() {
        let d = |s: &str| Decimal::from_str(s).unwrap();
        assert_eq!(rupiah(d("48000")), "Rp48.000");
        assert_eq!(rupiah(d("17500.5")), "Rp17.500,5");
        assert_eq!(rupiah(d("-5000")), "-Rp5.000");
        assert_eq!(rupiah(d("100")), "Rp100");
        assert_eq!(rupiah(d("1234567")), "Rp1.234.567");
        assert_eq!(id_number(d("1000"), false), "1000");
        assert_eq!(id_number(d("3.20"), false), "3,2");
        assert_eq!(id_date("2026-12-02"), "02-12-2026");
    }

    #[test]
    fn tables_cover_every_section() {
        let t = tables(&sample_report()).unwrap();
        let titles: Vec<_> = t.iter().map(|t| t.title).collect();
        assert_eq!(
            titles,
            [
                "Ringkasan",
                "Per Hari",
                "Per Bahan",
                "Per Finishing",
                "Pesanan"
            ]
        );
        for table in &t {
            for row in &table.rows {
                assert_eq!(row.len(), table.headers.len(), "{}", table.title);
            }
        }
        assert_eq!(t[4].rows.len(), 70);
    }
}
