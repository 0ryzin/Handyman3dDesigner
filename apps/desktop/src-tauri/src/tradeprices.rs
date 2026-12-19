//! Trade prices the user brings in from their own account (Howdens).
//!
//! Howdens publishes no price feed or API, and its terms ask trade customers to keep their login
//! details to themselves and not to copy its site's content, so the app never signs in or reads
//! Howdens' pages. Instead the user imports their own quote, project list or price list (CSV or
//! XLSX, or text pasted from it), or types a price on a product. Each price is kept with the
//! account (or depot) it came from, whether it includes VAT, and the date; prices aren't assumed
//! to be the same for every account.

use rusqlite::{params, Connection, OptionalExtension};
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
    /// The account these prices were kept for.
    pub account: String,
    /// Whether they are the prices used in quotes (the account chosen for quotes, or the first one).
    pub used_for_quotes: bool,
}

/// One line of a paste or file, before anything is saved, so the user can see what will be kept.
#[derive(Serialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct PreviewRow {
    pub code: String,
    /// The catalogue product with this code ("" when the code isn't in the catalogue).
    pub name: String,
    pub price_pence: Option<i64>,
    /// The price already kept for this account, if any.
    pub current_pence: Option<i64>,
}

#[derive(Serialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct Preview {
    pub rows: Vec<PreviewRow>,
    /// "including" or "excluding" when the text says (e.g. "ex VAT"), else "".
    pub vat_hint: String,
}

/// A kept trade price, for the list in Retailer accounts.
#[derive(Serialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct TradeRow {
    pub product_key: String,
    pub code: String,
    pub name: String,
    pub account: String,
    pub price_pence: i64,
    pub includes_vat: bool,
    pub vat_percent: Option<f64>,
    pub checked_at: String,
    pub source: String,
    /// confirmed (within the Howdens check interval) or outdated.
    pub status: String,
    pub used_for_quotes: bool,
}

const ACCOUNT_KEY: &str = "howdens_account";

/// The account (or depot) whose prices are used in quotes; "" before any price is kept.
pub fn chosen_account(c: &Connection) -> String {
    crate::smartcheck::get_state(c, ACCOUNT_KEY)
}

/// Every account or depot that has prices kept.
pub fn accounts(c: &Connection) -> Result<Vec<String>, String> {
    let mut st = c.prepare("SELECT DISTINCT account FROM trade_prices ORDER BY account").map_err(|e| e.to_string())?;
    let v = st.query_map([], |r| r.get::<_, String>(0)).map_err(|e| e.to_string())?.filter_map(Result::ok).collect();
    Ok(v)
}

fn with_vat(p: i64, includes_vat: bool, vat_percent: f64) -> i64 {
    if includes_vat {
        p
    } else {
        (p as f64 * (1.0 + vat_percent / 100.0)).round() as i64
    }
}

/// Puts one kept price into the catalogue (the price shown in the Shop and used in baskets) and
/// records it in the product's check history.
fn apply(c: &Connection, key: &str, account: &str, p: i64, includes_vat: bool, vat_percent: f64, source: &str) -> Result<(), String> {
    let gross = with_vat(p, includes_vat, vat_percent);
    let before = crate::smartcheck::current_price(c, key);
    let read = crate::shop::PageRead { price_pence: gross, ..Default::default() };
    let mut row = crate::smartcheck::outcome(key, "Howdens", &read, before, "trade import", source);
    row.message = format!(
        "{} trade price £{:.2} {}{}",
        if account.is_empty() { "Your".to_string() } else { format!("{account}:") },
        p as f64 / 100.0,
        if includes_vat { "including VAT" } else { "excluding VAT" },
        if includes_vat { String::new() } else { format!(" (£{:.2} with {vat_percent}% VAT)", gross as f64 / 100.0) }
    );
    crate::smartcheck::record(c, &row)?;
    crate::shop::record(c, key, &read)
}

/// Makes `account` the one whose prices are used in quotes, and applies its prices. Prices kept
/// without VAT whose rate wasn't recorded use `vat_percent` (the rate the user has set).
pub fn use_account(c: &Connection, account: &str, vat_percent: f64) -> Result<usize, String> {
    crate::smartcheck::set_state(c, ACCOUNT_KEY, account);
    let rows: Vec<(String, i64, bool, Option<f64>, String)> = {
        let mut st = c
            .prepare("SELECT product_key, price_pence, includes_vat, vat_percent, source FROM trade_prices WHERE account = ?1")
            .map_err(|e| e.to_string())?;
        let v = st
            .query_map(params![account], |r| Ok((r.get(0)?, r.get(1)?, r.get::<_, i64>(2)? != 0, r.get(3)?, r.get(4)?)))
            .map_err(|e| e.to_string())?
            .filter_map(Result::ok)
            .collect();
        v
    };
    for (key, p, inc, vat, source) in &rows {
        apply(c, key, account, *p, *inc, vat.unwrap_or(vat_percent), &format!("{source} (switched to this account)"))?;
    }
    Ok(rows.len())
}

/// All kept prices, newest first.
pub fn list(c: &Connection, today: i64) -> Result<Vec<TradeRow>, String> {
    let days = crate::smartcheck::policies(Some(c)).iter().find(|p| p.0 == "Howdens").map(|p| p.1).unwrap_or(30);
    let chosen = chosen_account(c);
    let mut st = c
        .prepare("SELECT product_key, code, account, price_pence, includes_vat, vat_percent, checked_at, source FROM trade_prices ORDER BY checked_at DESC, code")
        .map_err(|e| e.to_string())?;
    let rows = st
        .query_map([], |r| {
            Ok(TradeRow {
                product_key: r.get(0)?,
                code: r.get(1)?,
                account: r.get(2)?,
                price_pence: r.get(3)?,
                includes_vat: r.get::<_, i64>(4)? != 0,
                vat_percent: r.get(5)?,
                checked_at: r.get(6)?,
                source: r.get(7)?,
                ..Default::default()
            })
        })
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .map(|mut t| {
            t.name = crate::shop::items().iter().find(|i| i.key == t.product_key).map(|i| i.name.clone()).unwrap_or_default();
            let fresh = crate::smartcheck::day_number(&t.checked_at).is_some_and(|d| today - d <= days);
            t.status = if fresh { "confirmed" } else { "outdated" }.into();
            t.used_for_quotes = t.account == chosen;
            t
        })
        .collect();
    Ok(rows)
}

/// Forgets one kept price. If it was the one in use, the product goes back to having no
/// confirmed Howdens price (nothing is invented in its place).
pub fn remove(c: &Connection, key: &str, account: &str) -> Result<(), String> {
    c.execute("DELETE FROM trade_prices WHERE product_key = ?1 AND account = ?2", params![key, account]).map_err(|e| e.to_string())?;
    if account == chosen_account(c) {
        c.execute("DELETE FROM shop_refresh WHERE key = ?1", params![key]).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// What a paste or file would bring in, without saving anything.
pub fn preview(c: &Connection, prices: &[(String, Option<i64>)], account: &str, text: &str) -> Preview {
    let rows = prices
        .iter()
        .map(|(code, p)| {
            let item = crate::shop::items().iter().find(|i| i.retailer == "Howdens" && i.code.eq_ignore_ascii_case(code));
            let current = item.and_then(|i| {
                c.query_row("SELECT price_pence FROM trade_prices WHERE product_key = ?1 AND account = ?2", params![i.key, account], |r| r.get(0))
                    .optional()
                    .ok()
                    .flatten()
            });
            PreviewRow { code: code.to_uppercase(), name: item.map(|i| i.name.clone()).unwrap_or_default(), price_pence: *p, current_pence: current }
        })
        .collect();
    Preview { rows, vat_hint: vat_hint(text).into() }
}

/// "ex VAT" / "exc. VAT" / "excluding VAT" → excluding; "inc VAT" / "including VAT" → including.
pub fn vat_hint(text: &str) -> &'static str {
    let t = text.to_lowercase().replace(['.', '-'], " ").split_whitespace().collect::<Vec<_>>().join(" ");
    let ex = ["ex vat", "exc vat", "excl vat", "excluding vat", "exclusive of vat", "+ vat", "+vat"].iter().any(|k| t.contains(k));
    let inc = ["inc vat", "incl vat", "including vat", "inclusive of vat"].iter().any(|k| t.contains(k));
    match (ex, inc) {
        (true, false) => "excluding",
        (false, true) => "including",
        _ => "",
    }
}

/// Codes and prices from text copied off a web page, where the code and the price are usually on
/// different lines ("Product code: RKC8272 … £98.00"). Each code takes the first £ price after it,
/// before the next code. Prices crossed out as "was" prices are skipped.
pub fn loose_prices(text: &str) -> Vec<(String, Option<i64>)> {
    let words: Vec<&str> = text.split(|ch: char| ch.is_whitespace() || ch == ':' || ch == ',' || ch == '(' || ch == ')' || ch == '|').filter(|w| !w.is_empty()).collect();
    let mut out: Vec<(String, Option<i64>)> = Vec::new();
    let mut i = 0;
    while i < words.len() {
        if is_code(words[i]) {
            let code = words[i].to_string();
            let mut price = None;
            let mut j = i + 1;
            while j < words.len() && !is_code(words[j]) {
                let w = words[j];
                let was = j > 0 && words[j - 1].eq_ignore_ascii_case("was");
                if price.is_none() && !was && w.starts_with('£') {
                    price = money(w);
                }
                j += 1;
            }
            if !out.iter().any(|(c, _)| *c == code) {
                out.push((code, price));
            }
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

/// The best reading of pasted text: as a table, or loosely (see below), whichever finds more prices.
pub fn read_text(text: &str) -> Vec<(String, Option<i64>)> {
    let (h, r) = text_rows(text);
    let table = rows_to_prices(&h, &r);
    let loose = loose_prices(text);
    let priced = |v: &[(String, Option<i64>)]| v.iter().filter(|(_, p)| p.is_some()).count();
    // A quote laid out as a table reads best as one; a copied web page (code and price on
    // different lines) reads best loosely. Whichever finds more prices is used.
    if priced(&loose) > priced(&table) {
        loose
    } else {
        table
    }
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
    let mut rep = ImportReport { account: account.to_string(), ..Default::default() };
    let at = crate::smartcheck::now_iso();
    // The first account brought in (since 0.3.2) is the one used for quotes until the user picks
    // another, so prices from a second depot are kept but don't silently replace the first one's.
    let mut chosen = chosen_account(c);
    if chosen.is_empty() {
        crate::smartcheck::set_state(c, ACCOUNT_KEY, account);
        chosen = account.to_string();
    }
    rep.used_for_quotes = chosen == account;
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
            "INSERT INTO trade_prices (product_key, retailer, code, account, price_pence, includes_vat, checked_at, source, vat_percent)
             VALUES (?1, 'Howdens', ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(product_key, account) DO UPDATE SET price_pence = excluded.price_pence, includes_vat = excluded.includes_vat,
               checked_at = excluded.checked_at, source = excluded.source, vat_percent = excluded.vat_percent",
            params![item.key, item.code, account, p, includes_vat as i64, at, source, if includes_vat { None } else { Some(vat_percent) }],
        )
        .map_err(|e| e.to_string())?;
        if rep.used_for_quotes {
            apply(c, &item.key, account, p, includes_vat, vat_percent, source)?;
        }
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

    #[test]
    fn a_copied_product_page_is_read() {
        let page = "Integrated Dishwasher\nProduct code: LAM3412\nWas £400.00\n£310.50 ex VAT\nAdd to basket\nBase Cabinet\nCode RKC8272 £98.00";
        assert_eq!(read_text(page), vec![("LAM3412".into(), Some(31050)), ("RKC8272".into(), Some(9800))]);
        assert_eq!(vat_hint(page), "excluding");
        assert_eq!(vat_hint("£12 inc. VAT"), "including");
    }

    #[test]
    fn a_second_depot_is_kept_without_replacing_the_first() {
        let mut c = Connection::open_in_memory().expect("db");
        crate::db::migrate(&mut c, crate::db::MIGRATIONS).expect("migrate");
        let item = crate::shop::items().iter().find(|i| i.retailer == "Howdens").expect("Howdens");
        let a = import(&c, &[(item.code.clone(), Some(10_000))], "Paisley", true, 20.0, "q1").expect("a");
        assert!(a.used_for_quotes);
        let b = import(&c, &[(item.code.clone(), Some(9_000))], "Glasgow", true, 20.0, "q2").expect("b");
        assert!(!b.used_for_quotes);
        assert_eq!(crate::smartcheck::current_price(&c, &item.key), 10_000);
        assert_eq!(list(&c, crate::smartcheck::today()).expect("list").len(), 2);
        assert_eq!(use_account(&c, "Glasgow", 20.0).expect("use"), 1);
        assert_eq!(crate::smartcheck::current_price(&c, &item.key), 9_000);
        let st = crate::smartcheck::price_status(Some(&c), item, crate::smartcheck::today());
        assert_eq!(st.trade_account, "Glasgow");
        remove(&c, &item.key, "Glasgow").expect("remove");
        assert_eq!(list(&c, crate::smartcheck::today()).expect("list").len(), 1);
    }
}
