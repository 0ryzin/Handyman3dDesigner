//! Trade prices the user brings in from their own account (Howdens).
//!
//! Howdens publishes no price feed or API, and its terms ask trade customers to keep their login
//! details to themselves and not to copy its site's content, so the app never signs in or reads
//! Howdens' pages. Instead the user imports their own quote, project list or price list (CSV or
//! XLSX, or text pasted from it), or types a price on a product. Each price is kept with the
//! account (or depot) it came from, whether it includes VAT, and the date; prices aren't assumed
//! to be the same for every account.

use rusqlite::{params, Connection};
use serde::Serialize;

#[derive(Serialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct ImportReport {
    /// (code, product name, price in pence as given)
    pub matched: Vec<(String, String, i64)>,
    /// Codes found that aren't in the catalogue.
    pub unknown: Vec<String>,
    /// Rows with a code but no price that could be read.
    pub no_price: Vec<String>,
}

/// A Howdens-style product code: three letters and four digits (RKC8272, LAM3412, SNK5173).
pub fn is_code(s: &str) -> bool {
    let b = s.trim().as_bytes();
    b.len() == 7 && b[..3].iter().all(|c| c.is_ascii_uppercase()) && b[3..].iter().all(|c| c.is_ascii_digit())
}

/// "£1,234.50", "1234.5", "123" → pence.
pub fn money(s: &str) -> Option<i64> {
    let t: String = s.trim().trim_start_matches('£').chars().filter(|c| *c != ',' && *c != ' ').collect();
    if t.is_empty() || !t.chars().all(|c| c.is_ascii_digit() || c == '.') {
        return None;
    }
    let v: f64 = t.parse().ok()?;
    (v > 0.0 && v < 100_000.0).then(|| (v * 100.0).round() as i64)
}

/// Finds (code, price) in each row: the code is any cell that looks like a Howdens code; the price
/// is taken from a column whose heading says price / each / net / unit (if there is one), else
/// from the first money-like cell after the code. Quantities and totals aren't taken as prices
/// when a price column is named.
pub fn rows_to_prices(headers: &[String], rows: &[Vec<String>]) -> Vec<(String, Option<i64>)> {
    let price_col = headers.iter().position(|h| {
        let h = h.to_lowercase();
        (h.contains("price") || h.contains("each") || h.contains("unit") || h.contains("net")) && !h.contains("total")
    });
    let mut out = Vec::new();
    for r in rows {
        let Some(ci) = r.iter().position(|c| is_code(c)) else { continue };
        let code = r[ci].trim().to_string();
        let price = match price_col {
            Some(pc) => r.get(pc).and_then(|c| money(c)),
            None => r.iter().skip(ci + 1).find_map(|c| if c.contains('.') || c.contains('£') { money(c) } else { None }),
        };
        out.push((code, price));
    }
    out
}

/// Splits pasted text into rows of cells (tabs, commas or runs of 2+ spaces).
pub fn text_rows(text: &str) -> (Vec<String>, Vec<Vec<String>>) {
    let mut rows: Vec<Vec<String>> = text
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            if l.contains('\t') {
                l.split('\t').map(|c| c.trim().to_string()).collect()
            } else if l.contains(',') && !l.contains('£') {
                l.split(',').map(|c| c.trim().trim_matches('"').to_string()).collect()
            } else {
                l.split_whitespace().map(|c| c.to_string()).collect()
            }
        })
        .collect();
    let headers = if rows.first().is_some_and(|r| !r.iter().any(|c| is_code(c))) { rows.remove(0) } else { Vec::new() };
    (headers, rows)
}

/// Keeps the prices for `account`. A price excluding VAT is also turned into the price including
/// VAT at `vat_percent` (the rate the user gives, not an assumed one) for the basket, which works
/// in prices including VAT like the other retailers'.
pub fn import(c: &Connection, prices: &[(String, Option<i64>)], account: &str, includes_vat: bool, vat_percent: f64, source: &str) -> Result<ImportReport, String> {
    let mut rep = ImportReport::default();
    let at = crate::smartcheck::now_iso();
    for (code, price) in prices {
        let Some(item) = crate::shop::items().iter().find(|i| i.retailer == "Howdens" && i.code.eq_ignore_ascii_case(code)) else {
            rep.unknown.push(code.clone());
            continue;
        };
        let Some(p) = *price else {
            rep.no_price.push(code.clone());
            continue;
        };
        c.execute(
            "INSERT INTO trade_prices (product_key, retailer, code, account, price_pence, includes_vat, checked_at, source)
             VALUES (?1, 'Howdens', ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(product_key, account) DO UPDATE SET price_pence = excluded.price_pence, includes_vat = excluded.includes_vat,
               checked_at = excluded.checked_at, source = excluded.source",
            params![item.key, item.code, account, p, includes_vat as i64, at, source],
        )
        .map_err(|e| e.to_string())?;
        let with_vat = if includes_vat { p } else { (p as f64 * (1.0 + vat_percent / 100.0)).round() as i64 };
        let before = crate::smartcheck::current_price(c, &item.key);
        let read = crate::shop::PageRead { price_pence: with_vat, ..Default::default() };
        let mut row = crate::smartcheck::outcome(&item.key, "Howdens", &read, before, "trade import", source);
        row.message = format!(
            "{} trade price £{:.2} {}{}",
            if account.is_empty() { "Your".to_string() } else { format!("{account}:") },
            p as f64 / 100.0,
            if includes_vat { "including VAT" } else { "excluding VAT" },
            if includes_vat { String::new() } else { format!(" (£{:.2} with {vat_percent}% VAT)", with_vat as f64 / 100.0) }
        );
        crate::smartcheck::record(c, &row)?;
        crate::shop::record(c, &item.key, &read)?;
        rep.matched.push((item.code.clone(), item.name.clone(), p));
    }
    Ok(rep)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_and_money() {
        assert!(is_code("RKC8272") && is_code("LAM3412") && !is_code("RKC827") && !is_code("rkc8272"));
        assert_eq!(money("£1,234.50"), Some(123_450));
        assert_eq!(money("2"), Some(200));
        assert_eq!(money("abc"), None);
    }

    #[test]
    fn a_quote_is_read_with_its_price_column() {
        let (h, r) = text_rows("Code\tDescription\tQty\tUnit price\tTotal\nRKC8272\tBase cabinet 1000\t2\t£98.00\t£196.00\nLAM3412\tOven\t1\t310.50\t310.50\nZZZ9999\tSomething\t1\t5.00\t5.00\n");
        let p = rows_to_prices(&h, &r);
        assert_eq!(p, vec![("RKC8272".into(), Some(9800)), ("LAM3412".into(), Some(31050)), ("ZZZ9999".into(), Some(500))]);
    }

    #[test]
    fn imported_prices_reach_the_catalogue_with_vat_and_account() {
        let mut c = Connection::open_in_memory().expect("db");
        crate::db::migrate(&mut c, crate::db::MIGRATIONS).expect("migrate");
        let item = crate::shop::items().iter().find(|i| i.retailer == "Howdens").expect("Howdens");
        let rep = import(&c, &[(item.code.clone(), Some(10_000)), ("ABC1234".into(), Some(500))], "Paisley depot", false, 20.0, "test quote").expect("import");
        assert_eq!(rep.matched.len(), 1);
        assert_eq!(rep.unknown, vec!["ABC1234".to_string()]);
        // £100 excluding VAT at 20% is £120 in the basket's terms.
        assert_eq!(crate::smartcheck::current_price(&c, &item.key), 12_000);
        let st = crate::smartcheck::price_status(Some(&c), item, crate::smartcheck::today());
        assert_eq!((st.status.as_str(), st.vat.as_str(), st.trade_account.as_str()), ("confirmed", "excluding VAT", "Paisley depot"));
    }
}
