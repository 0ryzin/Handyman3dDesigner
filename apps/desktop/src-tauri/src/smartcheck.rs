//! Smart Check: keeps each product's price and availability current, quietly.
//!
//! Every built-in product records when it was last checked against the retailer's own page
//! (`checkedOn`), and each retailer has a refresh interval and a way of being checked
//! (`retailer_check_policy`):
//! - retailers whose product pages can be read by a program (IKEA) are checked in the background
//!   after start-up, overdue products first, a few at a time, never holding up the app;
//! - B&Q and Wickes refuse programs, so a product is checked by opening it in the Shop window;
//! - Howdens trade prices come from the user's own quote or price list (`tradeprices`).
//!
//! Each check is kept in `product_checks` with how it went. A failed check or an empty answer never
//! replaces a price; a price that changed is recorded with the one before it.

use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RetailerChecks {
    pub retailer: String,
    pub products: usize,
    /// Products with a price from the retailer (Howdens: none, trade prices aren't public).
    pub priced: usize,
    /// Checked within the retailer's refresh interval.
    pub current: usize,
    /// Not checked within it (or never): what Smart Check would look at first.
    pub due: usize,
    pub refresh_days: i64,
    pub oldest_check: String,
    pub newest_check: String,
    pub automatic: bool,
    pub note: String,
}

/// Days from 1970-01-01 for a "YYYY-MM-DD" date (None if it isn't one).
pub fn day_number(date: &str) -> Option<i64> {
    let mut it = date.get(..10)?.split('-').map(|x| x.parse::<i64>().ok());
    let (y, m, d) = (it.next()??, it.next()??, it.next()??);
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    // Days from civil (Howard Hinnant's algorithm).
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146097 + doe - 719468)
}

pub fn today() -> i64 {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    secs / 86_400
}

/// (refresh days, automatic, note) for each retailer from the database, with defaults.
pub fn policies(c: Option<&Connection>) -> Vec<(String, i64, bool, String)> {
    let mut out = Vec::new();
    if let Some(c) = c {
        if let Ok(mut st) = c.prepare("SELECT retailer, refresh_days, automatic, note FROM retailer_check_policy") {
            if let Ok(rows) = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)? != 0, r.get::<_, String>(3)?))) {
                out.extend(rows.flatten());
            }
        }
    }
    out
}

pub fn status(c: Option<&Connection>, today: i64) -> Vec<RetailerChecks> {
    let mut out = status_from_items(c, today);
    // Checks made since the catalogue was written (background, Shop window, imports) count too.
    if let Some(c) = c {
        for r in &mut out {
            let mut current = 0;
            let mut due = 0;
            let mut newest = r.newest_check.clone();
            for i in crate::shop::items().iter().filter(|i| i.retailer == r.retailer) {
                let last = last_ok_check(c, &i.key).unwrap_or_default();
                let best = if last > i.checked_on { last } else { i.checked_on.clone() };
                if best > newest {
                    newest = best.clone();
                }
                match day_number(&best) {
                    Some(d) if today - d <= r.refresh_days => current += 1,
                    _ => due += 1,
                }
            }
            r.current = current;
            r.due = due;
            r.newest_check = newest;
            if r.retailer == "Howdens" {
                r.priced = c
                    .query_row("SELECT COUNT(DISTINCT product_key) FROM trade_prices WHERE retailer = 'Howdens'", [], |x| x.get::<_, i64>(0))
                    .unwrap_or(0) as usize;
            }
        }
    }
    out
}

fn status_from_items(c: Option<&Connection>, today: i64) -> Vec<RetailerChecks> {
    let pol = policies(c);
    let mut out: Vec<RetailerChecks> = Vec::new();
    for i in crate::shop::items() {
        let idx = match out.iter().position(|r| r.retailer == i.retailer) {
            Some(x) => x,
            None => {
                let (days, auto, note) = pol
                    .iter()
                    .find(|p| p.0 == i.retailer)
                    .map(|p| (p.1, p.2, p.3.clone()))
                    .unwrap_or((30, false, String::new()));
                out.push(RetailerChecks {
                    retailer: i.retailer.clone(),
                    products: 0,
                    priced: 0,
                    current: 0,
                    due: 0,
                    refresh_days: days,
                    oldest_check: String::new(),
                    newest_check: String::new(),
                    automatic: auto,
                    note,
                });
                out.len() - 1
            }
        };
        let r = &mut out[idx];
        r.products += 1;
        if i.price_pence > 0 {
            r.priced += 1;
        }
        match day_number(&i.checked_on) {
            Some(d) if today - d <= r.refresh_days => r.current += 1,
            _ => r.due += 1,
        }
        if !i.checked_on.is_empty() {
            if r.oldest_check.is_empty() || i.checked_on < r.oldest_check {
                r.oldest_check = i.checked_on.clone();
            }
            if i.checked_on > r.newest_check {
                r.newest_check = i.checked_on.clone();
            }
        }
    }
    out.sort_by(|a, b| a.retailer.cmp(&b.retailer));
    out
}

/// Date ("YYYY-MM-DD") of the last successful check of a product, if any.
pub fn last_ok_check(c: &Connection, key: &str) -> Option<String> {
    c.query_row(
        "SELECT substr(checked_at, 1, 10) FROM product_checks WHERE product_key = ?1 AND status IN ('ok', 'changed', 'unavailable') ORDER BY checked_at DESC LIMIT 1",
        params![key],
        |r| r.get::<_, String>(0),
    )
    .optional()
    .ok()
    .flatten()
}

/// One check of one product, as kept and shown.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CheckRow {
    pub product_key: String,
    pub retailer: String,
    pub checked_at: String,
    /// "ok", "changed" (a new price), "unavailable", "missing" (the page has gone), "failed" or
    /// "manual" (check by hand).
    pub status: String,
    pub price_pence: Option<i64>,
    pub previous_price_pence: Option<i64>,
    pub availability: String,
    pub source: String,
    pub method: String,
    pub message: String,
}

pub fn now_iso() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    let day = secs.div_euclid(86_400);
    let t = secs.rem_euclid(86_400);
    format!("{}T{:02}:{:02}:{:02}Z", crate::util::excel_serial_to_iso(day as f64 + 25_569.0), t / 3600, (t / 60) % 60, t % 60)
}

/// The price shown for a product now: the latest one read from the retailer, else the catalogue's.
pub fn current_price(c: &Connection, key: &str) -> i64 {
    let read: Option<i64> = c
        .query_row("SELECT price_pence FROM shop_refresh WHERE key = ?1 AND price_pence > 0", params![key], |r| r.get(0))
        .optional()
        .ok()
        .flatten();
    read.unwrap_or_else(|| crate::shop::items().iter().find(|i| i.key == key).map(|i| i.price_pence).unwrap_or(0))
}

/// Turns a page read into a check: what happened, compared with the price before.
pub fn outcome(key: &str, retailer: &str, read: &crate::shop::PageRead, before: i64, method: &str, source: &str) -> CheckRow {
    let unavailable = {
        let a = read.availability.to_lowercase();
        a.contains("discontinued") || a.contains("outofstock") || a.contains("out of stock") || a.contains("soldout")
    };
    let (status, message) = if read.price_pence > 0 && before > 0 && read.price_pence != before {
        ("changed", format!("The price changed from £{:.2} to £{:.2}.", before as f64 / 100.0, read.price_pence as f64 / 100.0))
    } else if read.price_pence > 0 {
        ("ok", "The price is the same.".to_string())
    } else if unavailable {
        ("unavailable", "The retailer shows this product as unavailable.".to_string())
    } else if read.problem.contains("isn't there") {
        ("missing", "The product's page has gone: the retailer may have withdrawn it. The price shown hasn't been changed.".to_string())
    } else {
        (
            "failed",
            if read.problem.is_empty() { "No price could be read from the page; the price shown hasn't been changed.".to_string() } else { format!("{} The price shown hasn't been changed.", read.problem) },
        )
    };
    CheckRow {
        product_key: key.into(),
        retailer: retailer.into(),
        checked_at: now_iso(),
        status: status.into(),
        price_pence: (read.price_pence > 0).then_some(read.price_pence),
        previous_price_pence: (before > 0).then_some(before),
        availability: read.availability.clone(),
        source: source.into(),
        method: method.into(),
        message,
    }
}

pub fn record(c: &Connection, row: &CheckRow) -> Result<(), String> {
    c.execute(
        "INSERT INTO product_checks (product_key, retailer, checked_at, price_pence, availability, source, method, status, message, previous_price_pence)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            row.product_key,
            row.retailer,
            row.checked_at,
            row.price_pence,
            row.availability,
            row.source,
            row.method,
            row.status,
            row.message,
            row.previous_price_pence
        ],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn history(c: &Connection, key: &str) -> Result<Vec<CheckRow>, String> {
    let mut st = c
        .prepare(
            "SELECT product_key, retailer, checked_at, status, price_pence, previous_price_pence, availability, source, method, message
             FROM product_checks WHERE product_key = ?1 ORDER BY checked_at DESC LIMIT 20",
        )
        .map_err(|e| e.to_string())?;
    let rows = st
        .query_map(params![key], |r| {
            Ok(CheckRow {
                product_key: r.get(0)?,
                retailer: r.get(1)?,
                checked_at: r.get(2)?,
                status: r.get(3)?,
                price_pence: r.get(4)?,
                previous_price_pence: r.get(5)?,
                availability: r.get(6)?,
                source: r.get(7)?,
                method: r.get(8)?,
                message: r.get(9)?,
            })
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

/// Whether the app may read this retailer's product pages by itself.
pub fn automatic(c: &Connection, retailer: &str) -> bool {
    c.query_row("SELECT automatic FROM retailer_check_policy WHERE retailer = ?1", params![retailer], |r| r.get::<_, i64>(0))
        .map(|v| v != 0)
        .unwrap_or(false)
}

/// Products due a check that the app can check by itself: never checked first, then the oldest.
/// Products whose check failed in the last six hours wait (a temporary failure is retried later,
/// not again and again).
pub fn due_automatic(c: &Connection, today: i64, limit: usize) -> Vec<String> {
    let pol = policies(Some(c));
    let mut due: Vec<(String, String)> = Vec::new();
    let six_hours_ago = {
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0) - 6 * 3600;
        let day = secs.div_euclid(86_400);
        let t = secs.rem_euclid(86_400);
        format!("{}T{:02}:{:02}:{:02}Z", crate::util::excel_serial_to_iso(day as f64 + 25_569.0), t / 3600, (t / 60) % 60, t % 60)
    };
    for i in crate::shop::items() {
        let Some(p) = pol.iter().find(|p| p.0 == i.retailer) else { continue };
        if !p.2 {
            continue;
        }
        let last = last_ok_check(c, &i.key).unwrap_or_default();
        let best = if last > i.checked_on { last } else { i.checked_on.clone() };
        let overdue = day_number(&best).is_none_or(|d| today - d > p.1);
        if !overdue {
            continue;
        }
        let failed_recently: bool = c
            .query_row(
                "SELECT COUNT(*) FROM product_checks WHERE product_key = ?1 AND status = 'failed' AND checked_at > ?2",
                params![i.key, six_hours_ago],
                |r| r.get::<_, i64>(0),
            )
            .map(|n| n > 0)
            .unwrap_or(false);
        if !failed_recently {
            due.push((best, i.key.clone()));
        }
    }
    due.sort();
    due.into_iter().take(limit).map(|d| d.1).collect()
}

/// Products of one retailer not checked within its interval (for the overdue list).
#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Overdue {
    pub key: String,
    pub name: String,
    pub code: String,
    pub retailer: String,
    pub last_checked: String,
    pub url: String,
    pub automatic: bool,
}

pub fn overdue(c: &Connection, retailer: &str, today: i64) -> Vec<Overdue> {
    let pol = policies(Some(c));
    let (days, auto) = pol.iter().find(|p| p.0 == retailer).map(|p| (p.1, p.2)).unwrap_or((30, false));
    let mut out: Vec<Overdue> = crate::shop::items()
        .iter()
        .filter(|i| i.retailer == retailer)
        .filter_map(|i| {
            let last = last_ok_check(c, &i.key).unwrap_or_default();
            let best = if last > i.checked_on { last } else { i.checked_on.clone() };
            let overdue = day_number(&best).is_none_or(|d| today - d > days);
            overdue.then(|| Overdue { key: i.key.clone(), name: i.name.clone(), code: i.code.clone(), retailer: i.retailer.clone(), last_checked: best, url: i.url.clone(), automatic: auto })
        })
        .collect();
    out.sort_by(|a, b| a.last_checked.cmp(&b.last_checked));
    out
}

/// How a product's price stands, shown with it: "confirmed" (checked within the retailer's
/// interval), "outdated" (older), or "unconfirmed" (no price, or never checked).
#[derive(Serialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct PriceStatus {
    pub status: String,
    pub checked_on: String,
    pub source: String,
    /// "including VAT", "excluding VAT" or "" when not known.
    pub vat: String,
    pub trade_account: String,
}

pub fn price_status(c: Option<&Connection>, i: &crate::shop::ShopItem, today: i64) -> PriceStatus {
    let days = policies(c).iter().find(|p| p.0 == i.retailer).map(|p| p.1).unwrap_or(30);
    if let Some(c) = c {
        if let Ok(Some((price, vat, at, account, source))) = c
            .query_row(
                "SELECT price_pence, includes_vat, checked_at, account, source FROM trade_prices WHERE product_key = ?1
                 ORDER BY (account = ?2) DESC, checked_at DESC LIMIT 1",
                params![i.key, crate::tradeprices::chosen_account(c)],
                |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?, r.get::<_, String>(4)?)),
            )
            .optional()
        {
            let fresh = day_number(&at).is_some_and(|d| today - d <= days);
            return PriceStatus {
                status: if price > 0 && fresh { "confirmed" } else { "outdated" }.into(),
                checked_on: at.chars().take(10).collect(),
                source,
                vat: if vat != 0 { "including VAT" } else { "excluding VAT" }.into(),
                trade_account: account,
            };
        }
    }
    let last = c.and_then(|c| last_ok_check(c, &i.key)).unwrap_or_default();
    let best = if last > i.checked_on { last.clone() } else { i.checked_on.clone() };
    let priced = c.map(|c| current_price(c, &i.key)).unwrap_or(i.price_pence) > 0;
    let price_sure = i.spec.status.get("price").is_some_and(|s| s == "verified") || !last.is_empty();
    let status = if !priced {
        "unconfirmed"
    } else if day_number(&best).is_some_and(|d| today - d <= days) && price_sure {
        "confirmed"
    } else {
        "outdated"
    };
    PriceStatus {
        status: status.into(),
        checked_on: best,
        source: if !last.is_empty() { format!("{}'s product page (Smart Check)", i.retailer) } else { format!("{}'s product page", i.retailer) },
        vat: match i.retailer.as_str() {
            "B&Q" | "Wickes" | "IKEA" => "including VAT".into(),
            _ => String::new(),
        },
        trade_account: String::new(),
    }
}

/// A price the user checked on the retailer's website themselves, recorded like any other check
/// (with the price before it), and used from now on.
pub fn manual_check(c: &Connection, key: &str, retailer: &str, price_pence: i64) -> Result<CheckRow, String> {
    if price_pence <= 0 {
        return Err("Please type the price shown on the website, like 129.00.".into());
    }
    let before = current_price(c, key);
    let read = crate::shop::PageRead { price_pence, ..Default::default() };
    let mut row = outcome(key, retailer, &read, before, "by hand", &format!("Checked by you on {retailer}'s website"));
    if row.status == "ok" {
        row.message = "You checked the price: it's the same.".into();
    }
    record(c, &row)?;
    crate::shop::record(c, key, &read)?;
    Ok(row)
}

pub fn set_state(c: &Connection, key: &str, value: &str) {
    let _ = c.execute(
        "INSERT INTO smartcheck_state (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value],
    );
}

pub fn get_state(c: &Connection, key: &str) -> String {
    c.query_row("SELECT value FROM smartcheck_state WHERE key = ?1", params![key], |r| r.get(0)).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_and_due_checks() {
        assert_eq!(day_number("1970-01-01"), Some(0));
        assert_eq!(day_number("2026-12-18").zip(day_number("2026-12-11")).map(|(a, b)| a - b), Some(7));
        assert_eq!(day_number("not a date"), None);
        let at = day_number("2026-12-18").expect("date");
        let s = status(None, at);
        assert!(s.iter().any(|r| r.retailer == "Howdens" && r.priced == 0), "Howdens trade prices are never recorded");
        for r in &s {
            assert_eq!(r.current + r.due, r.products);
            assert!(!r.automatic, "nothing checks automatically yet");
        }
        // Two years later everything is due.
        assert!(status(None, at + 730).iter().all(|r| r.current == 0));
    }

    fn db() -> Connection {
        let mut c = Connection::open_in_memory().expect("db");
        crate::db::migrate(&mut c, crate::db::MIGRATIONS).expect("migrate");
        c
    }

    #[test]
    fn a_failed_check_never_replaces_a_price_and_a_change_is_recorded() {
        let c = db();
        let i = crate::shop::items().iter().find(|i| i.retailer == "IKEA" && i.price_pence > 0).expect("an IKEA product");
        let before = current_price(&c, &i.key);
        // A refusal: failed, nothing changes.
        let read = crate::shop::PageRead { problem: "refused".into(), ..Default::default() };
        let row = outcome(&i.key, "IKEA", &read, before, "background", "test");
        assert_eq!(row.status, "failed");
        record(&c, &row).expect("record");
        crate::shop::record(&c, &i.key, &read).expect("shop record");
        assert_eq!(current_price(&c, &i.key), before);
        // A new price: changed, kept, and the old one remembered.
        let read = crate::shop::PageRead { price_pence: before + 500, ..Default::default() };
        let row = outcome(&i.key, "IKEA", &read, before, "background", "test");
        assert_eq!((row.status.as_str(), row.previous_price_pence), ("changed", Some(before)));
        record(&c, &row).expect("record");
        crate::shop::record(&c, &i.key, &read).expect("shop record");
        assert_eq!(current_price(&c, &i.key), before + 500);
        let h = history(&c, &i.key).expect("history");
        assert_eq!(h.len(), 2);
        assert_eq!(h[0].status, "changed");
        // Checked today, so it's no longer due, and its price is confirmed.
        let today = super::today();
        assert!(!due_automatic(&c, today, 10_000).contains(&i.key));
        assert_eq!(price_status(Some(&c), i, today).status, "confirmed");
    }

    #[test]
    fn only_retailers_that_allow_it_are_checked_automatically() {
        let c = db();
        assert!(automatic(&c, "IKEA"));
        for r in ["B&Q", "Wickes", "Howdens"] {
            assert!(!automatic(&c, r), "{r}");
        }
        let far = super::today() + 3650;
        let due = due_automatic(&c, far, 10_000);
        assert!(!due.is_empty());
        assert!(due.iter().all(|k| crate::shop::items().iter().any(|i| &i.key == k && i.retailer == "IKEA")));
        // Howdens products without a trade price are unconfirmed.
        let h = crate::shop::items().iter().find(|i| i.retailer == "Howdens").expect("Howdens");
        assert_eq!(price_status(Some(&c), h, super::today()).status, "unconfirmed");
    }
}
