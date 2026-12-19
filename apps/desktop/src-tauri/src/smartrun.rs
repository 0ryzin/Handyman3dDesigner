//! Smart Check's automatic run: starts quietly after the app opens and checks every product due a
//! check from a retailer whose pages the app may read (IKEA). It never makes start-up wait, pauses
//! and resumes when the connection drops, stops if the retailer refuses, and keeps a short status
//! for the indicator in the app. Price changes and products that need attention (withdrawn or
//! unavailable) are kept until the user has reviewed them.
//!
//! Which retailers can be checked automatically is stated plainly (`support`): B&Q and Wickes
//! refuse programs and offer no price service; Howdens offers no approved connection and its terms
//! don't allow its site to be read by programs. Their prices come from the user ("I checked this
//! price") or, for Howdens, from the user's own quote or price list.

use rusqlite::{params, Connection};
use serde::Serialize;
use std::sync::Mutex;

#[derive(Serialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct RunStatus {
    /// "waiting" (not started yet), "checking", "complete", "offline", "refused"
    pub state: String,
    pub checked: usize,
    pub total: usize,
    /// Price changes not yet reviewed (from any run).
    pub changes: i64,
    /// Products needing attention (withdrawn or unavailable) not yet reviewed.
    pub attention: i64,
    /// One line for the indicator.
    pub message: String,
    pub finished_at: String,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Support {
    pub retailer: String,
    pub automatic: bool,
    /// How its prices are kept current, in plain words.
    pub how: String,
}

/// How each retailer's prices are checked.
pub fn support() -> Vec<Support> {
    vec![
        Support { retailer: "IKEA".into(), automatic: true, how: "Checked automatically in the background each time the app opens.".into() },
        Support { retailer: "B&Q".into(), automatic: false, how: "B&Q's website doesn't let programs read it and offers no price service, so prices are checked by you (\"I checked this price\").".into() },
        Support { retailer: "Wickes".into(), automatic: false, how: "Wickes's website doesn't let programs read it and offers no price service, so prices are checked by you (\"I checked this price\").".into() },
        Support { retailer: "Howdens".into(), automatic: false, how: "Howdens has no approved connection for other apps, so trade prices come from your own quote or price list.".into() },
    ]
}

static STATUS: Mutex<Option<RunStatus>> = Mutex::new(None);

pub fn status(c: Option<&Connection>) -> RunStatus {
    let mut s = STATUS.lock().ok().and_then(|g| g.clone()).unwrap_or(RunStatus { state: "waiting".into(), message: "Price checks start shortly.".into(), ..Default::default() });
    if let Some(c) = c {
        let (ch, at) = unreviewed(c);
        s.changes = ch;
        s.attention = at;
        if matches!(s.state.as_str(), "complete" | "waiting") {
            s.message = summary(&s);
        }
    }
    s
}

fn summary(s: &RunStatus) -> String {
    if s.attention > 0 && s.changes > 0 {
        format!("{} price{} changed · {} product{} attention", s.changes, if s.changes == 1 { "" } else { "s" }, s.attention, if s.attention == 1 { " needs" } else { "s need" })
    } else if s.changes > 0 {
        format!("Some prices have changed ({})", s.changes)
    } else if s.attention > 0 {
        format!("Some products need attention ({})", s.attention)
    } else if s.state == "complete" {
        "Price checking complete".into()
    } else {
        s.message.clone()
    }
}

/// Marks a run as starting (so a second one isn't started meanwhile).
pub fn begin() {
    set(&RunStatus { state: "checking".into(), message: "Checking prices…".into(), ..Default::default() });
}

fn set(s: &RunStatus) {
    if let Ok(mut g) = STATUS.lock() {
        *g = Some(s.clone());
    }
}

/// Unreviewed price changes, and unreviewed products needing attention.
pub fn unreviewed(c: &Connection) -> (i64, i64) {
    let n = |sql: &str| c.query_row(sql, [], |r| r.get::<_, i64>(0)).unwrap_or(0);
    (
        n("SELECT COUNT(DISTINCT product_key) FROM product_checks WHERE status = 'changed' AND reviewed = 0"),
        n("SELECT COUNT(DISTINCT product_key) FROM product_checks WHERE status IN ('missing', 'unavailable') AND reviewed = 0"),
    )
}

/// What a page read means for the run: carry on, the connection is down, or the site refused.
#[derive(Debug, PartialEq)]
pub enum Net {
    Ok,
    Offline,
    Refused,
}

pub fn classify(r: &crate::shop::PageRead) -> Net {
    if r.price_pence > 0 || r.problem.is_empty() {
        Net::Ok
    } else if r.problem.contains("couldn't be reached") {
        Net::Offline
    } else if r.problem.contains("didn't let the app read") {
        Net::Refused
    } else {
        Net::Ok
    }
}

/// Checks `due` products one at a time with `read`, recording each result. `pause` is called
/// between products (and while offline) so the caller decides the pace; it returns false to stop.
/// When offline, the same product is tried again (up to `retries` times) so the run resumes
/// where it stopped once the connection is back.
pub fn run(
    db: &Mutex<Result<Connection, String>>,
    due: Vec<String>,
    read: &dyn Fn(&str) -> crate::shop::PageRead,
    pause: &dyn Fn(bool) -> bool,
    retries: usize,
    notify: &dyn Fn(&RunStatus),
) -> RunStatus {
    let mut s = RunStatus { state: "checking".into(), total: due.len(), message: "Checking prices…".into(), ..Default::default() };
    set(&s);
    notify(&s);
    let mut i = 0;
    let mut offline_tries = 0;
    while i < due.len() {
        let key = &due[i];
        let Some(item) = crate::shop::items().iter().find(|x| &x.key == key) else {
            i += 1;
            continue;
        };
        let r = read(key);
        match classify(&r) {
            Net::Offline => {
                offline_tries += 1;
                s.state = "offline".into();
                s.message = "Unable to check prices — connection unavailable".into();
                set(&s);
                notify(&s);
                if offline_tries > retries || !pause(true) {
                    s.finished_at = crate::smartcheck::now_iso();
                    set(&s);
                    notify(&s);
                    return s;
                }
                continue;
            }
            Net::Refused => {
                s.state = "refused".into();
                s.message = format!("{} stopped the price checks; they'll try again next time", item.retailer);
                s.finished_at = crate::smartcheck::now_iso();
                set(&s);
                notify(&s);
                return s;
            }
            Net::Ok => {}
        }
        offline_tries = 0;
        if let Ok(g) = db.lock() {
            if let Ok(c) = g.as_ref() {
                let before = crate::smartcheck::current_price(c, key);
                let row = crate::smartcheck::outcome(key, &item.retailer, &r, before, "background", &format!("{}'s product page", item.retailer));
                let _ = crate::smartcheck::record(c, &row);
                // A failed or unreadable check never replaces a price (`shop::record` keeps the
                // old one when the read has none).
                let _ = crate::shop::record(c, key, &r);
                let (ch, at) = unreviewed(c);
                s.changes = ch;
                s.attention = at;
                crate::smartcheck::set_state(c, "lastRun", &format!("{} · {} of {} checked", crate::smartcheck::now_iso(), i + 1, due.len()));
            }
        }
        i += 1;
        s.checked = i;
        s.state = "checking".into();
        s.message = format!("Checking prices… {} of {}", i, due.len());
        set(&s);
        notify(&s);
        if i < due.len() && !pause(false) {
            break;
        }
    }
    s.state = "complete".into();
    s.finished_at = crate::smartcheck::now_iso();
    s.message = summary(&s);
    set(&s);
    notify(&s);
    s
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Change {
    pub product_key: String,
    pub name: String,
    pub retailer: String,
    pub code: String,
    /// "changed", "missing" or "unavailable"
    pub status: String,
    pub previous_pence: Option<i64>,
    pub new_pence: Option<i64>,
    pub checked_at: String,
    pub message: String,
    /// Howdens: the account or depot; VAT as the price is shown.
    pub account: String,
    pub vat: String,
}

/// Price changes and products needing attention that haven't been reviewed, newest first.
pub fn changes(c: &Connection) -> Result<Vec<Change>, String> {
    let mut st = c
        .prepare(
            "SELECT product_key, retailer, status, previous_price_pence, price_pence, checked_at, message FROM product_checks
             WHERE status IN ('changed', 'missing', 'unavailable') AND reviewed = 0 ORDER BY checked_at DESC",
        )
        .map_err(|e| e.to_string())?;
    let rows: Vec<(String, String, String, Option<i64>, Option<i64>, String, String)> = st
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?)))
        .map_err(|e| e.to_string())?
        .filter_map(Result::ok)
        .collect();
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for (key, retailer, status, prev, new, at, message) in rows {
        if !seen.insert(key.clone()) {
            continue;
        }
        let item = crate::shop::items().iter().find(|i| i.key == key);
        let ps = item.map(|i| crate::smartcheck::price_status(Some(c), i, crate::smartcheck::today()));
        out.push(Change {
            name: item.map(|i| i.name.clone()).unwrap_or_default(),
            code: item.map(|i| i.code.clone()).unwrap_or_default(),
            account: ps.as_ref().map(|p| p.trade_account.clone()).unwrap_or_default(),
            vat: ps.as_ref().map(|p| p.vat.clone()).unwrap_or_default(),
            product_key: key,
            retailer,
            status,
            previous_pence: prev,
            new_pence: new,
            checked_at: at,
            message,
        });
    }
    Ok(out)
}

/// Marks changes as reviewed: one product's, or all when `key` is empty.
pub fn mark_reviewed(c: &Connection, key: &str) -> Result<(), String> {
    if key.is_empty() {
        c.execute("UPDATE product_checks SET reviewed = 1 WHERE reviewed = 0", [])
    } else {
        c.execute("UPDATE product_checks SET reviewed = 1 WHERE reviewed = 0 AND product_key = ?1", params![key])
    }
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shop::PageRead;
    use std::cell::Cell;

    fn db() -> Mutex<Result<Connection, String>> {
        let mut c = Connection::open_in_memory().expect("db");
        crate::db::migrate(&mut c, crate::db::MIGRATIONS).expect("migrate");
        Mutex::new(Ok(c))
    }

    fn ikea(n: usize) -> Vec<String> {
        crate::shop::items().iter().filter(|i| i.retailer == "IKEA" && i.price_pence > 0).take(n).map(|i| i.key.clone()).collect()
    }

    #[test]
    fn a_dropped_connection_pauses_the_run_and_it_resumes_where_it_stopped() {
        let d = db();
        let keys = ikea(3);
        let calls = Cell::new(0);
        let read = |k: &str| {
            calls.set(calls.get() + 1);
            // The second product's first two reads fail: the connection is down.
            if k == keys[1] && calls.get() <= 3 {
                return PageRead { problem: "The page couldn't be reached. Check the internet connection and try again.".into(), ..Default::default() };
            }
            let i = crate::shop::items().iter().find(|i| i.key == k).expect("item");
            PageRead { price_pence: i.price_pence, ..Default::default() }
        };
        let s = run(&d, keys.clone(), &read, &|_| true, 5, &|_| {});
        assert_eq!((s.state.as_str(), s.checked), ("complete", 3));
        let g = d.lock().expect("lock");
        let c = g.as_ref().expect("c");
        for k in &keys {
            assert!(crate::smartcheck::last_ok_check(c, k).is_some(), "{k} checked");
        }
    }

    #[test]
    fn offline_for_too_long_stops_without_changing_any_price() {
        let d = db();
        let keys = ikea(2);
        let before: Vec<i64> = { let g = d.lock().expect("l"); let c = g.as_ref().expect("c"); keys.iter().map(|k| crate::smartcheck::current_price(c, k)).collect() };
        let read = |_: &str| PageRead { problem: "The page couldn't be reached. Check the internet connection and try again.".into(), ..Default::default() };
        let s = run(&d, keys.clone(), &read, &|_| true, 2, &|_| {});
        assert_eq!(s.state, "offline");
        assert!(s.message.contains("connection unavailable"));
        let g = d.lock().expect("l");
        let c = g.as_ref().expect("c");
        let after: Vec<i64> = keys.iter().map(|k| crate::smartcheck::current_price(c, k)).collect();
        assert_eq!(before, after);
    }

    #[test]
    fn changes_and_withdrawn_products_are_listed_until_reviewed_and_a_refusal_stops_the_run() {
        let d = db();
        let keys = ikea(3);
        let read = |k: &str| {
            let i = crate::shop::items().iter().find(|i| i.key == k).expect("item");
            if k == keys[0] {
                PageRead { price_pence: i.price_pence + 500, ..Default::default() }
            } else if k == keys[1] {
                PageRead { problem: "IKEA's website said the page isn't there (it may be withdrawn, or the site may be refusing programs).".into(), ..Default::default() }
            } else {
                PageRead { problem: "IKEA's website didn't let the app read this page (it refuses programs that aren't web browsers).".into(), ..Default::default() }
            }
        };
        let s = run(&d, keys.clone(), &read, &|_| true, 2, &|_| {});
        assert_eq!(s.state, "refused");
        assert_eq!((s.changes, s.attention), (1, 1));
        let g = d.lock().expect("l");
        let c = g.as_ref().expect("c");
        let list = changes(c).expect("changes");
        let ch = list.iter().find(|x| x.status == "changed").expect("a change");
        assert_eq!(ch.new_pence, Some(ch.previous_pence.expect("previous") + 500));
        assert_eq!(ch.vat, "including VAT");
        // The withdrawn product keeps its price.
        let i1 = crate::shop::items().iter().find(|i| i.key == keys[1]).expect("i");
        assert_eq!(crate::smartcheck::current_price(c, &keys[1]), i1.price_pence);
        mark_reviewed(c, "").expect("review");
        assert_eq!(unreviewed(c), (0, 0));
    }

    #[test]
    fn only_ikea_is_claimed_to_be_automatic() {
        let s = support();
        assert_eq!(s.iter().filter(|x| x.automatic).map(|x| x.retailer.as_str()).collect::<Vec<_>>(), vec!["IKEA"]);
    }
}
