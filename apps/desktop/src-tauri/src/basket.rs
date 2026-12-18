//! The per-project basket: an internal shopping list with price snapshots.
//! It is not connected to any retailer's cart.

use crate::catalogue;
use crate::db;
use rusqlite::{params, Connection, Row};
use serde::Serialize;

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BasketItem {
    pub id: i64,
    pub project_id: i64,
    pub product_id: Option<i64>,
    pub retailer: String,
    pub name: String,
    pub code: String,
    pub product_url: String,
    pub image_file: String,
    pub width_mm: i64,
    pub height_mm: i64,
    pub depth_mm: i64,
    pub unit_price_pence: i64,
    pub currency: String,
    pub price_verified: String,
    pub quantity: i64,
    pub line_total_pence: i64,
    /// True when the catalogue price now differs from the price saved in the basket.
    pub price_changed: bool,
    pub current_price_pence: Option<i64>,
    /// Marked as already bought, or supplied (still part of the project's cost).
    pub supplied: bool,
    /// Where the unit price comes from: "checked" (read on the retailer's page on
    /// `price_verified`), "entered" (typed in by hand), "unconfirmed" or "none" (no price yet).
    pub price_status: String,
    /// The product's catalogue category (for subtotals), if it is still in the catalogue.
    pub category: String,
    /// How many of this product are placed in the project's room.
    pub placed: i64,
    /// A floor or wall material whose quantity follows the room's measurements.
    pub follows_room: bool,
    /// "product", "labour" or "manual" (an item typed in by hand).
    pub kind: String,
}

/// A product placed in the room that isn't in the basket yet.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PlacedOnly {
    pub catalogue_id: i64,
    pub shop_key: String,
    pub name: String,
    pub retailer: String,
    pub code: String,
    pub count: i64,
    pub price_pence: i64,
}

#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Basket {
    pub items: Vec<BasketItem>,
    pub item_count: i64,
    pub total_pence: i64,
    /// Lines not yet marked bought or supplied.
    pub to_buy_pence: i64,
    /// Totals by where the price came from (they add up to `total_pence`).
    pub checked_pence: i64,
    pub entered_pence: i64,
    pub unconfirmed_pence: i64,
    /// Lines with no price at all (they add nothing to the total).
    pub unpriced_lines: i64,
    /// Products in the room that aren't in the basket (not counted in the total).
    pub placed_only: Vec<PlacedOnly>,
    /// Labour lines, and everything else (products, materials, other items): they add up to the total.
    pub labour_pence: i64,
    pub materials_pence: i64,
}

const MAX_QTY: i64 = 9999;

fn es(e: rusqlite::Error) -> String {
    e.to_string()
}

fn row(r: &Row<'_>) -> rusqlite::Result<BasketItem> {
    let unit: i64 = r.get(11)?;
    let qty: i64 = r.get(14)?;
    let current: Option<i64> = r.get(15)?;
    let entered: bool = r.get::<_, i64>(17)? != 0;
    let source: Option<String> = r.get(18)?;
    let spec: Option<String> = r.get(19)?;
    let kind: String = r.get(22)?;
    let price_status = if unit == 0 {
        "none"
    } else if entered || kind != "product" {
        "entered"
    } else {
        match source.as_deref() {
            // Built-in products: only a price read on the retailer's own page counts as checked.
            Some("shop") => {
                let ok = spec
                    .as_deref()
                    .and_then(|j| serde_json::from_str::<crate::shop::ProductSpec>(j).ok())
                    .is_some_and(|sp| sp.status.get("price").is_some_and(|v| v == "verified"));
                if ok {
                    "checked"
                } else {
                    "unconfirmed"
                }
            }
            // Typed in or imported by the user.
            Some(_) => "entered",
            None => "unconfirmed",
        }
    };
    Ok(BasketItem {
        id: r.get(0)?,
        project_id: r.get(1)?,
        product_id: r.get(2)?,
        retailer: r.get(3)?,
        name: r.get(4)?,
        code: r.get(5)?,
        product_url: r.get(6)?,
        image_file: r.get(7)?,
        width_mm: r.get(8)?,
        height_mm: r.get(9)?,
        depth_mm: r.get(10)?,
        unit_price_pence: unit,
        currency: r.get(12)?,
        price_verified: r.get(13)?,
        quantity: qty,
        line_total_pence: unit * qty,
        price_changed: !entered && current.is_some_and(|c| c != unit),
        current_price_pence: current,
        supplied: r.get::<_, i64>(16)? != 0,
        price_status: price_status.into(),
        category: {
            let own: String = r.get(23)?;
            if own.is_empty() {
                r.get::<_, Option<String>>(20)?.unwrap_or_default()
            } else {
                own
            }
        },
        placed: 0,
        follows_room: r.get::<_, i64>(21)? != 0,
        kind: r.get(22)?,
    })
}

const SELECT: &str = "SELECT b.id, b.project_id, b.product_id, b.retailer, b.name, b.code, b.product_url, b.image_file,
        b.width_mm, b.height_mm, b.depth_mm, b.unit_price_pence, b.currency, b.price_verified, b.quantity, p.price_pence,
        b.supplied, b.price_entered, p.source, p.spec, p.category, b.follows_room, b.line_kind, b.line_category
    FROM basket_items b LEFT JOIN products p ON p.id = b.product_id";

/// The products placed in the project's room, counted by catalogue product (or Shop entry).
fn placed_counts(
    c: &Connection,
    project_id: i64,
) -> Vec<(i64, String, crate::products::SourceRef, i64)> {
    let items = crate::design::placed_items(c, project_id).unwrap_or_default();
    let mut out: Vec<(i64, String, crate::products::SourceRef, i64)> = Vec::new();
    for it in items {
        let Some(src) = it.config.source.clone() else {
            continue;
        };
        let mut id = src.catalogue_id;
        if id == 0 && !src.shop_key.is_empty() {
            id = c
                .query_row(
                    "SELECT id FROM products WHERE shop_key = ?1 ORDER BY id LIMIT 1",
                    params![src.shop_key],
                    |r| r.get(0),
                )
                .unwrap_or(0);
        }
        match out.iter_mut().find(|(i, k, _, _)| {
            (id > 0 && *i == id) || (id == 0 && !k.is_empty() && *k == src.shop_key)
        }) {
            Some(e) => e.3 += 1,
            None => out.push((id, src.shop_key.clone(), src, 1)),
        }
    }
    out
}

/// Keeps the basket in step with the room: every product placed in the room, and every floor or
/// wall product it uses (in the quantity the room needs), has a line that follows the room
/// (`follows_room`). Placing, removing or adding more of a product changes its line; a line no
/// longer in the room goes. Lines added or changed by hand (and labour) are left alone, and a
/// product that already has a hand-made line gets no second one, so nothing is counted twice.
fn sync_room(c: &Connection, project_id: i64) {
    let mut wanted: Vec<(i64, i64)> = Vec::new();
    let mut want = |id: i64, q: i64| match wanted.iter_mut().find(|w| w.0 == id) {
        Some(w) => w.1 += q,
        None => wanted.push((id, q)),
    };
    let catalogue_id = |key: &str| -> i64 {
        c.query_row(
            "SELECT id FROM products WHERE shop_key = ?1 ORDER BY id LIMIT 1",
            params![key],
            |r| r.get(0),
        )
        .ok()
        .or_else(|| crate::shop::add_to_catalogue(c, key).ok().map(|p| p.id))
        .unwrap_or(0)
    };
    for (id, key, _, n) in placed_counts(c, project_id) {
        let id = if id > 0 {
            id
        } else if !key.is_empty() {
            catalogue_id(&key)
        } else {
            0
        };
        if id > 0 {
            want(id, n);
        }
    }
    if let Ok(view) = crate::design::get(c, project_id) {
        if let Some(room) = view.room {
            for m in crate::materials::for_room(&room) {
                let id = catalogue_id(&m.key);
                if id > 0 && m.buy_qty > 0 {
                    want(id, m.buy_qty);
                }
            }
        }
    }
    let lines: Vec<(i64, Option<i64>, i64, bool)> = c
        .prepare("SELECT id, product_id, quantity, follows_room FROM basket_items WHERE project_id = ?1 AND line_kind = 'product'")
        .and_then(|mut st| st.query_map(params![project_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get::<_, i64>(3)? != 0)))?.collect::<Result<Vec<_>, _>>())
        .unwrap_or_default();
    for (line, pid, qty, follows) in &lines {
        if !follows {
            continue;
        }
        match pid.and_then(|p| wanted.iter().find(|w| w.0 == p)) {
            Some(w) if w.1 != *qty => {
                let _ = c.execute(
                    "UPDATE basket_items SET quantity = ?1 WHERE id = ?2",
                    params![w.1.min(MAX_QTY), line],
                );
            }
            Some(_) => {}
            None => {
                let _ = c.execute("DELETE FROM basket_items WHERE id = ?1", params![line]);
            }
        }
    }
    for (id, q) in wanted {
        if lines.iter().any(|l| l.1 == Some(id)) {
            continue;
        }
        if insert_item(c, project_id, id, q.clamp(1, MAX_QTY)).is_ok() {
            let _ = c.execute("UPDATE basket_items SET follows_room = 1 WHERE project_id = ?1 AND product_id = ?2", params![project_id, id]);
        }
    }
}

/// Brings material lines that follow the room up to date with the room's quantities.
#[allow(dead_code)]
fn sync_materials(c: &Connection, project_id: i64) {
    let lines: Vec<(i64, i64, String)> = c
        .prepare("SELECT b.id, b.quantity, COALESCE(p.shop_key, '') FROM basket_items b LEFT JOIN products p ON p.id = b.product_id WHERE b.project_id = ?1 AND b.follows_room = 1")
        .and_then(|mut st| st.query_map(params![project_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect::<Result<Vec<_>, _>>())
        .unwrap_or_default();
    if lines.is_empty() {
        return;
    }
    let Ok(view) = crate::design::get(c, project_id) else {
        return;
    };
    let Some(room) = view.room else { return };
    let mats = crate::materials::for_room(&room);
    for (id, qty, key) in lines {
        if let Some(m) = mats.iter().find(|m| m.key == key) {
            if m.buy_qty > 0 && m.buy_qty != qty {
                let _ = c.execute(
                    "UPDATE basket_items SET quantity = ?1 WHERE id = ?2",
                    params![m.buy_qty.min(MAX_QTY), id],
                );
            }
        }
    }
}

/// Adds a floor or wall material with the quantity the room needs; the line then follows the room.
pub fn add_material(
    c: &Connection,
    project_id: i64,
    product_id: i64,
    quantity: i64,
) -> Result<Basket, String> {
    let quantity = quantity.clamp(1, MAX_QTY);
    ensure_quantity(c, project_id, product_id, 1)?;
    c.execute(
        "UPDATE basket_items SET quantity = ?1, follows_room = 1 WHERE project_id = ?2 AND product_id = ?3",
        params![quantity, project_id, product_id],
    )
    .map_err(es)?;
    get_basket(c, project_id)
}

pub fn get_basket(c: &Connection, project_id: i64) -> Result<Basket, String> {
    sync_room(c, project_id);
    basket_now(c, project_id)
}

/// The basket as it is stored (without bringing it in step with the room first).
fn basket_now(c: &Connection, project_id: i64) -> Result<Basket, String> {
    let mut st = c
        .prepare(&format!(
            "{SELECT} WHERE b.project_id = ?1 ORDER BY b.added_at, b.id"
        ))
        .map_err(es)?;
    let mut items: Vec<BasketItem> = st
        .query_map(params![project_id], row)
        .map_err(es)?
        .collect::<Result<_, _>>()
        .map_err(es)?;
    let mut placed_only = Vec::new();
    for (id, key, src, n) in placed_counts(c, project_id) {
        match items
            .iter_mut()
            .find(|i| id > 0 && i.product_id == Some(id))
        {
            Some(i) => i.placed += n,
            None => {
                let price = if id > 0 {
                    c.query_row(
                        "SELECT price_pence FROM products WHERE id = ?1",
                        params![id],
                        |r| r.get(0),
                    )
                    .unwrap_or(0)
                } else {
                    crate::shop::items()
                        .iter()
                        .find(|e| e.key == key)
                        .map(|e| e.price_pence)
                        .unwrap_or(0)
                };
                placed_only.push(PlacedOnly {
                    catalogue_id: id,
                    shop_key: key,
                    name: src.name,
                    retailer: src.retailer,
                    code: src.code,
                    count: n,
                    price_pence: price,
                });
            }
        }
    }
    let sum = |f: &dyn Fn(&BasketItem) -> bool| {
        items
            .iter()
            .filter(|i| f(i))
            .map(|i| i.line_total_pence)
            .sum::<i64>()
    };
    Ok(Basket {
        item_count: items.iter().map(|i| i.quantity).sum(),
        total_pence: sum(&|_| true),
        to_buy_pence: sum(&|i| !i.supplied),
        checked_pence: sum(&|i| i.price_status == "checked"),
        entered_pence: sum(&|i| i.price_status == "entered"),
        unconfirmed_pence: sum(&|i| i.price_status == "unconfirmed"),
        unpriced_lines: items.iter().filter(|i| i.price_status == "none").count() as i64,
        labour_pence: sum(&|i| i.kind == "labour"),
        materials_pence: sum(&|i| i.kind != "labour"),
        placed_only,
        items,
    })
}

/// Makes sure the basket has at least `quantity` of a product (used for "add what's in the room":
/// it never adds a second line or double counts what is already there).
pub fn ensure_quantity(
    c: &Connection,
    project_id: i64,
    product_id: i64,
    quantity: i64,
) -> Result<Basket, String> {
    let have: Option<(i64, i64)> = c
        .query_row(
            "SELECT id, quantity FROM basket_items WHERE project_id = ?1 AND product_id = ?2",
            params![project_id, product_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .ok();
    match have {
        Some((_, q)) if q >= quantity => get_basket(c, project_id),
        Some((id, _)) => set_quantity(c, id, quantity),
        None => add_item(c, project_id, product_id, quantity),
    }
}

/// Adds labour or another item typed in by hand (not from the catalogue).
pub fn add_manual(
    c: &Connection,
    project_id: i64,
    kind: &str,
    name: &str,
    category: &str,
    unit_pence: i64,
    quantity: i64,
) -> Result<Basket, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Describe the item, for example “Fitting the bathroom suite”.".into());
    }
    if name.chars().count() > 200 {
        return Err("Keep the description under 200 characters.".into());
    }
    if !matches!(kind, "labour" | "manual") {
        return Err("Choose labour or another item.".into());
    }
    if !(0..=100_000_000).contains(&unit_pence) {
        return Err("The price must be between £0 and £1,000,000.".into());
    }
    if !(1..=MAX_QTY).contains(&quantity) {
        return Err(format!("The quantity must be between 1 and {MAX_QTY}."));
    }
    let exists: i64 = c
        .query_row(
            "SELECT COUNT(*) FROM projects WHERE id = ?1",
            params![project_id],
            |r| r.get(0),
        )
        .map_err(es)?;
    if exists == 0 {
        return Err("That project could not be found.".into());
    }
    let category = if category.trim().is_empty() {
        if kind == "labour" {
            "Labour"
        } else {
            "Other items"
        }
    } else {
        category.trim()
    };
    c.execute(
        "INSERT INTO basket_items (project_id, product_id, retailer, name, code, unit_price_pence, currency, price_verified, quantity, added_at, price_entered, line_kind, line_category)
         VALUES (?1, NULL, ?2, ?3, '', ?4, 'GBP', '', ?5, ?6, 1, ?7, ?8)",
        params![project_id, if kind == "labour" { "Labour" } else { "" }, name, unit_pence, quantity, db::now(), kind, category],
    )
    .map_err(es)?;
    get_basket(c, project_id)
}

/// Marks a line as bought or supplied (or back to still to buy).
pub fn set_supplied(c: &Connection, item_id: i64, supplied: bool) -> Result<Basket, String> {
    let project = project_of(c, item_id)?;
    c.execute(
        "UPDATE basket_items SET supplied = ?1 WHERE id = ?2",
        params![supplied as i64, item_id],
    )
    .map_err(es)?;
    get_basket(c, project)
}

/// Sets a line's unit price by hand (e.g. a trade price). It is shown as "entered by you".
pub fn set_price(c: &Connection, item_id: i64, pence: i64) -> Result<Basket, String> {
    if !(0..=100_000_000).contains(&pence) {
        return Err("The price must be between £0 and £1,000,000.".into());
    }
    let project = project_of(c, item_id)?;
    c.execute(
        "UPDATE basket_items SET unit_price_pence = ?1, price_entered = 1, price_verified = '' WHERE id = ?2",
        params![pence, item_id],
    )
    .map_err(es)?;
    get_basket(c, project)
}

/// Adds a product, or raises the quantity if it is already in this project's basket.
pub fn add_item(
    c: &Connection,
    project_id: i64,
    product_id: i64,
    quantity: i64,
) -> Result<Basket, String> {
    insert_item(c, project_id, product_id, quantity)?;
    get_basket(c, project_id)
}

fn insert_item(
    c: &Connection,
    project_id: i64,
    product_id: i64,
    quantity: i64,
) -> Result<(), String> {
    if !(1..=MAX_QTY).contains(&quantity) {
        return Err(format!("The quantity must be between 1 and {MAX_QTY}."));
    }
    let exists: i64 = c
        .query_row(
            "SELECT COUNT(*) FROM projects WHERE id = ?1",
            params![project_id],
            |r| r.get(0),
        )
        .map_err(es)?;
    if exists == 0 {
        return Err("That project could not be found.".into());
    }
    let p = catalogue::get_product(c, product_id)?;
    let existing: Option<(i64, i64)> = c
        .query_row(
            "SELECT id, quantity FROM basket_items WHERE project_id = ?1 AND product_id = ?2",
            params![project_id, product_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .ok();
    match existing {
        Some((id, q)) => {
            let nq = (q + quantity).min(MAX_QTY);
            c.execute(
                "UPDATE basket_items SET quantity = ?1 WHERE id = ?2",
                params![nq, id],
            )
            .map_err(es)?;
        }
        None => {
            c.execute(
                "INSERT INTO basket_items (project_id, product_id, retailer, name, code, product_url, image_file, width_mm, height_mm,
                    depth_mm, unit_price_pence, currency, price_verified, quantity, added_at)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15)",
                params![
                    project_id, p.id, p.retailer, p.name, p.code, p.product_url, p.image_file, p.width_mm, p.height_mm,
                    p.depth_mm, p.price_pence, p.currency, p.last_verified, quantity, db::now()
                ],
            )
            .map_err(es)?;
        }
    }
    Ok(())
}

fn project_of(c: &Connection, item_id: i64) -> Result<i64, String> {
    c.query_row(
        "SELECT project_id FROM basket_items WHERE id = ?1",
        params![item_id],
        |r| r.get(0),
    )
    .map_err(|_| "That basket item could not be found.".to_string())
}

pub fn set_quantity(c: &Connection, item_id: i64, quantity: i64) -> Result<Basket, String> {
    // Setting a quantity by hand stops a material line following the room.
    let _ = c.execute(
        "UPDATE basket_items SET follows_room = 0 WHERE id = ?1",
        params![item_id],
    );
    if !(1..=MAX_QTY).contains(&quantity) {
        return Err(format!("The quantity must be between 1 and {MAX_QTY}."));
    }
    let project = project_of(c, item_id)?;
    c.execute(
        "UPDATE basket_items SET quantity = ?1 WHERE id = ?2",
        params![quantity, item_id],
    )
    .map_err(es)?;
    get_basket(c, project)
}

pub fn remove_item(c: &Connection, item_id: i64) -> Result<Basket, String> {
    let project = project_of(c, item_id)?;
    // A line that follows the room comes back while the product is in the room.
    let follows: bool = c
        .query_row(
            "SELECT follows_room FROM basket_items WHERE id = ?1",
            params![item_id],
            |r| r.get::<_, i64>(0),
        )
        .map(|v| v != 0)
        .unwrap_or(false);
    if follows {
        let pid: Option<i64> = c
            .query_row(
                "SELECT product_id FROM basket_items WHERE id = ?1",
                params![item_id],
                |r| r.get(0),
            )
            .ok()
            .flatten();
        let in_room = placed_counts(c, project)
            .iter()
            .any(|(id, ..)| Some(*id) == pid && *id > 0);
        if in_room {
            return Err("This product is in the room, so it stays in the basket. Remove it from the room, or mark it as supplied if the customer already has it.".into());
        }
    }
    c.execute("DELETE FROM basket_items WHERE id = ?1", params![item_id])
        .map_err(es)?;
    get_basket(c, project)
}

/// Replaces the saved price of one line with the current catalogue price (the owner chooses this).
pub fn refresh_price(c: &Connection, item_id: i64) -> Result<Basket, String> {
    let project = project_of(c, item_id)?;
    let n = c
        .execute(
            "UPDATE basket_items SET
                unit_price_pence = (SELECT price_pence FROM products WHERE id = basket_items.product_id),
                price_verified = (SELECT last_verified FROM products WHERE id = basket_items.product_id),
                price_entered = 0
             WHERE id = ?1 AND product_id IS NOT NULL",
            params![item_id],
        )
        .map_err(es)?;
    if n == 0 {
        return Err(
            "This product is no longer in the catalogue, so its price can't be refreshed.".into(),
        );
    }
    get_basket(c, project)
}

pub fn clear(c: &Connection, project_id: i64) -> Result<Basket, String> {
    c.execute(
        "DELETE FROM basket_items WHERE project_id = ?1",
        params![project_id],
    )
    .map_err(es)?;
    get_basket(c, project_id)
}

pub fn basket_count(c: &Connection, project_id: i64) -> Result<i64, String> {
    c.query_row(
        "SELECT COALESCE(SUM(quantity),0) FROM basket_items WHERE project_id = ?1",
        params![project_id],
        |r| r.get(0),
    )
    .map_err(es)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::{sample_input, save_product, test_conn};

    fn setup() -> (Connection, i64, i64) {
        let c = test_conn();
        let proj = db::create_project(
            &c,
            None,
            Some(&db::ContactInput {
                name: "A".into(),
                ..Default::default()
            }),
            "Kitchen",
            "kitchen",
        )
        .expect("project")
        .id;
        let mut i = sample_input("IKEA", "P1");
        i.price = "10.50".into();
        let p = save_product(&c, &i, "manual").expect("product").id;
        (c, proj, p)
    }

    #[test]
    fn labour_and_typed_in_items_are_separate_lines_in_the_total() {
        let (c, proj, p) = setup();
        add_item(&c, proj, p, 2).expect("add");
        let b = add_manual(&c, proj, "labour", "Fitting the suite", "", 35000, 1).expect("labour");
        let b2 = add_manual(&c, proj, "manual", "Trade doors", "Doors", 4500, 4).expect("manual");
        assert_eq!(b.labour_pence, 35000);
        assert_eq!(
            (b2.labour_pence, b2.materials_pence, b2.total_pence),
            (35000, 2100 + 18000, 2100 + 18000 + 35000)
        );
        let l = b2
            .items
            .iter()
            .find(|i| i.kind == "labour")
            .expect("labour line");
        assert_eq!(
            (l.category.as_str(), l.price_status.as_str()),
            ("Labour", "entered")
        );
        assert!(add_manual(&c, proj, "labour", "  ", "", 100, 1).is_err());
    }

    #[test]
    fn adding_merges_and_totals_exactly() {
        let (c, proj, p) = setup();
        let b = add_item(&c, proj, p, 2).expect("add");
        assert_eq!((b.item_count, b.total_pence), (2, 2100));
        let b = add_item(&c, proj, p, 3).expect("add again");
        assert_eq!(b.items.len(), 1, "same product merges into one line");
        assert_eq!((b.items[0].quantity, b.total_pence), (5, 5250));
        let mut i2 = sample_input("Wickes", "P2");
        i2.price = "0.99".into();
        let p2 = save_product(&c, &i2, "manual").expect("p2").id;
        let b = add_item(&c, proj, p2, 3).expect("p2");
        assert_eq!(b.total_pence, 5250 + 297);
        assert_eq!(b.item_count, 8);
    }

    #[test]
    fn quantity_limits_and_editing() {
        let (c, proj, p) = setup();
        assert!(add_item(&c, proj, p, 0).is_err());
        assert!(add_item(&c, proj, p, 10_000).is_err());
        assert!(add_item(&c, 9999, p, 1).is_err(), "unknown project");
        assert!(add_item(&c, proj, 9999, 1).is_err(), "unknown product");
        let id = add_item(&c, proj, p, 1).expect("add").items[0].id;
        assert_eq!(set_quantity(&c, id, 4).expect("set").total_pence, 4200);
        assert!(set_quantity(&c, id, 0).is_err());
        assert!(set_quantity(&c, 9999, 1).is_err());
        assert_eq!(basket_count(&c, proj).expect("count"), 4);
        assert!(remove_item(&c, id).expect("remove").items.is_empty());
        assert!(remove_item(&c, id).is_err());
    }

    #[test]
    fn saved_prices_do_not_change_silently() {
        let (c, proj, p) = setup();
        add_item(&c, proj, p, 2).expect("add");
        let mut edit = sample_input("IKEA", "P1");
        edit.id = Some(p);
        edit.price = "12.00".into();
        save_product(&c, &edit, "manual").expect("price rise");
        let b = get_basket(&c, proj).expect("basket");
        assert_eq!(
            b.total_pence, 2100,
            "basket still uses the price it was added at"
        );
        assert!(b.items[0].price_changed);
        assert_eq!(b.items[0].current_price_pence, Some(1200));
        let b = refresh_price(&c, b.items[0].id).expect("refresh");
        assert_eq!(b.total_pence, 2400);
        assert!(!b.items[0].price_changed);
    }

    #[test]
    fn deleting_a_product_keeps_basket_lines_and_deleting_a_project_removes_them() {
        let (c, proj, p) = setup();
        let id = add_item(&c, proj, p, 1).expect("add").items[0].id;
        catalogue::delete_product(&c, p).expect("delete product");
        let b = get_basket(&c, proj).expect("basket");
        assert_eq!(b.items.len(), 1);
        assert_eq!(b.items[0].product_id, None);
        assert_eq!(b.items[0].name, "Test product P1");
        assert!(!b.items[0].price_changed);
        assert!(refresh_price(&c, id)
            .unwrap_err()
            .contains("no longer in the catalogue"));
        db::delete_project(&c, proj).expect("delete project");
        let n: i64 = c
            .query_row("SELECT COUNT(*) FROM basket_items", [], |r| r.get(0))
            .expect("count");
        assert_eq!(n, 0);
    }

    #[test]
    fn baskets_are_per_project_and_clearable() {
        let (c, proj, p) = setup();
        let other = db::create_project(
            &c,
            None,
            Some(&db::ContactInput {
                name: "B".into(),
                ..Default::default()
            }),
            "Bath",
            "bathroom",
        )
        .expect("p2")
        .id;
        add_item(&c, proj, p, 1).expect("a");
        add_item(&c, other, p, 7).expect("b");
        assert_eq!(get_basket(&c, proj).expect("a").item_count, 1);
        assert_eq!(get_basket(&c, other).expect("b").item_count, 7);
        assert!(clear(&c, other).expect("clear").items.is_empty());
        assert_eq!(get_basket(&c, proj).expect("a").item_count, 1);
    }
}
