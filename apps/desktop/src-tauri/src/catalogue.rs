//! The product catalogue. It holds only products the owner has entered or imported;
//! nothing is invented or fetched from the web.

use crate::db;
use crate::retailers::{self, Retailer};
use crate::taxonomy;
use crate::util;
use rusqlite::{params, Connection, Row};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// A verified price older than this many days is offered for re-checking.
pub const RECHECK_DAYS: i64 = 30;

pub const SOURCES: [&str; 7] = [
    "manual",
    "spreadsheet",
    "pasted-text",
    "pasted-url",
    "feed",
    "manufacturer",
    "shop",
];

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
    pub material: String,
    /// `verified` (checked against the retailer's page on `last_verified`) or `needs_checking`.
    pub verification: String,
    /// `own` or `licensed` when there is a photo, otherwise empty.
    pub image_rights: String,
    pub source_note: String,
    /// Web address of the retailer's picture (shown live from their site, never downloaded).
    pub image_url: String,
    /// Availability as the retailer's page stated it when added (not kept up to date).
    pub availability: String,
    /// Product details used to build it in the room (from Shop), if any.
    pub spec: Option<crate::shop::ProductSpec>,
    /// The Shop entry this product came from, if any.
    pub shop_key: String,
    /// Plain-words reminders, e.g. "No size entered".
    pub flags: Vec<String>,
    /// Days since the price was last checked, if it has a date.
    pub price_age_days: Option<i64>,
    pub recheck_due: bool,
}

/// What the product form, the importer and the paste tools submit.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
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
    pub material: String,
    pub last_verified: String,
    pub model_ref: String,
    pub room_types: Vec<String>,
    /// `verified` or `needs_checking` (the default).
    pub verification: String,
    pub image_rights: String,
    /// How the record got here; empty means "use the default for this action".
    pub source: String,
    pub source_note: String,
    /// Web address of the retailer's picture (https only; shown live, never downloaded).
    pub image_url: String,
    pub availability: String,
}

#[derive(Deserialize, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct ProductQuery {
    pub retailer: Option<String>,
    pub category: Option<String>,
    pub query: String,
    pub sort: String,
    pub room_type: Option<String>,
    /// With a room, also show products tagged flooring or general (used inside a project).
    pub include_shared: bool,
    pub verification: Option<String>,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Facet {
    pub retailer: String,
    pub category: String,
    /// A room id, or empty for products that suit any room.
    pub room: String,
    pub count: i64,
}

#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PricePoint {
    pub price_pence: i64,
    pub recorded_on: String,
    pub note: String,
}

const COLS: &str = "id, retailer, category, name, code, description, width_mm, height_mm, depth_mm, price_pence, currency, image_file, product_url, colour, finish, last_verified, model_ref, room_types, source, created_at, updated_at, material, verification, image_rights, source_note, image_url, availability, spec, shop_key";

fn product_row(r: &Row<'_>) -> rusqlite::Result<Product> {
    let rooms: String = r.get(17)?;
    let mut p = Product {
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
        room_types: rooms
            .split(',')
            .filter(|s| !s.is_empty())
            .map(String::from)
            .collect(),
        source: r.get(18)?,
        created_at: r.get(19)?,
        updated_at: r.get(20)?,
        material: r.get(21)?,
        verification: r.get(22)?,
        image_rights: r.get(23)?,
        source_note: r.get(24)?,
        image_url: r.get(25)?,
        availability: r.get(26)?,
        spec: {
            let raw: String = r.get(27)?;
            if raw.is_empty() {
                None
            } else {
                serde_json::from_str(&raw).ok()
            }
        },
        shop_key: r.get(28)?,
        flags: Vec::new(),
        price_age_days: None,
        recheck_due: false,
    };
    finish_product(&mut p);
    Ok(p)
}

/// Fills in the derived reminders: flags, price age and whether a re-check is due.
fn finish_product(p: &mut Product) {
    let today = util::iso_to_days(&util::today_iso()).unwrap_or(0);
    p.price_age_days = util::iso_to_days(&p.last_verified).map(|d| (today - d).max(0));
    p.recheck_due =
        p.verification != "verified" || p.price_age_days.is_none_or(|a| a > RECHECK_DAYS);
    if p.width_mm == 0 && p.height_mm == 0 && p.depth_mm == 0 {
        p.flags.push("No size entered".into());
    }
    if p.price_pence == 0 {
        p.flags.push("No price".into());
    }
    if p.product_url.is_empty() {
        p.flags.push("No product link".into());
    }
    if p.category.is_empty() {
        p.flags.push("No category".into());
    }
    if p.price_pence < 50 || p.price_pence > 2_000_000 {
        p.flags.push("Unusual price, please check".into());
    }
}

/// An empty product (used to check Shop products before they are saved).
pub fn blank_product() -> Product {
    Product {
        id: 0,
        retailer: String::new(),
        category: String::new(),
        name: String::new(),
        code: String::new(),
        description: String::new(),
        width_mm: 0,
        height_mm: 0,
        depth_mm: 0,
        price_pence: 0,
        currency: "GBP".into(),
        image_file: String::new(),
        product_url: String::new(),
        colour: String::new(),
        finish: String::new(),
        last_verified: String::new(),
        model_ref: String::new(),
        room_types: Vec::new(),
        source: "shop".into(),
        created_at: 0,
        updated_at: 0,
        material: String::new(),
        verification: "needs_checking".into(),
        image_rights: String::new(),
        source_note: String::new(),
        image_url: String::new(),
        availability: String::new(),
        spec: None,
        shop_key: String::new(),
        flags: Vec::new(),
        price_age_days: None,
        recheck_due: false,
    }
}

/// Stores a product's details and the Shop entry it came from (only the Shop does this, so the
/// product form and importers never touch them).
pub fn set_spec(
    c: &Connection,
    id: i64,
    spec: &crate::shop::ProductSpec,
    shop_key: &str,
) -> Result<(), String> {
    let json = serde_json::to_string(spec).map_err(|e| e.to_string())?;
    c.execute(
        "UPDATE products SET spec = ?1, shop_key = ?2 WHERE id = ?3",
        rusqlite::params![json, shop_key, id],
    )
    .map_err(|e| format!("Could not save the product details: {e}"))?;
    Ok(())
}

/// A product file name is exactly what `images::import_image` produces. Anything else is rejected
/// so a crafted value can never point outside the images folder.
pub fn valid_image_name(s: &str) -> bool {
    s.len() == 20
        && s.ends_with(".jpg")
        && s[..16]
            .chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
}

struct Clean {
    retailer: String,
    category: String,
    name: String,
    code: String,
    description: String,
    price_pence: i64,
    product_url: String,
    colour: String,
    finish: String,
    material: String,
    last_verified: String,
    model_ref: String,
    room_types: Vec<String>,
    source_note: String,
    image_url: String,
    availability: String,
}

fn limited(label: &str, value: &str, max: usize) -> Result<String, String> {
    let v = value.trim();
    if v.chars().count() > max {
        return Err(format!(
            "{label} is too long (the limit is {max} characters)."
        ));
    }
    Ok(v.to_string())
}

/// Checks a product as the owner typed it, without saving anything.
pub fn validate_input(list: &[Retailer], i: &ProductInput) -> Result<(), String> {
    validate(list, i).map(|_| ())
}

fn validate(list: &[Retailer], i: &ProductInput) -> Result<Clean, String> {
    let retailer = retailers::resolve(list, &i.retailer).ok_or_else(|| {
        if i.retailer.trim().is_empty() {
            "Please choose where this product is sold.".to_string()
        } else {
            format!(
                "“{}” is not a known supplier. Add it under Suppliers first.",
                i.retailer.trim()
            )
        }
    })?;
    let name = limited("The name", &i.name, 200)?;
    if name.is_empty() {
        return Err("Please enter the product name.".into());
    }
    let code = limited("The product code", &i.code, 80)?;
    if code.is_empty() {
        return Err("Please enter the product code or SKU.".into());
    }
    let currency = if i.currency.trim().is_empty() {
        "GBP".to_string()
    } else {
        i.currency.trim().to_uppercase()
    };
    if currency != "GBP" {
        return Err(format!(
            "Only prices in pounds (GBP) are supported in this version, not {currency}."
        ));
    }
    for (label, v) in [
        ("width", i.width_mm),
        ("height", i.height_mm),
        ("depth", i.depth_mm),
    ] {
        if !(0..=util::MAX_DIMENSION_MM).contains(&v) {
            return Err(format!(
                "The {label} must be between 0 and {} mm.",
                util::MAX_DIMENSION_MM
            ));
        }
    }
    let mut rooms: Vec<String> = Vec::new();
    for r in &i.room_types {
        let r = r.trim().to_lowercase();
        if !taxonomy::is_room(&r) {
            return Err(format!("“{r}” is not a room this app knows."));
        }
        if !rooms.contains(&r) {
            rooms.push(r);
        }
    }
    if !i.image_file.is_empty() {
        if !valid_image_name(&i.image_file) {
            return Err("That photo reference is not valid. Please choose the photo again.".into());
        }
        if !["own", "licensed"].contains(&i.image_rights.as_str()) {
            return Err(
                "Please say whose photo this is: your own, or one you are licensed to use.".into(),
            );
        }
    }
    if !i.source.is_empty() && !SOURCES.contains(&i.source.as_str()) {
        return Err(format!("“{}” is not a known source.", i.source));
    }
    Ok(Clean {
        retailer,
        category: limited("The category", &i.category, 60)?,
        name,
        code,
        description: limited("The description", &i.description, 2000)?,
        // A product added from a retailer's page that showed no price (e.g. trade-only) is kept
        // without one, and flagged; everywhere else a price is required.
        price_pence: if i.price.trim().is_empty() && i.source == "shop" {
            0
        } else {
            util::parse_money(&i.price)?
        },
        product_url: util::check_https_url(&i.product_url)?,
        colour: limited("The colour", &i.colour, 60)?,
        finish: limited("The finish", &i.finish, 60)?,
        material: limited("The material", &i.material, 60)?,
        last_verified: util::normalise_date(&i.last_verified)?,
        model_ref: limited("The 3D model reference", &i.model_ref, 300)?,
        room_types: rooms,
        source_note: limited("The source note", &i.source_note, 1000)?,
        image_url: util::check_https_url(&i.image_url)
            .map_err(|_| "The picture address must start with https://".to_string())?,
        availability: limited("The availability", &i.availability, 120)?,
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
    c.query_row(
        &format!("SELECT {COLS} FROM products WHERE id = ?1"),
        params![id],
        product_row,
    )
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

fn add_history(
    c: &Connection,
    product_id: i64,
    price: i64,
    on: &str,
    note: &str,
) -> Result<(), String> {
    c.execute(
        "INSERT INTO price_history (product_id, price_pence, recorded_on, note) VALUES (?1, ?2, ?3, ?4)",
        params![product_id, price, on, note],
    )
    .map_err(es)?;
    Ok(())
}

/// Adds or edits a product. `default_source` is used for new products when the input names none.
pub fn save_product(
    c: &Connection,
    input: &ProductInput,
    default_source: &str,
) -> Result<Product, String> {
    let list = retailers::list(c)?;
    save_product_with(c, &list, input, default_source)
}

pub fn save_product_with(
    c: &Connection,
    list: &[Retailer],
    input: &ProductInput,
    default_source: &str,
) -> Result<Product, String> {
    let v = validate(list, input)?;
    let t = db::now();
    let today = util::today_iso();
    let verified = input.verification == "verified";
    let verification = if verified {
        "verified"
    } else {
        "needs_checking"
    };
    let last_verified = if verified && v.last_verified.is_empty() {
        today.clone()
    } else {
        v.last_verified.clone()
    };
    let rooms = v.room_types.join(",");
    let rights = if input.image_file.is_empty() {
        ""
    } else {
        input.image_rights.as_str()
    };
    let source = if input.source.is_empty() {
        default_source
    } else {
        input.source.as_str()
    };
    let id = match input.id {
        Some(id) => {
            let old: i64 = c
                .query_row(
                    "SELECT price_pence FROM products WHERE id = ?1",
                    params![id],
                    |r| r.get(0),
                )
                .map_err(|_| "That product could not be found.".to_string())?;
            c.execute(
                "UPDATE products SET retailer=?1, category=?2, name=?3, code=?4, description=?5, width_mm=?6, height_mm=?7,
                    depth_mm=?8, price_pence=?9, currency='GBP', image_file=?10, product_url=?11, colour=?12, finish=?13,
                    last_verified=?14, model_ref=?15, room_types=?16, updated_at=?17, material=?18, verification=?19,
                    image_rights=?20, source_note=?21, image_url=?23, availability=?24 WHERE id=?22",
                params![
                    v.retailer, v.category, v.name, v.code, v.description, input.width_mm, input.height_mm,
                    input.depth_mm, v.price_pence, input.image_file, v.product_url, v.colour, v.finish,
                    last_verified, v.model_ref, rooms, t, v.material, verification, rights, v.source_note, id,
                    v.image_url, v.availability
                ],
            )
            .map_err(|e| describe_unique(e, &v.retailer, &v.code))?;
            if old != v.price_pence {
                add_history(c, id, v.price_pence, &today, "Price edited")?;
            }
            id
        }
        None => {
            c.execute(
                "INSERT INTO products (retailer, category, name, code, description, width_mm, height_mm, depth_mm, price_pence,
                    currency, image_file, product_url, colour, finish, last_verified, model_ref, room_types, source, created_at,
                    updated_at, material, verification, image_rights, source_note, image_url, availability)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,'GBP',?10,?11,?12,?13,?14,?15,?16,?17,?18,?18,?19,?20,?21,?22,?23,?24)",
                params![
                    v.retailer, v.category, v.name, v.code, v.description, input.width_mm, input.height_mm,
                    input.depth_mm, v.price_pence, input.image_file, v.product_url, v.colour, v.finish,
                    last_verified, v.model_ref, rooms, source, t, v.material, verification, rights, v.source_note,
                    v.image_url, v.availability
                ],
            )
            .map_err(|e| describe_unique(e, &v.retailer, &v.code))?;
            let id = c.last_insert_rowid();
            let on = if last_verified.is_empty() {
                today.as_str()
            } else {
                last_verified.as_str()
            };
            add_history(c, id, v.price_pence, on, "First entered")?;
            id
        }
    };
    get_product(c, id)
}

/// Marks products as checked against the retailer's page today. With `new_price`, the price is
/// changed first (one product only), and the change is added to its history.
pub fn confirm_products(
    c: &Connection,
    ids: &[i64],
    new_price: Option<&str>,
) -> Result<Vec<Product>, String> {
    if ids.is_empty() {
        return Err("Choose at least one product.".into());
    }
    if new_price.is_some() && ids.len() != 1 {
        return Err("A new price can only be set for one product at a time.".into());
    }
    let today = util::today_iso();
    let pence = match new_price {
        Some(p) if !p.trim().is_empty() => Some(util::parse_money(p)?),
        _ => None,
    };
    let tx = c.unchecked_transaction().map_err(es)?;
    let mut out = Vec::new();
    for &id in ids {
        let old: i64 = tx
            .query_row(
                "SELECT price_pence FROM products WHERE id = ?1",
                params![id],
                |r| r.get(0),
            )
            .map_err(|_| "That product could not be found.".to_string())?;
        let price = pence.unwrap_or(old);
        tx.execute(
            "UPDATE products SET price_pence = ?1, verification = 'verified', last_verified = ?2, updated_at = ?3 WHERE id = ?4",
            params![price, today, db::now(), id],
        )
        .map_err(es)?;
        if price != old {
            add_history(&tx, id, price, &today, "Price changed when re-checked")?;
        }
        out.push(get_product(&tx, id)?);
    }
    tx.commit().map_err(es)?;
    Ok(out)
}

pub fn price_history(c: &Connection, product_id: i64) -> Result<Vec<PricePoint>, String> {
    let mut st = c
        .prepare("SELECT price_pence, recorded_on, note FROM price_history WHERE product_id = ?1 ORDER BY recorded_on, id")
        .map_err(es)?;
    let rows = st
        .query_map(params![product_id], |r| {
            Ok(PricePoint {
                price_pence: r.get(0)?,
                recorded_on: r.get(1)?,
                note: r.get(2)?,
            })
        })
        .map_err(es)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(es)
}

/// Products to re-check: not yet verified, no check date, or last checked more than `days` ago.
/// Oldest first.
pub fn recheck_list(c: &Connection, days: i64) -> Result<Vec<Product>, String> {
    let sql = format!(
        "SELECT {COLS} FROM products
         WHERE verification <> 'verified' OR last_verified = '' OR last_verified < date('now', ?1)
         ORDER BY (last_verified = '') DESC, last_verified ASC, name COLLATE NOCASE"
    );
    let mut st = c.prepare(&sql).map_err(es)?;
    let rows = st
        .query_map(params![format!("-{} days", days.max(0))], product_row)
        .map_err(es)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(es)
}

/// Deletes a product. Baskets keep their own copy of what was added.
pub fn delete_product(c: &Connection, id: i64) -> Result<(), String> {
    let n = c
        .execute("DELETE FROM products WHERE id = ?1", params![id])
        .map_err(es)?;
    if n == 0 {
        return Err("That product could not be found.".into());
    }
    Ok(())
}

pub fn count_products(c: &Connection) -> Result<i64, String> {
    c.query_row("SELECT COUNT(*) FROM products", [], |r| r.get(0))
        .map_err(es)
}

/// Product counts by supplier, category and room. A product tagged with several rooms is counted
/// once per room; one with no room is counted under the empty room.
pub fn facets(c: &Connection) -> Result<Vec<Facet>, String> {
    let mut st = c
        .prepare("SELECT retailer, category, room_types, COUNT(*) FROM products GROUP BY retailer, category, room_types")
        .map_err(es)?;
    let rows = st
        .query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, i64>(3)?,
            ))
        })
        .map_err(es)?;
    let mut map: HashMap<(String, String, String), i64> = HashMap::new();
    for row in rows {
        let (retailer, category, rooms, n) = row.map_err(es)?;
        let list: Vec<&str> = rooms.split(',').filter(|s| !s.is_empty()).collect();
        if list.is_empty() {
            *map.entry((retailer, category, String::new())).or_insert(0) += n;
        } else {
            for room in list {
                *map.entry((retailer.clone(), category.clone(), room.to_string()))
                    .or_insert(0) += n;
            }
        }
    }
    let mut out: Vec<Facet> = map
        .into_iter()
        .map(|((retailer, category, room), count)| Facet {
            retailer,
            category,
            room,
            count,
        })
        .collect();
    out.sort_by(|a, b| {
        (&a.room, &a.category, &a.retailer).cmp(&(&b.room, &b.category, &b.retailer))
    });
    Ok(out)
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
    let category = q.category.as_deref().filter(|s| !s.is_empty());
    let room = q.room_type.as_deref().filter(|s| !s.is_empty());
    let verification = q.verification.as_deref().filter(|s| !s.is_empty());
    let shared = if q.include_shared { 1 } else { 0 };
    let sql = format!(
        "SELECT {COLS} FROM products
         WHERE (?1 IS NULL OR retailer = ?1)
           AND (?2 IS NULL OR category = ?2)
           AND (name LIKE ?3 OR code LIKE ?3 OR description LIKE ?3 OR category LIKE ?3 OR colour LIKE ?3
                OR finish LIKE ?3 OR material LIKE ?3)
           AND (?4 IS NULL OR room_types = '' OR (',' || room_types || ',') LIKE '%,' || ?4 || ',%'
                OR (?5 = 1 AND ((',' || room_types || ',') LIKE '%,flooring,%' OR (',' || room_types || ',') LIKE '%,general,%')))
           AND (?6 IS NULL OR verification = ?6)
         ORDER BY {order}"
    );
    let mut st = c.prepare(&sql).map_err(es)?;
    let rows = st
        .query_map(
            params![retailer, category, like, room, shared, verification],
            product_row,
        )
        .map_err(es)?;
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

// ---- Duplicates and variants -------------------------------------------------------------

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DupInfo {
    /// `same-code`, `same-link` or `variant`.
    pub kind: String,
    /// The catalogue product it matches, or None when it matches another row in the same batch.
    pub product_id: Option<i64>,
    pub name: String,
    pub code: String,
    pub message: String,
}

fn alnum_key(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(|c| c.to_lowercase())
        .collect()
}

/// A name with its colour, finish and number-only words removed, so that the colours or sizes of
/// one product range compare equal. `None` if fewer than two words are left to compare.
pub fn variant_key(name: &str, colour: &str, finish: &str) -> Option<String> {
    let skip: Vec<String> = colour
        .split_whitespace()
        .chain(finish.split_whitespace())
        .map(alnum_key)
        .collect();
    let mut words: Vec<String> = name
        .split(|c: char| !c.is_alphanumeric())
        .map(|w| w.to_lowercase())
        .filter(|w| {
            !w.is_empty()
                && !skip.contains(w)
                && !w.chars().all(|c| c.is_ascii_digit())
                && !["mm", "cm", "m", "x"].contains(&w.as_str())
                && !w
                    .chars()
                    .next()
                    .is_some_and(|c| c.is_ascii_digit() && w.ends_with("mm"))
        })
        .collect();
    words.sort();
    words.dedup();
    if words.len() < 2 {
        None
    } else {
        Some(words.join(" "))
    }
}

struct IndexRow {
    product_id: Option<i64>,
    retailer: String,
    code: String,
    code_key: String,
    url_key: String,
    variant: Option<String>,
    name: String,
}

/// An in-memory index of the catalogue (and of rows already seen in a batch) for fast
/// duplicate and variant checks while a large import is reviewed.
pub struct DupIndex {
    rows: Vec<IndexRow>,
}

impl DupIndex {
    pub fn load(c: &Connection) -> Result<Self, String> {
        let mut st = c
            .prepare("SELECT id, retailer, code, product_url, name, colour, finish FROM products")
            .map_err(es)?;
        let rows = st
            .query_map([], |r| {
                let name: String = r.get(4)?;
                let colour: String = r.get(5)?;
                let finish: String = r.get(6)?;
                let code: String = r.get(2)?;
                Ok(IndexRow {
                    product_id: Some(r.get(0)?),
                    retailer: r.get(1)?,
                    code_key: alnum_key(&code),
                    code,
                    url_key: util::url_key(&r.get::<_, String>(3)?),
                    variant: variant_key(&name, &colour, &finish),
                    name,
                })
            })
            .map_err(es)?;
        Ok(DupIndex {
            rows: rows.collect::<Result<Vec<_>, _>>().map_err(es)?,
        })
    }

    /// What the given product would clash with, if anything. `retailer` must already be resolved.
    pub fn check(
        &self,
        retailer: &str,
        code: &str,
        url: &str,
        name: &str,
        colour: &str,
        finish: &str,
    ) -> Option<DupInfo> {
        let ck = alnum_key(code);
        let uk = util::url_key(url);
        let vk = variant_key(name, colour, finish);
        let info = |r: &IndexRow, kind: &str, message: String| DupInfo {
            kind: kind.into(),
            product_id: r.product_id,
            name: r.name.clone(),
            code: r.code.clone(),
            message,
        };
        let where_ = |r: &IndexRow| {
            if r.product_id.is_some() {
                "in the catalogue"
            } else {
                "earlier in this batch"
            }
        };
        for r in &self.rows {
            if r.retailer == retailer && !ck.is_empty() && r.code_key == ck {
                return Some(info(
                    r,
                    "same-code",
                    format!("Same product code as “{}” {}.", r.name, where_(r)),
                ));
            }
        }
        if !uk.is_empty() {
            for r in &self.rows {
                if r.url_key == uk {
                    return Some(info(
                        r,
                        "same-link",
                        format!("Same product link as “{}” {}.", r.name, where_(r)),
                    ));
                }
            }
        }
        if let Some(vk) = vk {
            for r in &self.rows {
                if r.retailer == retailer && r.variant.as_deref() == Some(vk.as_str()) {
                    return Some(info(
                        r,
                        "variant",
                        format!(
                            "Looks like another colour or size of “{}” ({}) {}.",
                            r.name,
                            r.code,
                            where_(r)
                        ),
                    ));
                }
            }
        }
        None
    }

    /// Remembers a batch row so that later rows are compared with it too.
    pub fn add_batch_row(
        &mut self,
        retailer: &str,
        code: &str,
        url: &str,
        name: &str,
        colour: &str,
        finish: &str,
    ) {
        self.rows.push(IndexRow {
            product_id: None,
            retailer: retailer.to_string(),
            code: code.to_string(),
            code_key: alnum_key(code),
            url_key: util::url_key(url),
            variant: variant_key(name, colour, finish),
            name: name.to_string(),
        });
    }
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct DupGroup {
    pub kind: String,
    pub products: Vec<Product>,
}

/// Groups already in the catalogue that share a link or look like colour/size variants of one product.
pub fn catalogue_duplicates(c: &Connection) -> Result<Vec<DupGroup>, String> {
    let all = list_products(c, &ProductQuery::default())?;
    let mut by_link: HashMap<String, Vec<usize>> = HashMap::new();
    let mut by_variant: HashMap<(String, String), Vec<usize>> = HashMap::new();
    for (i, p) in all.iter().enumerate() {
        let uk = util::url_key(&p.product_url);
        if !uk.is_empty() {
            by_link.entry(uk).or_default().push(i);
        }
        if let Some(vk) = variant_key(&p.name, &p.colour, &p.finish) {
            by_variant
                .entry((p.retailer.clone(), vk))
                .or_default()
                .push(i);
        }
    }
    let mut out = Vec::new();
    let mut links: Vec<_> = by_link.into_values().filter(|v| v.len() > 1).collect();
    links.sort();
    for g in links {
        out.push(DupGroup {
            kind: "same-link".into(),
            products: g.iter().map(|&i| all[i].clone()).collect(),
        });
    }
    let mut vars: Vec<_> = by_variant.into_values().filter(|v| v.len() > 1).collect();
    vars.sort();
    for g in vars {
        out.push(DupGroup {
            kind: "variant".into(),
            products: g.iter().map(|&i| all[i].clone()).collect(),
        });
    }
    Ok(out)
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
        assert!(list_products(&c, &ProductQuery::default())
            .expect("l")
            .is_empty());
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
        i.material = "Oak".into();
        i.source_note = "Typed in".into();
        let p = save_product(&c, &i, "manual").expect("save");
        assert_eq!(p.retailer, "Wickes");
        assert_eq!(p.price_pence, 12_999);
        assert_eq!(p.currency, "GBP");
        assert_eq!(p.last_verified, "2026-12-05");
        assert_eq!(p.room_types, vec!["kitchen", "utility"]);
        assert_eq!((p.width_mm, p.height_mm, p.depth_mm), (600, 720, 560));
        assert_eq!(p.source, "manual");
        assert_eq!(p.verification, "needs_checking");
        assert_eq!(
            p.last_verified, "2026-12-05",
            "a date can be kept without being verified"
        );
        assert_eq!(get_product(&c, p.id).expect("get"), p);
    }

    #[test]
    fn invalid_products_are_refused_with_clear_messages() {
        let c = test_conn();
        let ok = sample_input("IKEA", "X");
        let cases: Vec<(Box<dyn Fn(&mut ProductInput)>, &str)> = vec![
            (
                Box::new(|i| i.retailer = "Screwfix".into()),
                "not a known supplier",
            ),
            (
                Box::new(|i| i.retailer = "".into()),
                "where this product is sold",
            ),
            (Box::new(|i| i.name = "  ".into()), "product name"),
            (Box::new(|i| i.code = "".into()), "code or SKU"),
            (Box::new(|i| i.price = "12.345".into()), "decimal places"),
            (Box::new(|i| i.price = "".into()), "enter a price"),
            (Box::new(|i| i.currency = "eur".into()), "EUR"),
            (
                Box::new(|i| i.product_url = "http://x.com/a".into()),
                "https://",
            ),
            (
                Box::new(|i| i.last_verified = "31/02/2026".into()),
                "valid date",
            ),
            (Box::new(|i| i.width_mm = -1), "width"),
            (
                Box::new(|i| i.room_types = vec!["garage".into()]),
                "not a room",
            ),
            (
                Box::new(|i| i.image_file = "../../secret.jpg".into()),
                "photo reference",
            ),
            (
                Box::new(|i| i.image_file = "0123456789abcdef.jpg".into()),
                "whose photo",
            ),
            (Box::new(|i| i.source = "web-crawl".into()), "known source"),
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
        save_product(&c, &sample_input("Wickes", "A1"), "manual")
            .expect("same code, other retailer is fine");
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
        assert_eq!(
            (q.id, q.price_pence, q.name.as_str()),
            (p.id, 9950, "Renamed")
        );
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
            list_products(&c, &q)
                .expect("list")
                .iter()
                .map(|p| p.code.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            q(&|_| ()),
            vec!["C", "B", "A"],
            "default order is name A to Z: Anything room, Base unit, Oak wardrobe"
        );
        assert_eq!(q(&|x| x.retailer = Some("IKEA".into())), vec!["B", "A"]);
        assert_eq!(
            q(&|x| x.category = Some("Base units".into())),
            vec!["C", "B"]
        );
        assert_eq!(q(&|x| x.sort = "price-asc".into()), vec!["B", "C", "A"]);
        assert_eq!(q(&|x| x.sort = "price-desc".into()), vec!["A", "C", "B"]);
        assert_eq!(
            q(&|x| x.query = "oak".into()),
            vec!["A"],
            "matches colour and name"
        );
        assert_eq!(
            q(&|x| x.room_type = Some("kitchen".into())),
            vec!["C", "B"],
            "room filter keeps products with no room set"
        );
        assert_eq!(q(&|x| x.room_type = Some("bedroom".into())), vec!["C", "A"]);
        assert_eq!(q(&|x| x.query = "zzzz".into()), Vec::<String>::new());
        let f = facets(&c).expect("f");
        assert_eq!(f.iter().map(|f| f.count).sum::<i64>(), 3);
    }

    #[test]
    fn image_names_are_strict() {
        assert!(valid_image_name("0123456789abcdef.jpg"));
        for bad in [
            "",
            "../x.jpg",
            "0123456789abcdeg.jpg",
            "0123456789abcdef.png",
            "0123456789ABCDEF.jpg",
            "0123456789abcde.jpg",
        ] {
            assert!(!valid_image_name(bad), "{bad}");
        }
    }

    #[test]
    fn rooms_in_the_new_taxonomy_are_accepted() {
        let c = test_conn();
        let mut i = sample_input("IKEA", "R1");
        i.room_types = vec!["flooring".into(), "general".into()];
        assert_eq!(
            save_product(&c, &i, "manual").expect("ok").room_types,
            vec!["flooring", "general"]
        );
    }

    #[test]
    fn photos_need_a_rights_statement_and_it_is_kept() {
        let c = test_conn();
        let mut i = sample_input("IKEA", "P1");
        i.image_file = "0123456789abcdef.jpg".into();
        i.image_rights = "licensed".into();
        let p = save_product(&c, &i, "manual").expect("ok");
        assert_eq!(p.image_rights, "licensed");
        let mut j = sample_input("IKEA", "P2");
        j.image_rights = "own".into();
        assert_eq!(
            save_product(&c, &j, "manual")
                .expect("no photo")
                .image_rights,
            "",
            "no photo means no rights entry"
        );
    }

    #[test]
    fn verification_dates_and_price_history() {
        let c = test_conn();
        let mut i = sample_input("Wickes", "H1");
        i.price = "100".into();
        i.verification = "verified".into();
        let p = save_product(&c, &i, "manual").expect("verified");
        assert_eq!(p.verification, "verified");
        assert_eq!(
            p.last_verified,
            util::today_iso(),
            "verified with no date means today"
        );
        assert_eq!(p.price_age_days, Some(0));
        assert!(!p.recheck_due);
        let mut e = i.clone();
        e.id = Some(p.id);
        e.price = "110".into();
        save_product(&c, &e, "manual").expect("price edit");
        e.name = "Renamed only".into();
        save_product(&c, &e, "manual").expect("name edit adds no history");
        let h = price_history(&c, p.id).expect("history");
        assert_eq!(
            h.iter().map(|x| x.price_pence).collect::<Vec<_>>(),
            vec![10_000, 11_000]
        );
        assert_eq!(h[0].note, "First entered");
        let q = confirm_products(&c, &[p.id], Some("95.50")).expect("confirm");
        assert_eq!(q[0].price_pence, 9550);
        assert_eq!(price_history(&c, p.id).expect("h").len(), 3);
        let r = confirm_products(&c, &[p.id], None).expect("confirm again");
        assert_eq!(r[0].price_pence, 9550);
        assert_eq!(
            price_history(&c, p.id).expect("h").len(),
            3,
            "no change, no new history row"
        );
        assert!(confirm_products(&c, &[], None).is_err());
        assert!(confirm_products(&c, &[p.id, 9999], Some("5")).is_err());
        assert!(confirm_products(&c, &[9999], None).is_err());
        assert!(confirm_products(&c, &[p.id], Some("12.345")).is_err());
    }

    #[test]
    fn recheck_list_has_unverified_undated_and_old_prices() {
        let c = test_conn();
        let mut fresh = sample_input("IKEA", "F");
        fresh.verification = "verified".into();
        save_product(&c, &fresh, "manual").expect("fresh");
        save_product(&c, &sample_input("IKEA", "U"), "manual").expect("unverified");
        let mut old = sample_input("IKEA", "O");
        old.verification = "verified".into();
        old.last_verified = "2020-01-01".into();
        let o = save_product(&c, &old, "manual").expect("old");
        assert!(o.recheck_due);
        let codes: Vec<String> = recheck_list(&c, RECHECK_DAYS)
            .expect("list")
            .iter()
            .map(|p| p.code.clone())
            .collect();
        assert_eq!(
            codes,
            vec!["U", "O"],
            "undated first, then oldest; the fresh one is absent"
        );
        confirm_products(&c, &[o.id], None).expect("confirm");
        assert_eq!(recheck_list(&c, RECHECK_DAYS).expect("l").len(), 1);
    }

    #[test]
    fn flags_remind_about_gaps() {
        let c = test_conn();
        let mut i = sample_input("IKEA", "G");
        i.category = "".into();
        i.width_mm = 0;
        i.height_mm = 0;
        i.depth_mm = 0;
        i.price = "0.10".into();
        let p = save_product(&c, &i, "manual").expect("p");
        for f in [
            "No size entered",
            "No product link",
            "No category",
            "Unusual price, please check",
        ] {
            assert!(p.flags.iter().any(|x| x == f), "{f}: {:?}", p.flags);
        }
        assert!(save_product(&c, &sample_input("IKEA", "OK"), "manual")
            .expect("ok")
            .flags
            .iter()
            .all(|f| f == "No product link"));
    }

    #[test]
    fn room_first_browsing_and_facets() {
        let c = test_conn();
        let mk = |code: &str, rooms: &[&str], cat: &str| {
            let mut i = sample_input("IKEA", code);
            i.room_types = rooms.iter().map(|s| s.to_string()).collect();
            i.category = cat.into();
            save_product(&c, &i, "manual").expect("save");
        };
        mk("K", &["kitchen"], "Worktops");
        mk("B", &["bathroom"], "Baths");
        mk("F", &["flooring"], "Laminate");
        mk("A", &[], "Handles");
        mk("KB", &["kitchen", "bathroom"], "Taps");
        let codes = |f: &dyn Fn(&mut ProductQuery)| {
            let mut q = ProductQuery::default();
            q.sort = "price-asc".into();
            f(&mut q);
            let mut v: Vec<String> = list_products(&c, &q)
                .expect("list")
                .iter()
                .map(|p| p.code.clone())
                .collect();
            v.sort();
            v
        };
        assert_eq!(
            codes(&|q| q.room_type = Some("kitchen".into())),
            vec!["A", "K", "KB"],
            "strict room plus any-room products"
        );
        assert_eq!(
            codes(&|q| {
                q.room_type = Some("kitchen".into());
                q.include_shared = true;
            }),
            vec!["A", "F", "K", "KB"],
            "project view adds flooring and general"
        );
        assert_eq!(
            codes(&|q| q.room_type = Some("flooring".into())),
            vec!["A", "F"]
        );
        assert_eq!(
            codes(&|q| q.verification = Some("verified".into())),
            Vec::<String>::new()
        );
        let f = facets(&c).expect("f");
        let n = |room: &str| {
            f.iter()
                .filter(|x| x.room == room)
                .map(|x| x.count)
                .sum::<i64>()
        };
        assert_eq!(
            (n("kitchen"), n("bathroom"), n("flooring"), n("")),
            (2, 2, 1, 1)
        );
    }

    #[test]
    fn duplicates_and_variants_are_found() {
        let c = test_conn();
        let mut a = sample_input("IKEA", "100.200.30");
        a.name = "Test cabinet door 600 mm".into();
        a.colour = "White".into();
        a.product_url = "https://www.example.co.uk/p/door-white/".into();
        save_product(&c, &a, "manual").expect("a");
        let idx = DupIndex::load(&c).expect("idx");
        let same_code = idx
            .check("IKEA", "100 200 30", "", "Anything", "", "")
            .expect("code");
        assert_eq!(same_code.kind, "same-code");
        assert!(
            idx.check("Wickes", "100.200.30", "", "Anything else", "", "")
                .is_none(),
            "codes are per supplier"
        );
        assert_eq!(
            idx.check(
                "Wickes",
                "X",
                "http://EXAMPLE.co.uk/p/door-white?x=1",
                "Unrelated",
                "",
                ""
            )
            .expect("link")
            .kind,
            "same-link"
        );
        let v = idx
            .check(
                "IKEA",
                "100.200.31",
                "",
                "Test cabinet door 600 mm",
                "Grey",
                "",
            )
            .expect("variant");
        assert_eq!(v.kind, "variant", "same name, different colour and code");
        assert!(idx
            .check(
                "IKEA",
                "100.200.31",
                "",
                "Completely different shelf",
                "",
                ""
            )
            .is_none());
        // Variants within a batch.
        let mut idx = idx;
        idx.add_batch_row("IKEA", "NEW-1", "", "Test wall unit 800 mm", "Oak", "");
        let b = idx
            .check("IKEA", "NEW-2", "", "Test wall unit 600 mm", "Black", "")
            .expect("batch variant");
        assert_eq!((b.kind.as_str(), b.product_id), ("variant", None));
        assert_eq!(
            variant_key("Door", "", ""),
            None,
            "one word is not enough to compare"
        );
        // Existing catalogue scan.
        let mut b2 = sample_input("IKEA", "100.200.31");
        b2.name = "Test cabinet door 600 mm".into();
        b2.colour = "Grey".into();
        save_product(&c, &b2, "manual").expect("b2");
        let g = catalogue_duplicates(&c).expect("groups");
        assert_eq!(g.len(), 1);
        assert_eq!((g[0].kind.as_str(), g[0].products.len()), ("variant", 2));
    }
}
