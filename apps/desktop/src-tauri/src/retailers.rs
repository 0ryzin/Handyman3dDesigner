//! Suppliers are data, not code: the four starting retailers are rows, and the owner can add
//! other retailers, manufacturers or catalogue sources without a new version of the app.

use rusqlite::{params, Connection};
use serde::Serialize;

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Retailer {
    pub name: String,
    /// Web hosts whose product links belong to this supplier, e.g. `diy.com`.
    pub hosts: Vec<String>,
    /// Other spellings of the name that are recognised on import.
    pub aliases: Vec<String>,
    /// `retailer`, `manufacturer` or `other`.
    pub kind: String,
    pub builtin: bool,
}

pub fn key(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).flat_map(|c| c.to_lowercase()).collect()
}

fn split(s: &str) -> Vec<String> {
    s.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect()
}

fn es(e: rusqlite::Error) -> String {
    e.to_string()
}

pub fn list(c: &Connection) -> Result<Vec<Retailer>, String> {
    let mut st = c
        .prepare("SELECT name, hosts, aliases, kind, builtin FROM retailers ORDER BY builtin DESC, name COLLATE NOCASE")
        .map_err(es)?;
    let rows = st
        .query_map([], |r| {
            Ok(Retailer {
                name: r.get(0)?,
                hosts: split(&r.get::<_, String>(1)?),
                aliases: split(&r.get::<_, String>(2)?),
                kind: r.get(3)?,
                builtin: r.get::<_, i64>(4)? != 0,
            })
        })
        .map_err(es)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(es)
}

/// The supplier's stored name for a name as typed or imported, if it is a known supplier.
pub fn resolve(list: &[Retailer], input: &str) -> Option<String> {
    let k = key(input);
    if k.is_empty() {
        return None;
    }
    list.iter()
        .find(|r| key(&r.name) == k || r.aliases.iter().any(|a| key(a) == k))
        .map(|r| r.name.clone())
}

/// The supplier whose host matches a link's host (`www.diy.com` matches `diy.com`).
pub fn by_host(list: &[Retailer], host: &str) -> Option<String> {
    let h = host.to_lowercase();
    list.iter()
        .find(|r| r.hosts.iter().any(|x| h == *x || h.ends_with(&format!(".{x}"))))
        .map(|r| r.name.clone())
}

pub fn host_of(url: &str) -> String {
    let u = url.trim();
    let rest = u.strip_prefix("https://").or_else(|| u.strip_prefix("http://")).unwrap_or(u);
    rest.split(['/', '?', '#']).next().unwrap_or("").rsplit('@').next().unwrap_or("").split(':').next().unwrap_or("").to_lowercase()
}

pub fn save(c: &Connection, name: &str, hosts: &str, aliases: &str, kind: &str) -> Result<Retailer, String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 60 {
        return Err("Please enter a name of up to 60 characters.".into());
    }
    if !["retailer", "manufacturer", "other"].contains(&kind) {
        return Err("Please choose retailer, manufacturer or other.".into());
    }
    let mut hs = Vec::new();
    for h in split(hosts) {
        let h = h.to_lowercase();
        let h = h.strip_prefix("https://").unwrap_or(&h).trim_start_matches("www.").trim_end_matches('/').to_string();
        if h.is_empty() || !h.contains('.') || h.contains(['/', ' ']) {
            return Err(format!("“{h}” is not a web address like diy.com."));
        }
        hs.push(h);
    }
    let existing = list(c)?;
    if let Some(r) = existing.iter().find(|r| key(&r.name) == key(name)) {
        if r.builtin {
            return Err(format!("{} is built in and can't be changed.", r.name));
        }
    }
    c.execute(
        "INSERT INTO retailers (name, hosts, aliases, kind, builtin) VALUES (?1, ?2, ?3, ?4, 0)
         ON CONFLICT(name) DO UPDATE SET hosts = ?2, aliases = ?3, kind = ?4",
        params![name, hs.join(","), split(aliases).join(","), kind],
    )
    .map_err(es)?;
    list(c)?.into_iter().find(|r| r.name.eq_ignore_ascii_case(name)).ok_or_else(|| "Could not save.".to_string())
}

pub fn delete(c: &Connection, name: &str) -> Result<(), String> {
    let all = list(c)?;
    let r = all.iter().find(|r| r.name == name).ok_or("That supplier could not be found.")?;
    if r.builtin {
        return Err(format!("{} is built in and can't be removed.", r.name));
    }
    let n: i64 = c.query_row("SELECT COUNT(*) FROM products WHERE retailer = ?1", params![name], |x| x.get(0)).map_err(es)?;
    if n > 0 {
        return Err(format!("{name} still has {n} products. Remove or move them first."));
    }
    c.execute("DELETE FROM retailers WHERE name = ?1", params![name]).map_err(es)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::test_conn;

    #[test]
    fn the_four_starting_suppliers_are_recognised_in_any_spelling() {
        let c = test_conn();
        let l = list(&c).expect("list");
        assert_eq!(l.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), vec!["B&Q", "Howdens", "IKEA", "Wickes"]);
        for (s, want) in [("b&q", "B&Q"), (" B and Q ", "B&Q"), ("BQ", "B&Q"), ("howdens", "Howdens"), ("Howdens Joinery", "Howdens"), ("Ikea", "IKEA"), ("WICKES", "Wickes")] {
            assert_eq!(resolve(&l, s).as_deref(), Some(want), "{s}");
        }
        assert_eq!(resolve(&l, "Screwfix"), None);
        assert_eq!(resolve(&l, "  "), None);
    }

    #[test]
    fn links_map_to_suppliers_by_host() {
        let c = test_conn();
        let l = list(&c).expect("list");
        assert_eq!(by_host(&l, "www.diy.com").as_deref(), Some("B&Q"));
        assert_eq!(by_host(&l, "www.ikea.com").as_deref(), Some("IKEA"));
        assert_eq!(by_host(&l, "wickes.co.uk").as_deref(), Some("Wickes"));
        assert_eq!(by_host(&l, "notdiy.com"), None);
        assert_eq!(host_of("https://User@www.DIY.com:443/p/x?y=1"), "www.diy.com");
    }

    #[test]
    fn new_suppliers_can_be_added_changed_and_removed_but_not_the_built_in_ones() {
        let c = test_conn();
        let r = save(&c, "Test Manufacturer", "https://www.example.co.uk/", "tm, test mfr", "manufacturer").expect("add");
        assert_eq!(r.hosts, vec!["example.co.uk"]);
        assert!(!r.builtin);
        let l = list(&c).expect("l");
        assert_eq!(resolve(&l, "TM").as_deref(), Some("Test Manufacturer"));
        assert_eq!(by_host(&l, "shop.example.co.uk").as_deref(), Some("Test Manufacturer"));
        assert!(save(&c, "IKEA", "x.com", "", "retailer").is_err());
        assert!(save(&c, "Bad", "no spaces here", "", "retailer").is_err());
        assert!(save(&c, "Bad", "", "", "shop").is_err());
        assert!(delete(&c, "IKEA").is_err());
        delete(&c, "Test Manufacturer").expect("delete");
        assert_eq!(list(&c).expect("l").len(), 4);
    }
}
