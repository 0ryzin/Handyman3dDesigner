//! The product catalogue. It holds only products the owner has entered or imported;
//! nothing is invented or fetched from the web.

use crate::db::{self, ROOM_TYPES};
use crate::util;
use rusqlite::{params, Connection, Row};
use serde::{Deserialize, Serialize};

pub const RETAILERS: [&str; 4] = ["B&Q", "Howdens", "IKEA", "Wickes"];

/// Maps the usual spellings of a retailer name to its canonical name.
pub fn canonical_retailer(s: &str) -> Option<&'static str> {
    let key: String = s
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(|c| c.to_lowercase())
        .collect();
    match key.as_str() {
        "bq" | "bandq" | "bnq" => Some("B&Q"),
        "howdens" | "howdensjoinery" => Some("Howdens"),
        "ikea" => Some("IKEA"),
        "wickes" => Some("Wickes"),
        _ => None,
    }
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Product {
    pub id: i64,
    pub retailer: String,
    pub category: String,
    pub name: String,
    pub code: String,
    pub description: String,
    pub width_mm: i64,
    pub height_mm: i64,
    pub depth_mm: i64,
    pub price_pence: i64,
    pub currency: String,
    pub image_file: String,
    pub product_url: String,
    pub colour: String,
    pub finish: String,
    pub last_verified: String,
    pub model_ref: String,
    pub room_types: Vec<String>,
    pub source: String,
    pub created_at: i64,
    pub updated_at: i64,
}

/// What the product form (or the importer) submits.
#[derive(Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct ProductInput {
    pub id: Option<i64>,
    pub retailer: String,
    pub category: String,
    pub name: String,
    pub code: String,
    pub description: String,
    pub width_mm: i64,
    pub height_mm: i64,
    pub depth_mm: i64,
    /// Price as typed, e.g. `129.99`.
    pub price: String,
    pub currency: String,
    pub image_file: String,
    pub product_url: String,
    pub colour: String,
    pub finish: String,
    pub last_verified: String,
    pub model_ref: String,
    pub room_types: Vec<String>,
}

#[derive(Deserialize, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct ProductQuery {
    pub retailer: Option<String>,
    pub category: Option<String>,
    pub query: String,
    pub sort: String,
    pub room_type: Option<String>,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Facet {
    pub retailer: String,
    pub category: String,
    pub count: i64,
}

const COLS: &str = "id, retailer, category, name, code, description, width_mm, height_mm, depth_mm, price_pence, currency, image_file, product_url, colour, finish, last_verified, model_ref, room_types, source, created_at, updated_at";

fn product_row(r: &Row<'_>) -> rusqlite::Result<Product> {
    let rooms: String = r.get(17)?;
    Ok(Product {
        id: r.get(0)?,
        retailer: r.get(1)?,
        category: r.get(2)?,
        name: r.get(3)?,
        code: r.get(4)?,
        description: r.get(5)?,
        width_mm: r.get(6)?,
        height_mm: r.get(7)?,
        depth_mm: r.get(8)?,
        price_pence: r.get(9)?,
        currency: r.get(10)?,
        image_file: r.get(11)?,
        product_url: r.get(12)?,
        colour: r.get(13)?,
        finish: r.get(14)?,
        last_verified: r.get(15)?,
        model_ref: r.get(16)?,
        room_types: rooms.split(',').filter(|s| !s.is_empty()).map(String::from).collect(),
        source: r.get(18)?,
        created_at: r.get(19)?,
        updated_at: r.get(20)?,
    })
}

/// A product file name is exactly what `images::import_image` produces. Anything else is rejected
/// so a crafted value can never point outside the images folder.
pub fn valid_image_name(s: &str) -> bool {
    s.len() == 20
        && s.ends_with(".jpg")
        && s[..16].chars().all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
}

struct Clean {
    retailer: &'static str,
    category: String,
    name: String,
    code: String,
    description: String,
    price_pence: i64,
    product_url: String,
    colour: String,
    finish: String,
    last_verified: String,
    model_ref: String,
    room_types: Vec<String>,
}

fn limited(label: &str, value: &str, max: usize) -> Result<String, String> {
    let v = value.trim();
    if v.chars().count() > max {
        return Err(format!("{label} is too long (the limit is {max} characters)."));
    }
    Ok(v.to_string())
}

fn validate(i: &ProductInput) -> Result<Clean, String> {
    let retailer = canonical_retailer(&i.retailer).ok_or_else(|| {
        format!("Please choose a retailer: {}.", RETAILERS.join(", "))
    })?;
    let name = limited("The name", &i.name, 200)?;
    if name.is_empty() {
        return Err("Please enter the product name.".into());
    }
    let code = limited("The product code", &i.code, 80)?;
    if code.is_empty() {
        return Err("Please enter the product code or SKU.".into());
    }
    let currency = if i.currency.trim().is_empty() { "GBP".to_string() } else { i.currency.trim().to_uppercase() };
    if currency != "GBP" {
        return Err(format!("Only prices in pounds (GBP) are supported in this version, not {currency}."));
    }
    for (label, v) in [("width", i.width_mm), ("height", i.height_mm), ("depth", i.depth_mm)] {
        if !(0..=util::MAX_DIMENSION_MM).contains(&v) {
            return Err(format!("The {label} must be between 0 and {} mm.", util::MAX_DIMENSION_MM));
        }
    }
    let mut rooms: Vec<String> = Vec::new();
    for r in &i.room_types {
        let r = r.trim().to_lowercase();
        if !ROOM_TYPES.contains(&r.as_str()) {
            return Err(format!("“{r}” is not a room type this app knows."));
        }
        if !rooms.contains(&r) {
            rooms.push(r);
        }
    }
    if !i.image_file.is_empty() && !valid_image_name(&i.image_file) {
        return Err("That photo reference is not valid. Please choose the photo again.".into());
    }
    Ok(Clean {
        retailer,
        category: limited("The category", &i.category, 60)?,
        name,
        code,
        description: limited("The description", &i.description, 2000)?,
        price_pence: util::parse_money(&i.price)?,
        product_url: util::check_https_url(&i.product_url)?,
        colour: limited("The colour", &i.colour, 60)?,
        finish: limited("The finish", &i.finish, 60)?,
        last_verified: util::normalise_date(&i.last_verified)?,
        model_ref: limited("The 3D model reference", &i.model_ref, 300)?,
        room_types: rooms,
    })
}

fn es(e: rusqlite::Error) -> String {
    e.to_string()
}

fn describe_unique(e: rusqlite::Error, retailer: &str, code: &str) -> String {
    if let rusqlite::Error::SqliteFailure(f, _) = &e {
        if f.code == rusqlite::ErrorCode::ConstraintViolation {
            return format!("{retailer} already has a product with the code “{code}”. Edit that product instead.");
        }
    }
    e.to_string()
}

pub fn get_product(c: &Connection, id: i64) -> Result<Product, String> {
    c.query_row(&format!("SELECT {COLS} FROM products WHERE id = ?1"), params![id], product_row)
        .map_err(|_| "That product could not be found.".to_string())
}

pub fn find_by_code(c: &Connection, retailer: &str, code: &str) -> Result<Option<Product>, String> {
    match c.query_row(
        &format!("SELECT {COLS} FROM products WHERE retailer = ?1 AND code = ?2"),
        params![retailer, code.trim()],
        product_row,
    ) {
        Ok(p) => Ok(Some(p)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(es(e)),
    }
}

/// Adds or edits a product. `source` is `manual` or `import` (only used for new products).
pub fn save_product(c: &Connection, input: &ProductInput, source: &str) -> Result<Product, String> {
    let v = validate(input)?;
    let t = db::now();
    let rooms = v.room_types.join(",");
    let id = match input.id {
        Some(id) => {
            let n = c
                .execute(
                    "UPDATE products SET retailer=?1, category=?2, name=?3, code=?4, description=?5, width_mm=?6, height_mm=?7,
                        depth_mm=?8, price_pence=?9, currency='GBP', image_file=?10, product_url=?11, colour=?12, finish=?13,
                        last_verified=?14, model_ref=?15, room_types=?16, updated_at=?17 WHERE id=?18",
                    params![
                        v.retailer, v.category, v.name, v.code, v.description, input.width_mm, input.height_mm,
                        input.depth_mm, v.price_pence, input.image_file, v.product_url, v.colour, v.finish,
                        v.last_verified, v.model_ref, rooms, t, id
                    ],
                )
                .map_err(|e| describe_unique(e, v.retailer, &v.code))?;
            if n == 0 {
                return Err("That product could not be found.".into());
            }
            id
        }
        None => {
            c.execute(
                "INSERT INTO products (retailer, category, name, code, description, width_mm, height_mm, depth_mm, price_pence,
                    currency, image_file, product_url, colour, finish, last_verified, model_ref, room_types, source, created_at, updated_at)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,'GBP',?10,?11,?12,?13,?14,?15,?16,?17,?18,?18)",
                params![
                    v.retailer, v.category, v.name, v.code, v.description, input.width_mm, input.height_mm,
                    input.depth_mm, v.price_pence, input.image_file, v.product_url, v.colour, v.finish,
                    v.last_verified, v.model_ref, rooms, source, t
                ],
            )
            .map_err(|e| describe_unique(e, v.retailer, &v.code))?;
            c.last_insert_rowid()
        }
    };
    get_product(c, id)
}

/// Deletes a product. Baskets keep their own copy of what was added.
pub fn delete_product(c: &Connection, id: i64) -> Result<(), String> {
    let n = c.execute("DELETE FROM products WHERE id = ?1", params![id]).map_err(es)?;
    if n == 0 {
        return Err("That product could not be found.".into());
    }
    Ok(())
}

pub fn count_products(c: &Connection) -> Result<i64, String> {
    c.query_row("SELECT COUNT(*) FROM products", [], |r| r.get(0)).map_err(es)
}

pub fn facets(c: &Connection) -> Result<Vec<Facet>, String> {
    let mut st = c
        .prepare("SELECT retailer, category, COUNT(*) FROM products GROUP BY retailer, category ORDER BY retailer, category COLLATE NOCASE")
        .map_err(es)?;
    let rows = st
        .query_map([], |r| Ok(Facet { retailer: r.get(0)?, category: r.get(1)?, count: r.get(2)? }))
        .map_err(es)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(es)
}

pub fn list_products(c: &Connection, q: &ProductQuery) -> Result<Vec<Product>, String> {
    let order = match q.sort.as_str() {
        "price-asc" => "price_pence ASC, name COLLATE NOCASE",
        "price-desc" => "price_pence DESC, name COLLATE NOCASE",
        "newest" => "created_at DESC, id DESC",
        _ => "name COLLATE NOCASE, code",
    };
    let like = format!("%{}%", q.query.trim());
    let retailer = q.retailer.as_deref().filter(|s| !s.is_empty());
    let category = q.category.as_deref();
    let room = q.room_type.as_deref().filter(|s| !s.is_empty());
    let sql = format!(
        "SELECT {COLS} FROM products
         WHERE (?1 IS NULL OR retailer = ?1)
           AND (?2 IS NULL OR category = ?2)
           AND (name LIKE ?3 OR code LIKE ?3 OR description LIKE ?3 OR category LIKE ?3 OR colour LIKE ?3 OR finish LIKE ?3)
           AND (?4 IS NULL OR room_types = '' OR (',' || room_types || ',') LIKE '%,' || ?4 || ',%')
         ORDER BY {order}"
    );
    let mut st = c.prepare(&sql).map_err(es)?;
    let rows = st.query_map(params![retailer, category, like, room], product_row).map_err(es)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(es)
}

/// Every image file name referenced by a product or a basket line.
pub fn referenced_images(c: &Connection) -> Result<std::collections::HashSet<String>, String> {
    let mut set = std::collections::HashSet::new();
    for sql in [
        "SELECT DISTINCT image_file FROM products WHERE image_file <> ''",
        "SELECT DISTINCT image_file FROM basket_items WHERE image_file <> ''",
    ] {
        let mut st = c.prepare(sql).map_err(es)?;
        let rows = st.query_map([], |r| r.get::<_, String>(0)).map_err(es)?;
        for r in rows {
            set.insert(r.map_err(es)?);
        }
    }
    Ok(set)
}

#[cfg(test)]
pub fn test_conn() -> Connection {
    let mut c = Connection::open_in_memory().expect("open");
    db::init(&mut c).expect("init");
    c
}

#[cfg(test)]
pub fn sample_input(retailer: &str, code: &str) -> ProductInput {
    ProductInput {
        retailer: retailer.into(),
        name: format!("Test product {code}"),
        code: code.into(),
        category: "Test category".into(),
        price: "129.99".into(),
        width_mm: 600,
        height_mm: 720,
        depth_mm: 560,
        ..ProductInput::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fresh_database_has_an_empty_catalogue() {
        let c = test_conn();
        assert_eq!(count_products(&c).expect("n"), 0);
        assert!(facets(&c).expect("f").is_empty());
        assert!(list_products(&c, &ProductQuery::default()).expect("l").is_empty());
    }

    #[test]
    fn retailer_names_are_recognised() {
        assert_eq!(canonical_retailer("b&q"), Some("B&Q"));
        assert_eq!(canonical_retailer(" B and Q "), Some("B&Q"));
        assert_eq!(canonical_retailer("HOWDENS"), Some("Howdens"));
        assert_eq!(canonical_retailer("Ikea"), Some("IKEA"));
        assert_eq!(canonical_retailer("wickes"), Some("Wickes"));
        assert_eq!(canonical_retailer("Screwfix"), None);
    }

    #[test]
    fn products_round_trip_with_every_field() {
        let c = test_conn();
        let mut i = sample_input("wickes", "T-1");
        i.description = "A description".into();
        i.product_url = "https://www.example.co.uk/p/1".into();
        i.colour = "White".into();
        i.finish = "Gloss".into();
        i.last_verified = "05/12/2026".into();
        i.model_ref = "models/t1.glb".into();
        i.room_types = vec!["Kitchen".into(), "utility".into(), "kitchen".into()];
        let p = save_product(&c, &i, "manual").expect("save");
        assert_eq!(p.retailer, "Wickes");
        assert_eq!(p.price_pence, 12_999);
        assert_eq!(p.currency, "GBP");
        assert_eq!(p.last_verified, "2026-12-05");
        assert_eq!(p.room_types, vec!["kitchen", "utility"]);
        assert_eq!((p.width_mm, p.height_mm, p.depth_mm), (600, 720, 560));
        assert_eq!(p.source, "manual");
        assert_eq!(get_product(&c, p.id).expect("get"), p);
    }

    #[test]
    fn invalid_products_are_refused_with_clear_messages() {
        let c = test_conn();
        let ok = sample_input("IKEA", "X");
        let cases: Vec<(Box<dyn Fn(&mut ProductInput)>, &str)> = vec![
            (Box::new(|i| i.retailer = "Screwfix".into()), "choose a retailer"),
            (Box::new(|i| i.name = "  ".into()), "product name"),
            (Box::new(|i| i.code = "".into()), "code or SKU"),
            (Box::new(|i| i.price = "12.345".into()), "decimal places"),
            (Box::new(|i| i.price = "".into()), "enter a price"),
            (Box::new(|i| i.currency = "eur".into()), "EUR"),
            (Box::new(|i| i.product_url = "http://x.com/a".into()), "https://"),
            (Box::new(|i| i.last_verified = "31/02/2026".into()), "valid date"),
            (Box::new(|i| i.width_mm = -1), "width"),
            (Box::new(|i| i.room_types = vec!["garage".into()]), "room type"),
            (Box::new(|i| i.image_file = "../../secret.jpg".into()), "photo reference"),
        ];
        for (mutate, expect) in cases {
            let mut i = ok.clone();
            mutate(&mut i);
            let e = save_product(&c, &i, "manual").expect_err(expect);
            assert!(e.contains(expect), "{expect}: {e}");
        }
        assert_eq!(count_products(&c).expect("n"), 0, "nothing was saved");
    }

    #[test]
    fn duplicate_codes_are_per_retailer() {
        let c = test_conn();
        save_product(&c, &sample_input("IKEA", "A1"), "manual").expect("first");
        save_product(&c, &sample_input("Wickes", "A1"), "manual").expect("same code, other retailer is fine");
        let e = save_product(&c, &sample_input("IKEA", "A1"), "manual").expect_err("dup");
        assert!(e.contains("already has a product"), "{e}");
    }

    #[test]
    fn editing_and_deleting() {
        let c = test_conn();
        let p = save_product(&c, &sample_input("B&Q", "E1"), "manual").expect("p");
        let mut edit = sample_input("B&Q", "E1");
        edit.id = Some(p.id);
        edit.price = "99.50".into();
        edit.name = "Renamed".into();
        let q = save_product(&c, &edit, "manual").expect("edit");
        assert_eq!((q.id, q.price_pence, q.name.as_str()), (p.id, 9950, "Renamed"));
        assert_eq!(q.created_at, p.created_at);
        delete_product(&c, p.id).expect("delete");
        assert!(get_product(&c, p.id).is_err());
        assert!(delete_product(&c, p.id).is_err());
    }

    #[test]
    fn filtering_sorting_and_searching() {
        let c = test_conn();
        let mut a = sample_input("IKEA", "A");
        a.name = "Oak wardrobe".into();
        a.category = "Wardrobes".into();
        a.price = "200".into();
        a.room_types = vec!["bedroom".into()];
        a.colour = "Oak".into();
        let mut b = sample_input("IKEA", "B");
        b.name = "Base unit".into();
        b.category = "Base units".into();
        b.price = "50".into();
        b.room_types = vec!["kitchen".into()];
        let mut d = sample_input("Wickes", "C");
        d.name = "Anything room".into();
        d.category = "Base units".into();
        d.price = "75.50".into();
        for i in [&a, &b, &d] {
            save_product(&c, i, "manual").expect("save");
        }
        let q = |f: &dyn Fn(&mut ProductQuery)| {
            let mut q = ProductQuery::default();
            f(&mut q);
            list_products(&c, &q).expect("list").iter().map(|p| p.code.clone()).collect::<Vec<_>>()
        };
        assert_eq!(q(&|_| ()), vec!["C", "B", "A"], "default order is name A to Z: Anything room, Base unit, Oak wardrobe");
        assert_eq!(q(&|x| x.retailer = Some("IKEA".into())), vec!["B", "A"]);
        assert_eq!(q(&|x| x.category = Some("Base units".into())), vec!["C", "B"]);
        assert_eq!(q(&|x| x.sort = "price-asc".into()), vec!["B", "C", "A"]);
        assert_eq!(q(&|x| x.sort = "price-desc".into()), vec!["A", "C", "B"]);
        assert_eq!(q(&|x| x.query = "oak".into()), vec!["A"], "matches colour and name");
        assert_eq!(q(&|x| x.room_type = Some("kitchen".into())), vec!["C", "B"], "room filter keeps products with no room set");
        assert_eq!(q(&|x| x.room_type = Some("bedroom".into())), vec!["C", "A"]);
        assert_eq!(q(&|x| x.query = "zzzz".into()), Vec::<String>::new());
        let f = facets(&c).expect("f");
        assert_eq!(f.iter().map(|f| f.count).sum::<i64>(), 3);
    }

    #[test]
    fn image_names_are_strict() {
        assert!(valid_image_name("0123456789abcdef.jpg"));
        for bad in ["", "../x.jpg", "0123456789abcdeg.jpg", "0123456789abcdef.png", "0123456789ABCDEF.jpg", "0123456789abcde.jpg"] {
            assert!(!valid_image_name(bad), "{bad}");
        }
    }
}
