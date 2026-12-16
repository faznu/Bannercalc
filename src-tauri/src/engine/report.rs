//! Agregasi laporan keuntungan (fungsi murni). Semua angka dari snapshot pesanan;
//! pesanan yang dibatalkan tidak dihitung. Tanpa pembulatan, kecuali persentase margin.

use std::collections::BTreeMap;

use rust_decimal::{Decimal, RoundingStrategy};

use crate::engine::finishing::overflow;
use crate::error::AppError;
use crate::models::decimal::canonical;
use crate::models::finishing::FinishingUnit;
use crate::models::report::{
    DayRow, FinishingRow, InventorySummary, MaterialRow, OrderRow, ProfitReport, ReportSummary,
};

#[derive(Debug, Clone)]
pub struct OrderFact {
    pub order_number: String,
    pub created_at: String,
    /// Tanggal WIB `YYYY-MM-DD`.
    pub wib_date: String,
    /// Waktu WIB untuk tampilan export, `DD-MM-YYYY HH:MM`.
    pub wib_time: String,
    pub customer_name: String,
    pub cancelled: bool,
    pub grand_total: Decimal,
    pub material_total: Decimal,
    pub finishing_total: Decimal,
    pub cost_total: Decimal,
}

/// Item dari pesanan tersimpan.
#[derive(Debug, Clone)]
pub struct ItemFact {
    pub material_name: String,
    pub width_m: String,
    pub length_m: Decimal,
    pub revenue: Decimal,
    pub cost: Decimal,
}

/// Finishing dari pesanan tersimpan.
#[derive(Debug, Clone)]
pub struct FinishingFact {
    pub name: String,
    pub unit: FinishingUnit,
    pub quantity: Decimal,
    pub revenue: Decimal,
    pub cost: Decimal,
}

#[derive(Debug, Clone)]
pub struct InventoryFacts {
    pub roll_purchase_prices: Vec<Decimal>,
    pub current_stock_value: Decimal,
}

fn add(a: Decimal, b: Decimal) -> Result<Decimal, AppError> {
    a.checked_add(b).ok_or_else(overflow)
}

fn sub(a: Decimal, b: Decimal) -> Result<Decimal, AppError> {
    a.checked_sub(b).ok_or_else(overflow)
}

/// Keuntungan ÷ penjualan × 100, dibulatkan 2 desimal. `None` bila penjualan 0.
pub fn margin_percent(profit: Decimal, revenue: Decimal) -> Result<Option<Decimal>, AppError> {
    if revenue.is_zero() {
        return Ok(None);
    }
    let pct = profit
        .checked_mul(Decimal::ONE_HUNDRED)
        .and_then(|p| p.checked_div(revenue))
        .ok_or_else(overflow)?;
    Ok(Some(
        pct.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
            .normalize(),
    ))
}

pub fn build_report(
    from: &str,
    to: &str,
    generated_at: &str,
    orders: &[OrderFact],
    items: &[ItemFact],
    finishings: &[FinishingFact],
    inventory: &InventoryFacts,
) -> Result<ProfitReport, AppError> {
    let (mut revenue, mut material_revenue, mut finishing_revenue, mut cost) =
        (Decimal::ZERO, Decimal::ZERO, Decimal::ZERO, Decimal::ZERO);
    let mut saved = 0u32;
    let mut cancelled = 0u32;
    // tanggal → (jumlah pesanan, penjualan, modal)
    let mut days: BTreeMap<&str, (u32, Decimal, Decimal)> = BTreeMap::new();
    let mut order_rows = Vec::new();
    for o in orders {
        if o.cancelled {
            cancelled += 1;
            continue;
        }
        saved += 1;
        revenue = add(revenue, o.grand_total)?;
        material_revenue = add(material_revenue, o.material_total)?;
        finishing_revenue = add(finishing_revenue, o.finishing_total)?;
        cost = add(cost, o.cost_total)?;
        let day = days
            .entry(&o.wib_date)
            .or_insert((0, Decimal::ZERO, Decimal::ZERO));
        day.0 += 1;
        day.1 = add(day.1, o.grand_total)?;
        day.2 = add(day.2, o.cost_total)?;
        order_rows.push(OrderRow {
            order_number: o.order_number.clone(),
            created_at: o.created_at.clone(),
            created_at_wib: o.wib_time.clone(),
            customer_name: o.customer_name.clone(),
            revenue: canonical(o.grand_total),
            cost: canonical(o.cost_total),
            profit: canonical(sub(o.grand_total, o.cost_total)?),
        });
    }
    order_rows.sort_by(|a, b| a.created_at.cmp(&b.created_at));
    let profit = sub(revenue, cost)?;

    let mut by_day = Vec::with_capacity(days.len());
    for (date, (n, rev, c)) in days {
        by_day.push(DayRow {
            date: date.to_string(),
            orders: n,
            revenue: canonical(rev),
            cost: canonical(c),
            profit: canonical(sub(rev, c)?),
        });
    }

    // (bahan, lebar) → (item, panjang, penjualan, modal)
    let mut materials: BTreeMap<(&str, &str), (u32, Decimal, Decimal, Decimal)> = BTreeMap::new();
    for i in items {
        let m = materials.entry((&i.material_name, &i.width_m)).or_insert((
            0,
            Decimal::ZERO,
            Decimal::ZERO,
            Decimal::ZERO,
        ));
        m.0 += 1;
        m.1 = add(m.1, i.length_m)?;
        m.2 = add(m.2, i.revenue)?;
        m.3 = add(m.3, i.cost)?;
    }
    let mut by_material = Vec::with_capacity(materials.len());
    let mut material_sort = Vec::with_capacity(materials.len());
    for ((name, width), (n, len, rev, c)) in materials {
        material_sort.push(rev);
        by_material.push(MaterialRow {
            material_name: name.to_string(),
            width_m: width.to_string(),
            items: n,
            length_m: canonical(len),
            revenue: canonical(rev),
            cost: canonical(c),
            profit: canonical(sub(rev, c)?),
        });
    }
    by_material = sort_by_revenue_desc(by_material, material_sort);

    // (nama, satuan) → (jumlah, penjualan, modal)
    let mut fins: BTreeMap<(&str, &str), (FinishingUnit, Decimal, Decimal, Decimal)> =
        BTreeMap::new();
    for f in finishings {
        let unit_key = match f.unit {
            FinishingUnit::PerPoint => "per_point",
            FinishingUnit::PerMeter => "per_meter",
            FinishingUnit::Fixed => "fixed",
        };
        let e = fins.entry((&f.name, unit_key)).or_insert((
            f.unit,
            Decimal::ZERO,
            Decimal::ZERO,
            Decimal::ZERO,
        ));
        e.1 = add(e.1, f.quantity)?;
        e.2 = add(e.2, f.revenue)?;
        e.3 = add(e.3, f.cost)?;
    }
    let mut by_finishing = Vec::with_capacity(fins.len());
    let mut finishing_sort = Vec::with_capacity(fins.len());
    for ((name, _), (unit, qty, rev, c)) in fins {
        finishing_sort.push(rev);
        by_finishing.push(FinishingRow {
            finishing_name: name.to_string(),
            unit,
            quantity: canonical(qty),
            revenue: canonical(rev),
            cost: canonical(c),
            profit: canonical(sub(rev, c)?),
        });
    }
    by_finishing = sort_by_revenue_desc(by_finishing, finishing_sort);

    let mut purchase_total = Decimal::ZERO;
    for p in &inventory.roll_purchase_prices {
        purchase_total = add(purchase_total, *p)?;
    }

    Ok(ProfitReport {
        from: from.to_string(),
        to: to.to_string(),
        generated_at: generated_at.to_string(),
        summary: ReportSummary {
            saved_orders: saved,
            cancelled_orders: cancelled,
            revenue: canonical(revenue),
            material_revenue: canonical(material_revenue),
            finishing_revenue: canonical(finishing_revenue),
            cost: canonical(cost),
            profit: canonical(profit),
            margin_percent: margin_percent(profit, revenue)?.map(canonical),
        },
        by_day,
        by_material,
        by_finishing,
        orders: order_rows,
        inventory: InventorySummary {
            rolls_purchased: inventory.roll_purchase_prices.len() as u32,
            purchase_total: canonical(purchase_total),
            current_stock_value: canonical(inventory.current_stock_value),
        },
    })
}

/// Urutkan baris berdasarkan penjualan terbesar; urutan nama dipertahankan bila sama.
fn sort_by_revenue_desc<T>(rows: Vec<T>, revenue: Vec<Decimal>) -> Vec<T> {
    let mut paired: Vec<(Decimal, T)> = revenue.into_iter().zip(rows).collect();
    paired.sort_by_key(|p| std::cmp::Reverse(p.0));
    paired.into_iter().map(|(_, r)| r).collect()
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use super::*;

    fn dec(s: &str) -> Decimal {
        Decimal::from_str(s).unwrap()
    }

    fn order(n: &str, day: &str, total: &str, cost: &str, cancelled: bool) -> OrderFact {
        OrderFact {
            order_number: n.into(),
            created_at: format!("{day}T03:00:00.000Z"),
            wib_date: day.into(),
            wib_time: String::new(),
            customer_name: String::new(),
            cancelled,
            grand_total: dec(total),
            material_total: dec(total),
            finishing_total: Decimal::ZERO,
            cost_total: dec(cost),
        }
    }

    fn no_inventory() -> InventoryFacts {
        InventoryFacts {
            roll_purchase_prices: vec![],
            current_stock_value: Decimal::ZERO,
        }
    }

    #[test]
    fn margin_is_rounded_to_two_decimals_and_none_without_revenue() {
        assert_eq!(
            margin_percent(dec("1"), dec("3")).unwrap(),
            Some(dec("33.33"))
        );
        assert_eq!(
            margin_percent(dec("2"), dec("3")).unwrap(),
            Some(dec("66.67"))
        );
        assert_eq!(
            margin_percent(dec("-50"), dec("200")).unwrap(),
            Some(dec("-25"))
        );
        assert_eq!(margin_percent(dec("0"), dec("0")).unwrap(), None);
    }

    #[test]
    fn cancelled_orders_are_counted_but_excluded_from_totals() {
        let r = build_report(
            "2026-12-01",
            "2026-12-02",
            "",
            &[
                order("A", "2026-12-02", "300000", "180000", false),
                order("B", "2026-12-01", "100000", "70000", false),
                order("C", "2026-12-01", "999999", "1", true),
            ],
            &[],
            &[],
            &no_inventory(),
        )
        .unwrap();

        assert_eq!((r.summary.saved_orders, r.summary.cancelled_orders), (2, 1));
        assert_eq!(r.summary.revenue, "400000");
        assert_eq!(r.summary.cost, "250000");
        assert_eq!(r.summary.profit, "150000");
        assert_eq!(r.summary.margin_percent.as_deref(), Some("37.5"));
        let days: Vec<_> = r
            .by_day
            .iter()
            .map(|d| (d.date.as_str(), d.orders, d.profit.as_str()))
            .collect();
        assert_eq!(
            days,
            [("2026-12-01", 1, "30000"), ("2026-12-02", 1, "120000")]
        );
        let numbers: Vec<_> = r.orders.iter().map(|o| o.order_number.as_str()).collect();
        assert_eq!(numbers, ["B", "A"], "urut waktu, tanpa yang dibatalkan");
    }

    #[test]
    fn groups_materials_and_finishings_sorted_by_revenue() {
        let item = |name: &str, w: &str, len: &str, rev: &str, cost: &str| ItemFact {
            material_name: name.into(),
            width_m: w.into(),
            length_m: dec(len),
            revenue: dec(rev),
            cost: dec(cost),
        };
        let fin = |name: &str, unit, qty: &str, rev: &str| FinishingFact {
            name: name.into(),
            unit,
            quantity: dec(qty),
            revenue: dec(rev),
            cost: Decimal::ZERO,
        };

        let r = build_report(
            "2026-12-01",
            "2026-12-31",
            "",
            &[],
            &[
                item("Vinyl", "2.2", "3", "105000", "66000"),
                item("Vinyl", "3.2", "6", "300000", "180000"),
                item("Vinyl", "3.2", "1.5", "75000", "45000"),
            ],
            &[
                fin("Mata ayam", FinishingUnit::PerPoint, "12", "8400"),
                fin("Desain", FinishingUnit::Fixed, "1", "10000"),
                fin("Mata ayam", FinishingUnit::PerPoint, "4", "2800"),
            ],
            &InventoryFacts {
                roll_purchase_prices: vec![dec("1500000"), dec("300000")],
                current_stock_value: dec("1620000"),
            },
        )
        .unwrap();

        let mats: Vec<_> = r
            .by_material
            .iter()
            .map(|m| {
                (
                    m.width_m.as_str(),
                    m.items,
                    m.length_m.as_str(),
                    m.revenue.as_str(),
                    m.profit.as_str(),
                )
            })
            .collect();
        assert_eq!(
            mats,
            [
                ("3.2", 2, "7.5", "375000", "150000"),
                ("2.2", 1, "3", "105000", "39000")
            ]
        );
        let fins: Vec<_> = r
            .by_finishing
            .iter()
            .map(|f| {
                (
                    f.finishing_name.as_str(),
                    f.quantity.as_str(),
                    f.revenue.as_str(),
                )
            })
            .collect();
        assert_eq!(
            fins,
            [("Mata ayam", "16", "11200"), ("Desain", "1", "10000")]
        );
        assert_eq!(r.inventory.rolls_purchased, 2);
        assert_eq!(r.inventory.purchase_total, "1800000");
        assert_eq!(r.inventory.current_stock_value, "1620000");
    }

    #[test]
    fn empty_period_is_all_zero() {
        let r = build_report(
            "2026-12-16",
            "2026-12-16",
            "",
            &[],
            &[],
            &[],
            &no_inventory(),
        )
        .unwrap();

        assert_eq!(r.summary.revenue, "0");
        assert_eq!(r.summary.margin_percent, None);
        assert!(r.by_day.is_empty() && r.orders.is_empty());
    }
}
