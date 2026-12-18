//! Ground work for Smart Check (a later version): how current each retailer's product details are.
//!
//! Every catalogue product records when it was last checked against the retailer's own page
//! (`checkedOn`), and each retailer has a refresh interval (`retailer_check_policy`). This module
//! only reports which products are due a check; it never contacts a retailer, so it can't slow
//! the app's start. When Smart Check comes it will run in the background, retailer by retailer,
//! within these intervals, and record each check in `product_checks`.

use rusqlite::Connection;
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
fn policies(c: Option<&Connection>) -> Vec<(String, i64, bool, String)> {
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
}
