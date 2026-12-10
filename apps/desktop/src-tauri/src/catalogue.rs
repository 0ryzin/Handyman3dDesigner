//! Product catalogue stored in SQLite. Development builds ship a small SAMPLE
//! catalogue (illustrative names, sizes and prices, not real retailer data).

use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};

const SEED: &str = include_str!("../data/catalogue_seed.json");

#[derive(Deserialize)]
struct SeedFile {
    products: Vec<Seed>,
}

#[derive(Deserialize)]
pub struct Seed {
    pub retailer: String,
    pub category: String,
    pub name: String,
    pub code: String,
    pub width_mm: i64,
    pub height_mm: i64,
    pub depth_mm: i64,
    pub price_pence: i64,
    pub room_types: Vec<String>,
    #[serde(default)]
    pub description: String,
}

#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Product {
    pub id: i64,
    pub retailer: String,
    pub category: String,
    pub name: String,
    pub code: String,
    pub width_mm: i64,
    pub height_mm: i64,
    pub depth_mm: i64,
    pub price_pence: i64,
    pub price_date: String,
    pub source: String,
    pub description: String,
    pub room_types: Vec<String>,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Facet {
    pub retailer: String,
    pub category: String,
    pub count: i64,
}

pub fn parse_seed() -> Result<Vec<Seed>, String> {
    serde_json::from_str::<SeedFile>(SEED)
        .map(|f| f.products)
        .map_err(|e| format!("sample catalogue is invalid: {e}"))
}

/// Loads the sample catalogue the first time the app runs. Returns how many rows were added.
pub fn seed_if_empty(c: &Connection) -> Result<usize, String> {
    let n: i64 = c
        .query_row("SELECT COUNT(*) FROM products", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    if n > 0 {
        return Ok(0);
    }
    let seeds = parse_seed()?;
    for s in &seeds {
        c.execute(
            "INSERT INTO products (retailer, category, name, code, width_mm, height_mm, depth_mm, price_pence, price_date, source, description, room_types)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,'2026-12-09','sample',?9,?10)",
            params![
                s.retailer, s.category, s.name, s.code, s.width_mm, s.height_mm, s.depth_mm,
                s.price_pence, s.description, s.room_types.join(",")
            ],
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(seeds.len())
}

pub fn facets(c: &Connection) -> Result<Vec<Facet>, String> {
    let mut st = c
        .prepare("SELECT retailer, category, COUNT(*) FROM products GROUP BY retailer, category ORDER BY retailer, category")
        .map_err(|e| e.to_string())?;
    let rows = st
        .query_map([], |r| {
            Ok(Facet {
                retailer: r.get(0)?,
                category: r.get(1)?,
                count: r.get(2)?,
            })
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())
}

pub fn list_products(
    c: &Connection,
    retailer: &str,
    category: Option<&str>,
    query: &str,
) -> Result<Vec<Product>, String> {
    let like = format!("%{}%", query.trim());
    let mut st = c
        .prepare(
            "SELECT id, retailer, category, name, code, width_mm, height_mm, depth_mm, price_pence, price_date, source, description, room_types
             FROM products
             WHERE retailer = ?1 AND (?2 IS NULL OR category = ?2)
               AND (name LIKE ?3 OR code LIKE ?3 OR description LIKE ?3 OR category LIKE ?3)
             ORDER BY category, name",
        )
        .map_err(|e| e.to_string())?;
    let rows = st
        .query_map(params![retailer, category, like], |r| {
            let rooms: String = r.get(12)?;
            Ok(Product {
                id: r.get(0)?,
                retailer: r.get(1)?,
                category: r.get(2)?,
                name: r.get(3)?,
                code: r.get(4)?,
                width_mm: r.get(5)?,
                height_mm: r.get(6)?,
                depth_mm: r.get(7)?,
                price_pence: r.get(8)?,
                price_date: r.get(9)?,
                source: r.get(10)?,
                description: r.get(11)?,
                room_types: rooms
                    .split(',')
                    .filter(|s| !s.is_empty())
                    .map(String::from)
                    .collect(),
            })
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seeded() -> Connection {
        let mut c = Connection::open_in_memory().expect("open");
        crate::db::init(&mut c).expect("init");
        seed_if_empty(&c).expect("seed");
        c
    }

    #[test]
    fn seed_is_valid_and_covers_four_retailers() {
        let seeds = parse_seed().expect("parse");
        assert_eq!(seeds.len(), 40);
        for r in ["B&Q", "Howdens", "IKEA", "Wickes"] {
            let n = seeds.iter().filter(|s| s.retailer == r).count();
            assert_eq!(n, 10, "{r}");
        }
        for s in &seeds {
            assert!(
                s.width_mm > 0 && s.height_mm > 0 && s.depth_mm > 0,
                "{}",
                s.code
            );
            assert!(s.price_pence > 0, "{}", s.code);
            assert!(!s.room_types.is_empty(), "{}", s.code);
        }
        let mut codes: Vec<_> = seeds.iter().map(|s| (&s.retailer, &s.code)).collect();
        codes.sort();
        codes.dedup();
        assert_eq!(codes.len(), 40, "duplicate retailer/code");
    }

    #[test]
    fn seeding_happens_once() {
        let c = seeded();
        assert_eq!(seed_if_empty(&c).expect("again"), 0);
        let total: i64 = facets(&c).expect("f").iter().map(|f| f.count).sum();
        assert_eq!(total, 40);
    }

    #[test]
    fn filtering_by_retailer_category_and_search() {
        let c = seeded();
        let all = list_products(&c, "Howdens", None, "").expect("l");
        assert_eq!(all.len(), 10);
        assert!(all.iter().all(|p| p.retailer == "Howdens"));
        let base = list_products(&c, "Howdens", Some("Base units"), "").expect("l");
        assert_eq!(base.len(), 2);
        let found = list_products(&c, "IKEA", None, "wardrobe").expect("l");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].category, "Wardrobes");
        assert_eq!(found[0].source, "sample");
        assert!(list_products(&c, "IKEA", None, "zzzz")
            .expect("l")
            .is_empty());
    }
}
