//! Shop: the built-in catalogue of real retailer products.
//!
//! The products ship with the app (`data/starter-products.json`): each was checked by hand on the
//! retailer's own product page, and only facts are kept (name, code, link, sizes, colour, price on
//! the date checked, and the details needed to build it in the room — mounting, doors, drawers,
//! basin and so on). Each detail is marked verified, uncertain or missing.
//!
//! Pictures and current prices are read on the user's computer from that product's own page, one
//! page at a time and only when the user asks (opening a product, or pressing "Show photos"). The
//! reader sends an honest user agent, never retries round a refusal and never tries to get past a
//! sign-in, cookie wall or bot check: if a site refuses, the app says so. The picture is shown from
//! the retailer's site by its address; it is not downloaded or stored.

use std::collections::BTreeMap;
use std::sync::OnceLock;
use std::time::Duration;

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::catalogue::{self, Product, ProductInput};

/// The details used to build a product in the room, with how sure each one is.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct ProductSpec {
    /// Product generator kind (e.g. "vanityUnit").
    pub kind: String,
    pub mounting: String,
    pub basin: String,
    pub style: String,
    pub doors: u32,
    pub drawers: u32,
    pub door_style: String,
    pub handle: String,
    /// Nearest front colour in the app's palette.
    pub front: String,
    pub sanitary: String,
    /// The stated height includes a worktop (e.g. IKEA KNOXHULT).
    pub includes_worktop: bool,
    /// "included" when the product comes with a tap, "none" when it doesn't.
    pub tap: String,
    /// Shower tray waste position: "centre", "end" or "corner".
    pub waste: String,
    /// For floor and wall products: which surfaces it goes on ("floor", "wall").
    pub uses: Vec<String>,
    /// For floor and wall products: how the surface is drawn (pattern, sizes, colours).
    pub surface: serde_json::Value,
    /// Metal finish for frames, fittings and accessories (e.g. "metal.chrome").
    pub metal: String,
    /// Choices for the product type's options (e.g. a mirror's shape "round").
    pub options: BTreeMap<String, String>,
    /// Field → "verified", "uncertain" or "missing".
    pub status: BTreeMap<String, String>,
}

#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ShopItem {
    pub key: String,
    pub retailer: String,
    pub room: String,
    pub category: String,
    pub name: String,
    pub code: String,
    pub url: String,
    pub width_mm: i64,
    pub height_mm: i64,
    pub depth_mm: i64,
    /// Price seen on `checked_on` (0 = not shown).
    pub price_pence: i64,
    pub colour: String,
    #[serde(default)]
    pub finish: String,
    #[serde(default)]
    pub material: String,
    /// Written for this app (not copied from the retailer).
    pub summary: String,
    pub spec: ProductSpec,
    pub checked_on: String,
    #[serde(default)]
    pub note: String,
    /// The product's picture on the retailer's own image server, checked to belong to it (read
    /// from the product's page and fetched successfully on the build machine). Shown live, not stored.
    #[serde(default)]
    pub image_url: String,
    /// Products sold as versions of one product (sizes, colours, mountings) share a family.
    #[serde(default)]
    pub family: String,
    /// What makes this version different (e.g. "Quadrant 800 × 800").
    #[serde(default)]
    pub variant_label: String,
}

#[derive(Deserialize)]
struct StarterFile {
    items: Vec<ShopItem>,
}

/// One Shop product as the app shows it.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ShopEntry {
    #[serde(flatten)]
    pub item: ShopItem,
    /// Picture address read from the product's page (empty until read).
    pub image_url: String,
    /// Price read from the product's page later, if any (0 = not read).
    pub live_price_pence: i64,
    pub availability: String,
    /// When the page was last read (seconds), 0 = never.
    pub read_at: i64,
    /// Why the page couldn't be read, in plain words.
    pub read_problem: String,
    /// The My Catalogue product made from it, if added.
    pub catalogue_id: Option<i64>,
    /// "generated", "needs-sizes" or "catalogue-only".
    pub fit: String,
    pub fit_message: String,
    /// How it's built in the room (when it can be), and what was assumed.
    pub config: Option<crate::products::ProductConfig>,
    pub fit_notes: Vec<String>,
    /// What comes with it and what has to be bought separately (from what the retailer states).
    pub accessories: Vec<crate::accessories::Accessory>,
    /// Where it is listed within its category (see `taxonomy::subcategory`).
    pub subcategory: String,
    /// How sure the price is (confirmed / outdated / unconfirmed), when and where it was checked,
    /// and whether it includes VAT.
    pub price_status: crate::smartcheck::PriceStatus,
    /// How closely the 3D model follows the real product: "verified" (from the maker's own CAD or
    /// 3D files: none yet), "specification" (drawn to the retailer's stated sizes and options),
    /// or "approximation" (a size, option or pattern is missing or assumed).
    pub model_confidence: String,
    /// What makes it an approximation, in plain words (empty otherwise).
    pub model_note: String,
    /// For floors, walls, panels and worktops: how close the drawn texture is ("source-matched"
    /// from the user's own image, else "approximate"), and why. Empty for other products.
    pub texture_confidence: String,
    pub texture_note: String,
}

pub fn items() -> &'static [ShopItem] {
    static ITEMS: OnceLock<Vec<ShopItem>> = OnceLock::new();
    ITEMS.get_or_init(|| {
        serde_json::from_str::<StarterFile>(include_str!("../data/starter-products.json"))
            .map(|f| f.items)
            .unwrap_or_default()
    })
}

fn find(key: &str) -> Result<&'static ShopItem, String> {
    items()
        .iter()
        .find(|i| i.key == key)
        .ok_or_else(|| "That product is no longer in the Shop.".to_string())
}

/// A temporary catalogue product (not saved) so the room-compatibility check can run on a Shop item.
fn as_product(i: &ShopItem, image_url: &str) -> Product {
    let mut p = catalogue::blank_product();
    p.retailer = i.retailer.clone();
    p.category = i.category.clone();
    p.name = i.name.clone();
    p.code = i.code.clone();
    p.width_mm = i.width_mm;
    p.height_mm = i.height_mm;
    p.depth_mm = i.depth_mm;
    p.price_pence = i.price_pence;
    p.product_url = i.url.clone();
    p.colour = i.colour.clone();
    p.image_url = image_url.to_string();
    p.spec = Some(i.spec.clone());
    p.shop_key = i.key.clone();
    p
}

struct Refresh {
    image_url: String,
    price_pence: i64,
    availability: String,
    checked_at: i64,
    problem: String,
}

fn refresh_of(c: &Connection, key: &str) -> Result<Option<Refresh>, String> {
    c.query_row(
        "SELECT image_url, price_pence, availability, checked_at, problem FROM shop_refresh WHERE key = ?1",
        params![key],
        |r| {
            Ok(Refresh {
                image_url: r.get(0)?,
                price_pence: r.get(1)?,
                availability: r.get(2)?,
                checked_at: r.get(3)?,
                problem: r.get(4)?,
            })
        },
    )
    .optional()
    .map_err(|e| e.to_string())
}

fn catalogue_id(c: &Connection, i: &ShopItem) -> Result<Option<i64>, String> {
    c.query_row(
        "SELECT id FROM products WHERE shop_key = ?1 OR (retailer = ?2 AND code = ?3) ORDER BY id LIMIT 1",
        params![i.key, i.retailer, i.code],
        |r| r.get(0),
    )
    .optional()
    .map_err(|e| e.to_string())
}

fn entry(c: &Connection, i: &ShopItem) -> Result<ShopEntry, String> {
    let r = refresh_of(c, &i.key)?;
    let image_url = r.as_ref().map(|r| r.image_url.clone()).filter(|u| !u.is_empty()).unwrap_or_else(|| i.image_url.clone());
    let fit = crate::products::from_catalogue(&as_product(i, &image_url));
    // Shown in the plain categories (the same as the designer's product list).
    let (room, category, subcategory) = crate::taxonomy::shown(&i.room, &i.category, &i.spec.kind, &i.spec.style, &i.spec.mounting, &i.name);
    let mut item = i.clone();
    item.room = room;
    item.category = category;
    Ok(ShopEntry {
        item,
        image_url,
        live_price_pence: r.as_ref().map(|r| r.price_pence).unwrap_or(0),
        availability: r.as_ref().map(|r| r.availability.clone()).unwrap_or_default(),
        read_at: r.as_ref().map(|r| r.checked_at).unwrap_or(0),
        read_problem: r.as_ref().map(|r| r.problem.clone()).unwrap_or_default(),
        catalogue_id: catalogue_id(c, i)?,
        fit: fit.status,
        fit_message: fit.message,
        config: fit.config,
        fit_notes: fit.notes,
        accessories: crate::accessories::for_product(&i.spec.kind, &i.name, &i.summary, &i.spec.tap),
        subcategory,
        price_status: crate::smartcheck::price_status(Some(c), i, crate::smartcheck::today()),
        model_confidence: confidence(i).0,
        model_note: confidence(i).1,
        texture_confidence: crate::textures::class_for(Some(c), i).map(|x| x.0).unwrap_or_default(),
        texture_note: crate::textures::class_for(Some(c), i).map(|x| x.1).unwrap_or_default(),
    })
}

pub fn list(c: &Connection) -> Result<Vec<ShopEntry>, String> {
    items().iter().map(|i| entry(c, i)).collect()
}

pub fn get(c: &Connection, key: &str) -> Result<ShopEntry, String> {
    entry(c, find(key)?)
}

fn pounds(pence: i64) -> String {
    if pence <= 0 {
        String::new()
    } else {
        format!("{}.{:02}", pence / 100, pence % 100)
    }
}

/// Adds a Shop product to My Catalogue (or returns the catalogue product it already became).
/// Products already in the catalogue keep everything the user changed; only missing product
/// details and the link to the Shop entry are filled in.
pub fn add_to_catalogue(c: &Connection, key: &str) -> Result<Product, String> {
    let i = find(key)?;
    if let Some(id) = catalogue_id(c, i)? {
        let p = catalogue::get_product(c, id)?;
        if p.spec.is_none() || p.shop_key.is_empty() {
            catalogue::set_spec(c, id, p.spec.as_ref().unwrap_or(&i.spec), &i.key)?;
        }
        return catalogue::get_product(c, id);
    }
    let r = refresh_of(c, key)?;
    let live = r.as_ref().map(|r| r.price_pence).filter(|p| *p > 0);
    let mut note = format!(
        "From the Handyman 3D product list: checked on {}'s product page on {}.",
        i.retailer, i.checked_on
    );
    if !i.note.is_empty() {
        note.push(' ');
        note.push_str(&i.note);
    }
    let input = ProductInput {
        id: None,
        retailer: i.retailer.clone(),
        category: i.category.clone(),
        name: i.name.clone(),
        code: i.code.clone(),
        description: i.summary.clone(),
        width_mm: i.width_mm,
        height_mm: i.height_mm,
        depth_mm: i.depth_mm,
        price: pounds(live.unwrap_or(i.price_pence)),
        image_file: String::new(),
        product_url: i.url.clone(),
        colour: i.colour.clone(),
        finish: i.finish.clone(),
        last_verified: i.checked_on.clone(),
        model_ref: String::new(),
        room_types: vec![i.room.clone()],
        material: i.material.clone(),
        verification: "needs_checking".into(),
        image_rights: String::new(),
        source: "shop".into(),
        source_note: note,
        currency: "GBP".into(),
        image_url: r.as_ref().map(|r| r.image_url.clone()).filter(|u| !u.is_empty()).unwrap_or_else(|| i.image_url.clone()),
        availability: r.as_ref().map(|r| r.availability.clone()).unwrap_or_default(),
    };
    let p = catalogue::save_product(c, &input, "shop")?;
    catalogue::set_spec(c, p.id, &i.spec, &i.key)?;
    catalogue::get_product(c, p.id)
}

/// One product in the shared product library (what the designer, Shop and My Catalogue show).
/// A built-in product and the catalogue product made from it are the same entry.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct LibraryProduct {
    /// "shop:<key>" for built-in products, "cat:<id>" for products only in My Catalogue.
    pub id: String,
    pub shop_key: String,
    pub catalogue_id: Option<i64>,
    pub name: String,
    pub retailer: String,
    pub code: String,
    pub room: String,
    pub category: String,
    pub kind: String,
    pub width_mm: i64,
    pub height_mm: i64,
    pub depth_mm: i64,
    pub price_pence: i64,
    pub colour: String,
    pub image_url: String,
    pub image_file: String,
    pub url: String,
    pub fit: String,
    pub fit_message: String,
    pub config: Option<crate::products::ProductConfig>,
    pub spec: Option<ProductSpec>,
    /// Where it is listed within its category (the same as in the Shop).
    pub subcategory: String,
    /// Versions of one product (sizes, colours) share a family; `variant_label` says which this is.
    pub family: String,
    pub variant_label: String,
    /// When its price was last checked (yyyy-mm-dd), if known.
    pub checked_on: String,
}

/// Every product the app knows: the built-in list plus everything in My Catalogue, without
/// duplicates (a catalogue product made from a built-in one, or with the same retailer and code,
/// is shown once, with the user's catalogue details).
pub fn library(c: &Connection) -> Result<Vec<LibraryProduct>, String> {
    let catalogue = catalogue::list_products(c, &catalogue::ProductQuery::default())?;
    let mut used = std::collections::HashSet::new();
    let mut out = Vec::new();
    for i in items() {
        let linked = catalogue.iter().find(|p| p.shop_key == i.key || (p.retailer == i.retailer && p.code == i.code));
        let r = refresh_of(c, &i.key)?;
        let image = r.as_ref().map(|r| r.image_url.clone()).filter(|u| !u.is_empty()).unwrap_or_else(|| i.image_url.clone());
        let (fit, product) = match linked {
            Some(p) => {
                used.insert(p.id);
                let mut p = p.clone();
                if p.spec.is_none() {
                    p.spec = Some(i.spec.clone());
                }
                if p.shop_key.is_empty() {
                    p.shop_key = i.key.clone();
                }
                if p.image_url.is_empty() {
                    p.image_url = image.clone();
                }
                (crate::products::from_catalogue(&p), p)
            }
            None => {
                let p = as_product(i, &image);
                (crate::products::from_catalogue(&p), p)
            }
        };
        let shown = crate::taxonomy::shown(&i.room, &i.category, &i.spec.kind, &i.spec.style, &i.spec.mounting, &i.name);
        out.push(LibraryProduct {
            id: format!("shop:{}", i.key),
            shop_key: i.key.clone(),
            catalogue_id: linked.map(|p| p.id),
            name: product.name.clone(),
            retailer: product.retailer.clone(),
            code: product.code.clone(),
            room: shown.0,
            category: shown.1,
            kind: i.spec.kind.clone(),
            width_mm: product.width_mm,
            height_mm: product.height_mm,
            depth_mm: product.depth_mm,
            price_pence: product.price_pence,
            colour: product.colour.clone(),
            image_url: product.image_url.clone(),
            image_file: product.image_file.clone(),
            url: product.product_url.clone(),
            fit: fit.status,
            fit_message: fit.message,
            config: fit.config,
            spec: Some(product.spec.clone().unwrap_or_else(|| i.spec.clone())),
            subcategory: shown.2,
            family: i.family.clone(),
            variant_label: i.variant_label.clone(),
            checked_on: if product.last_verified.is_empty() { i.checked_on.clone() } else { product.last_verified.clone() },
        });
    }
    for p in catalogue.iter().filter(|p| !used.contains(&p.id)) {
        let fit = crate::products::from_catalogue(p);
        let room = p
            .room_types
            .first()
            .cloned()
            .or_else(|| crate::taxonomy::CATEGORIES.iter().find(|(_, cats)| cats.contains(&p.category.as_str())).map(|(r, _)| r.to_string()))
            .unwrap_or_else(|| "general".into());
        // The user's own products: older category names are shown in the plain ones too.
        let (kind, style, mounting) = p
            .spec
            .as_ref()
            .map(|sp| (sp.kind.clone(), sp.style.clone(), sp.mounting.clone()))
            .or_else(|| fit.config.as_ref().map(|c| (c.kind.clone(), c.style.clone(), String::new())))
            .unwrap_or_default();
        let (room, category, subcategory) = crate::taxonomy::shown(&room, &p.category, &kind, &style, &mounting, &p.name);
        out.push(LibraryProduct {
            id: format!("cat:{}", p.id),
            shop_key: p.shop_key.clone(),
            catalogue_id: Some(p.id),
            name: p.name.clone(),
            retailer: p.retailer.clone(),
            code: p.code.clone(),
            room,
            category,
            kind: fit.config.as_ref().map(|c| c.kind.clone()).unwrap_or_default(),
            width_mm: p.width_mm,
            height_mm: p.height_mm,
            depth_mm: p.depth_mm,
            price_pence: p.price_pence,
            colour: p.colour.clone(),
            image_url: p.image_url.clone(),
            image_file: p.image_file.clone(),
            url: p.product_url.clone(),
            fit: fit.status,
            fit_message: fit.message,
            subcategory,
            config: fit.config,
            spec: p.spec.clone(),
            family: String::new(),
            variant_label: String::new(),
            checked_on: p.last_verified.clone(),
        });
    }
    Ok(out)
}

/// What was read from a product's page.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct PageRead {
    /// The address the page was finally read from (after redirects), if read.
    pub final_url: String,
    pub image_url: String,
    pub price_pence: i64,
    pub availability: String,
    pub problem: String,
    /// The page's own title (used to check a built-in product's address points at that product).
    pub title: String,
}

const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) Handyman3DDesigner/0.1 (private use; reads one product page when asked)";

fn hosts_ok(retailer: &str, url: &str) -> bool {
    let host = url
        .strip_prefix("https://")
        .and_then(|r| r.split('/').next())
        .unwrap_or("")
        .to_lowercase();
    let allowed: &[&str] = match retailer {
        "B&Q" => &["diy.com"],
        "IKEA" => &["ikea.com"],
        "Wickes" => &["wickes.co.uk"],
        "Howdens" => &["howdens.com"],
        _ => &[],
    };
    allowed.iter().any(|h| host == *h || host.ends_with(&format!(".{h}")))
}

/// Pulls the picture, price and availability out of a product page's HTML (its structured
/// product data and share tags; nothing else on the page is kept).
pub fn read_html(url: &str, html: &str) -> PageRead {
    let lower = html.to_lowercase();
    let blocked = ["captcha", "access denied", "pardon our interruption", "are you a robot", "request unsuccessful"];
    let json_ld: Vec<String> = regex::Regex::new(r#"(?is)<script[^>]+application/ld\+json[^>]*>(.*?)</script>"#)
        .map(|re| re.captures_iter(html).map(|m| m[1].trim().to_string()).take(20).collect())
        .unwrap_or_default();
    let mut meta = BTreeMap::new();
    if let Ok(re) = regex::Regex::new(r#"(?is)<meta\s+[^>]*?(?:property|name)\s*=\s*["']((?:og|product):[a-z:_]+)["'][^>]*?content\s*=\s*["']([^"']*)["']"#) {
        for m in re.captures_iter(html) {
            meta.entry(m[1].to_lowercase()).or_insert_with(|| m[2].to_string());
        }
    }
    if let Ok(re) = regex::Regex::new(r#"(?is)<meta\s+[^>]*?content\s*=\s*["']([^"']*)["'][^>]*?(?:property|name)\s*=\s*["']((?:og|product):[a-z:_]+)["']"#) {
        for m in re.captures_iter(html) {
            meta.entry(m[2].to_lowercase()).or_insert_with(|| m[1].to_string());
        }
    }
    let fallback = image_fallback(url, html);
    if json_ld.is_empty() && meta.is_empty() && fallback.is_empty() {
        let problem = if blocked.iter().any(|b| lower.contains(b)) {
            "The retailer's website asked for a check that only a person in a web browser can do, so the app didn't read it. Open the page in your browser to see the picture and price."
        } else {
            "The page didn't include product details the app can read."
        };
        return PageRead { problem: problem.into(), ..Default::default() };
    }
    let cap = crate::capture::Captured {
        kind: "product".into(),
        url: url.into(),
        title: String::new(),
        json_ld,
        meta,
        text: String::new(),
    };
    let s = crate::capture::structured(&cap);
    let mut image = s.image.replace("&amp;", "&");
    if !image.starts_with("https://") {
        image = fallback;
    }
    let price_pence = if s.currency.is_empty() || s.currency.eq_ignore_ascii_case("GBP") {
        crate::util::parse_money(&s.price).unwrap_or(0)
    } else {
        0
    };
    let title = regex::Regex::new(r#"(?is)<title[^>]*>(.*?)</title>"#)
        .expect("regex")
        .captures(html)
        .map(|c| c[1].split_whitespace().collect::<Vec<_>>().join(" ").replace("&amp;", "&"))
        .unwrap_or_default();
    PageRead {
        final_url: String::new(),
        image_url: if image.starts_with("https://") { image } else { String::new() },
        price_pence,
        availability: s.availability,
        problem: String::new(),
        title,
    }
}

/// Other places a product page names its main picture: share tags, `image_src`, `itemprop`, and
/// finally the first picture on the retailer's own image server.
fn image_fallback(url: &str, html: &str) -> String {
    let clean = |u: &str| {
        let u = u.replace("&amp;", "&").replace("\\/", "/").replace("\\u002F", "/");
        if u.starts_with("//") { format!("https:{u}") } else { u }
    };
    let patterns = [
        r#"(?is)<meta\s+[^>]*?(?:property|name)\s*=\s*["'](?:twitter:image(?::src)?|og:image:secure_url)["'][^>]*?content\s*=\s*["']([^"']+)["']"#,
        r#"(?is)<link\s+[^>]*?rel\s*=\s*["']image_src["'][^>]*?href\s*=\s*["']([^"']+)["']"#,
        r#"(?is)itemprop\s*=\s*["']image["'][^>]*?(?:content|src|href)\s*=\s*["']([^"']+)["']"#,
    ];
    for p in patterns {
        if let Ok(re) = regex::Regex::new(p) {
            if let Some(m) = re.captures(html) {
                let u = clean(&m[1]);
                if u.starts_with("https://") {
                    return u;
                }
            }
        }
    }
    String::new()
}

/// Whether a picture address belongs to this product (never show a picture we can't tie to it).
pub fn image_matches(item: &ShopItem, image: &str) -> bool {
    let u = image.to_lowercase();
    if !u.starts_with("https://") {
        return false;
    }
    match item.retailer.as_str() {
        "IKEA" => {
            // IKEA product pictures are named after the product, e.g. ".../images/products/malm-chest-of-4-drawers-white__...".
            let first = item.name.split([' ', '/', ',']).next().unwrap_or("").to_lowercase();
            let first = first.replace('ä', "a").replace('å', "a").replace('ö', "o");
            u.contains("ikea.com") && u.contains("/images/products/") && !first.is_empty() && u.contains(&first)
        }
        "B&Q" => {
            let id = item.url.rsplit('/').next().unwrap_or("").trim_end_matches(".prd").trim_end_matches("_BQ").to_lowercase();
            (u.contains("media.diy.com") || u.contains("diy.com"))
                && (u.contains(&item.code.to_lowercase()) || (!id.is_empty() && u.contains(&id)))
        }
        "Wickes" => u.contains("wickes.co.uk") && u.contains(&item.code.to_lowercase()),
        _ => false,
    }
}

/// IKEA's short product address (`/gb/en/p/-<article>/`), which IKEA itself redirects to the
/// current page when a product's long address has changed.
pub fn ikea_short_url(url: &str) -> Option<String> {
    let last = url.trim_end_matches('/').rsplit('/').next()?;
    let digits: String = last.rsplit('-').next()?.chars().filter(|c| c.is_ascii_digit()).collect();
    let s_prefixed = last.rsplit('-').next()?.starts_with('s');
    if digits.len() == 8 {
        Some(format!("https://www.ikea.com/gb/en/p/-{}{digits}/", if s_prefixed { "s" } else { "" }))
    } else {
        None
    }
}

fn fetch_once(agent: &ureq::Agent, retailer: &str, url: &str) -> PageRead {
    match agent.get(url).set("Accept", "text/html").set("Accept-Language", "en-GB").call() {
        Ok(resp) => {
            let final_url = resp.get_url().to_string();
            match resp.into_string() {
                Ok(html) => PageRead { final_url, ..read_html(url, &html) },
                Err(_) => PageRead { problem: "The page was too large or couldn't be read.".into(), ..Default::default() },
            }
        }
        Err(ureq::Error::Status(code, _)) => PageRead {
            problem: match code {
                403 | 429 | 503 => format!(
                    "{retailer}'s website didn't let the app read this page (it refuses programs that aren't web browsers)."
                ),
                404 | 410 => format!("{retailer}'s website said the page isn't there (it may be withdrawn, or the site may be refusing programs)."),
                _ => format!("{retailer}'s website answered with an error ({code})."),
            },
            ..Default::default()
        },
        Err(_) => PageRead {
            problem: "The page couldn't be reached. Check the internet connection and try again.".into(),
            ..Default::default()
        },
    }
}

/// Reads one product page (blocking). Never works round a refusal; for IKEA, a product whose long
/// address has changed is looked up once by its article number.
pub fn fetch(retailer: &str, url: &str) -> PageRead {
    if !hosts_ok(retailer, url) {
        return PageRead { problem: "That link isn't on the retailer's own website.".into(), ..Default::default() };
    }
    // Howdens' terms don't allow its website content to be copied or stored, so the app never
    // reads its pages: Howdens products carry only the facts written into the catalogue.
    if retailer == "Howdens" {
        return PageRead {
            problem: "Howdens doesn't allow its website content to be reused, so the app shows only the facts. Open the page on Howdens' website to see pictures and prices.".into(),
            ..Default::default()
        };
    }
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(15))
        .redirects(3)
        .user_agent(USER_AGENT)
        .build();
    let first = fetch_once(&agent, retailer, url);
    if retailer == "IKEA" && first.image_url.is_empty() && first.problem.is_empty() {
        if let Some(short) = ikea_short_url(url) {
            let second = fetch_once(&agent, retailer, &short);
            if !second.image_url.is_empty() {
                return second;
            }
        }
    }
    first
}

pub fn record(c: &Connection, key: &str, r: &PageRead) -> Result<(), String> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    c.execute(
        "INSERT INTO shop_refresh (key, image_url, price_pence, availability, checked_at, problem)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT(key) DO UPDATE SET
           image_url = CASE WHEN excluded.image_url <> '' THEN excluded.image_url ELSE shop_refresh.image_url END,
           price_pence = CASE WHEN excluded.price_pence > 0 THEN excluded.price_pence ELSE shop_refresh.price_pence END,
           availability = CASE WHEN excluded.availability <> '' THEN excluded.availability ELSE shop_refresh.availability END,
           checked_at = excluded.checked_at,
           problem = excluded.problem",
        params![key, r.image_url, r.price_pence, r.availability, now, r.problem],
    )
    .map_err(|e| e.to_string())?;
    // A price read from the retailer's own page becomes the catalogue product's price, with the
    // date it was read (basket lines keep their saved price and show that it has changed).
    if r.price_pence > 0 {
        let today = crate::util::today_iso();
        c.execute("UPDATE products SET price_pence = ?1, last_verified = ?2 WHERE shop_key = ?3", params![r.price_pence, today, key])
            .map_err(|e| e.to_string())?;
    }
    // A catalogue product made from this entry gets the picture address if it has none.
    if !r.image_url.is_empty() {
        c.execute(
            "UPDATE products SET image_url = ?1 WHERE shop_key = ?2 AND image_url = ''",
            params![r.image_url, key],
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Reads a Shop product's page and keeps the picture only if it can be tied to that product.
pub fn read_item(key: &str) -> Result<PageRead, String> {
    let i = find(key)?;
    let mut r = fetch(&i.retailer, &i.url);
    // A price far from the one checked by hand is more likely a misread (e.g. a part or a
    // monthly figure) than a real change, so it isn't shown.
    let p = r.price_pence;
    if p > 0 && (p < 500 || (i.price_pence > 0 && (p * 2 < i.price_pence || p > i.price_pence * 3))) {
        r.price_pence = 0;
    }
    if !r.image_url.is_empty() && !image_matches(i, &r.image_url) {
        r.image_url.clear();
        if r.problem.is_empty() {
            r.problem = "The page's picture couldn't be matched to this product, so it isn't shown.".into();
        }
    }
    Ok(r)
}

/// The retailer and address to read for a Shop product.
pub fn page_of(key: &str) -> Result<(String, String), String> {
    let i = find(key)?;
    Ok((i.retailer.clone(), i.url.clone()))
}

/// How closely a product's 3D model follows the real thing (see `ShopEntry::model_confidence`).
/// No product has the maker's own CAD yet, so none is "verified"; one drawn from the retailer's
/// stated sizes and options is "specification"; anything with a missing or assumed size, option
/// or pattern is an "approximation", with the reasons.
pub fn confidence(i: &ShopItem) -> (String, String) {
    let st = &i.spec.status;
    let mut why: Vec<String> = Vec::new();
    for (k, word) in [("width", "width"), ("height", "height"), ("depth", "depth")] {
        match st.get(k).map(String::as_str) {
            Some("missing") => why.push(format!("{word} not given by the retailer")),
            Some("uncertain") => why.push(format!("{word} not confirmed")),
            _ => {}
        }
    }
    for (k, v) in st {
        if ["width", "height", "depth", "price", "colour"].contains(&k.as_str()) {
            continue;
        }
        match v.as_str() {
            "approximated" => why.push(format!("{} drawn from its description", k.to_lowercase())),
            "uncertain" | "missing" => why.push(format!("{} assumed", k.to_lowercase())),
            _ => {}
        }
    }
    if why.is_empty() {
        ("specification".into(), String::new())
    } else {
        ("approximation".into(), why.join("; "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_built_in_list_loads_and_every_product_is_complete() {
        let all = items();
        assert!(all.len() >= 40, "only {} products", all.len());
        let mut keys = std::collections::HashSet::new();
        for i in all {
            assert!(keys.insert(&i.key), "duplicate key {}", i.key);
            assert!(hosts_ok(&i.retailer, &i.url), "{} link is not on {}'s site: {}", i.key, i.retailer, i.url);
            assert!(!i.name.is_empty() && !i.code.is_empty(), "{}", i.key);
            assert!(crate::taxonomy::is_category(&i.room, &i.category), "{}: {} / {}", i.key, i.room, i.category);
            assert!(!i.checked_on.is_empty());
            if !i.image_url.is_empty() {
                assert!(image_matches(i, &i.image_url), "{}: picture {} doesn't match the product", i.key, i.image_url);
            }
            for (field, v) in [("width", i.width_mm), ("height", i.height_mm), ("depth", i.depth_mm)] {
                let st = i.spec.status.get(field).map(String::as_str).unwrap_or("");
                assert_eq!(st == "missing", v == 0, "{} {field} status {st} but value {v}", i.key);
            }
        }
    }

    #[test]
    fn shop_products_build_in_the_room_unless_a_size_is_missing() {
        for i in items() {
            let fit = crate::products::from_catalogue(&as_product(i, ""));
            // Mirrors and accessories without a depth are drawn at a typical depth (with a note).
            let thin = matches!(i.spec.kind.as_str(), "mirror" | "accessory");
            let complete = i.width_mm > 0 && i.height_mm > 0 && (i.depth_mm > 0 || thin);
            if matches!(i.spec.kind.as_str(), "integrated" | "panelTrim" | "kitchenTrim" | "ceilingLight" | "tap" | "showerKit" | "showerGlass") {
                assert_eq!(fit.status, "catalogue-only", "{}", i.key);
                continue;
            }
            // Sinks go on a worktop when their width and depth are known (the height is the bowl's depth).
            if i.spec.kind == "sink" {
                let sized = i.width_mm > 0 && i.depth_mm > 0;
                assert_eq!(fit.status, if sized { "generated" } else { "needs-sizes" }, "{}: {}", i.key, fit.message);
                continue;
            }
            if i.spec.kind == "surface" {
                assert_eq!(fit.status, "surface", "{}", i.key);
                assert!(i.spec.surface.get("kind").is_some(), "{} has no surface pattern", i.key);
                // Stone and concrete effects are drawn from their tones: without them the swatch can't be drawn.
                if i.spec.surface.get("kind").and_then(|k| k.as_str()) == Some("concrete") {
                    assert!(i.spec.surface.get("tones").and_then(|t| t.as_array()).is_some_and(|t| !t.is_empty()), "{} has no tones", i.key);
                }
                continue;
            }
            if complete {
                assert_eq!(fit.status, "generated", "{}: {}", i.key, fit.message);
                let cfg = fit.config.expect("config");
                assert_eq!(cfg.kind, i.spec.kind, "{}", i.key);
                assert_eq!(cfg.width_mm, i.width_mm, "{}", i.key);
                assert!(!crate::products::generate(&cfg).is_empty(), "{}", i.key);
                if i.depth_mm == 0 {
                    assert!(fit.notes.iter().any(|n| n.contains("doesn't give a depth")), "{}", i.key);
                }
                // A product's own option choices must be ones its type offers and that suit it.
                for (k, v) in i.spec.options.iter().filter(|(k, _)| !crate::options::MODEL_DETAILS.contains(&k.as_str())) {
                    let o = crate::options::for_config(&cfg);
                    let g = o.groups.iter().find(|g| &g.key == k).unwrap_or_else(|| panic!("{}: no option {k}", i.key));
                    assert_eq!(&g.value, v, "{}: option {k} ({})", i.key, g.changed);
                }
            } else {
                assert_eq!(fit.status, "needs-sizes", "{}", i.key);
            }
        }
    }

    #[test]
    fn every_front_layout_fits_and_matches_the_door_and_drawer_counts() {
        let mut n = 0;
        for e in items() {
            let Some(line) = e.spec.options.get("fronts") else { continue };
            let c0 = crate::catalogue::test_conn();
            let prod = add_to_catalogue(&c0, &e.key).expect("add");
            let cfg = crate::products::from_catalogue(&prod).config.expect("config");
            let cells = crate::fronts::layout(line, 0.0, cfg.width_mm as f64, 0.0, cfg.height_mm as f64 - 100.0).unwrap_or_else(|x| panic!("{}: {x}", e.key));
            assert_eq!(crate::fronts::counts(&cells), (cfg.doors, cfg.drawers), "{}: the layout's doors and drawers differ from the product's", e.key);
            let parts = crate::products::generate(&cfg);
            assert!(parts.iter().any(|p| p.name.starts_with("front")), "{}: the layout wasn't used", e.key);
            n += 1;
        }
        assert!(n >= 5, "{n}");
    }

    #[test]
    fn every_shop_product_can_be_added_to_the_catalogue() {
        let c = crate::catalogue::test_conn();
        for i in items() {
            add_to_catalogue(&c, &i.key).unwrap_or_else(|e| panic!("{}: {e}", i.key));
        }
    }

    #[test]
    fn adding_to_the_catalogue_keeps_details_and_does_not_duplicate() {
        let c = catalogue::test_conn();
        let key = "wk-malmo-600-dustgrey-fs";
        let p = add_to_catalogue(&c, key).expect("add");
        assert_eq!(p.code, "233178");
        assert_eq!(p.shop_key, key);
        assert_eq!(p.spec.as_ref().map(|s| s.drawers), Some(2));
        assert_eq!(p.source, "shop");
        let again = add_to_catalogue(&c, key).expect("again");
        assert_eq!(again.id, p.id);
        assert_eq!(get(&c, key).expect("entry").catalogue_id, Some(p.id));
        // In the room: a wall-hung or floor-standing vanity at its real size.
        let fit = crate::products::from_catalogue(&p);
        let cfg = fit.config.expect("config");
        assert_eq!((cfg.kind.as_str(), cfg.drawers, cfg.mounting.as_str()), ("vanityUnit", 2, "floor"));
        assert_eq!(cfg.source.as_ref().map(|s| s.code.as_str()), Some("233178"));
    }

    #[test]
    fn page_reading_takes_only_the_picture_price_and_availability() {
        // TEST FIXTURE page, not a real product.
        let html = r#"<html><head><meta property="og:image" content="https://example.invalid/x.jpg">
        <script type="application/ld+json">{"@type":"Product","name":"TEST FIXTURE","image":"https://www.ikea.com/test-fixture.jpg",
        "offers":{"price":"99.00","priceCurrency":"GBP","availability":"https://schema.org/InStock"}}</script></head></html>"#;
        let r = read_html("https://www.ikea.com/gb/en/p/test-fixture-1/", html);
        assert_eq!(r.image_url, "https://www.ikea.com/test-fixture.jpg");
        assert_eq!(r.price_pence, 9900);
        assert!(r.problem.is_empty());
        // Variants of one product are linked and each is a real product of its own.
        let trays: Vec<&ShopItem> = items().iter().filter(|i| i.family == "mira-flight-low").collect();
        assert_eq!(trays.len(), 3);
        assert!(trays.iter().all(|t| !t.variant_label.is_empty()));
        // A promotional picture elsewhere on the page is never taken for the product.
        let promo = read_html(
            "https://www.ikea.com/gb/en/p/test-fixture-1/",
            r#"<html><img src="https://www.ikea.com/ext/ingkadam/m/1/original/PH000.jpg"></html>"#,
        );
        assert!(promo.image_url.is_empty(), "{}", promo.image_url);
        let tw = read_html("https://www.wickes.co.uk/p/1", r#"<meta name="twitter:image" content="https://www.wickes.co.uk/medias/TEST-FIXTURE.jpg">"#);
        assert_eq!(tw.image_url, "https://www.wickes.co.uk/medias/TEST-FIXTURE.jpg");
        let blocked = read_html("https://www.diy.com/x", "<html><title>Access Denied</title></html>");
        assert!(blocked.problem.contains("only a person"), "{}", blocked.problem);
        let c = catalogue::test_conn();
        record(&c, "ik-malm-2-white", &r).expect("record");
        let e = get(&c, "ik-malm-2-white").expect("entry");
        assert_eq!(e.image_url, "https://www.ikea.com/test-fixture.jpg");
        assert!(!hosts_ok("IKEA", "https://example.com/p"));
        assert_eq!(ikea_short_url("https://www.ikea.com/gb/en/p/malm-chest-of-4-drawers-white-30403571/").as_deref(), Some("https://www.ikea.com/gb/en/p/-30403571/"));
        assert_eq!(ikea_short_url("https://www.ikea.com/gb/en/p/enhet-tvaellen-x-s29567714/").as_deref(), Some("https://www.ikea.com/gb/en/p/-s29567714/"));
        let malm = items().iter().find(|i| i.key == "ik-malm-2-white").expect("malm");
        assert!(image_matches(malm, "https://www.ikea.com/gb/en/images/products/malm-chest-of-2-drawers-white__0757253_pe749240_s5.jpg"));
        assert!(!image_matches(malm, "https://www.ikea.com/gb/en/images/products/strandmon-wing-chair-orange__0325450_pe517970_s5.jpg"));
        assert!(!image_matches(malm, "https://www.ikea.com/ext/ingkadam/m/1/original/PH000.jpg"));
    }

    /// Run on the Windows build machine: reads every built-in product's real page once (1.5 s
    /// apart) and fetches each picture without a referrer, printing what each retailer returned.
    #[test]
    #[ignore]
    fn live_retailer_probe() {
        let agent = ureq::AgentBuilder::new().timeout(Duration::from_secs(20)).redirects(3).user_agent(USER_AGENT).build();
        // H3D_PROBE_SINCE=2026-12-11 checks only products added or checked since that day.
        let since = std::env::var("H3D_PROBE_SINCE").unwrap_or_default();
        // H3D_PROBE_RETAILER=IKEA checks one retailer only (B&Q and Wickes refuse programs anyway).
        let only = std::env::var("H3D_PROBE_RETAILER").unwrap_or_default();
        for i in items().iter().filter(|i| (since.is_empty() || i.checked_on >= since) && (only.is_empty() || i.retailer == only)) {
            std::thread::sleep(Duration::from_millis(1200));
            let mut read = fetch(&i.retailer, &i.url);
            let (status, html, ld) = (0u16, String::new(), 0usize);
            // Shipped picture addresses are checked too.
            if read.image_url.is_empty() && !i.image_url.is_empty() {
                read.image_url = i.image_url.clone();
                read.problem = format!("(shipped picture) {}", read.problem);
            }
            let ok = !read.image_url.is_empty() && image_matches(i, &read.image_url);
            let (istatus, itype, ilen) = if read.image_url.is_empty() {
                (0, String::new(), 0)
            } else {
                match agent.get(&read.image_url).call() {
                    Ok(r) => {
                        let t = r.content_type().to_string();
                        let mut buf = Vec::new();
                        let _ = std::io::Read::read_to_end(&mut r.into_reader(), &mut buf);
                        (200, t, buf.len())
                    }
                    Err(ureq::Error::Status(c, _)) => (c, String::new(), 0),
                    Err(_) => (0, String::new(), 0),
                }
            };
            let final_url = read.final_url.clone();
            // Does the page's title carry the product's first name word (e.g. "STORKLINTA")?
            let word = i.name.split_whitespace().next().unwrap_or("").to_lowercase();
            let named = !read.title.is_empty() && read.title.to_lowercase().contains(&word);
            println!(
                "H3D-PROBE {}\t{}\tpage={} bytes={} ld={} final={:?}\ttitle={:?} named={}\timage={} matches={}\timage_status={} type={} bytes={}\tprice={} seen={} problem={:?}",
                i.key, i.retailer, status, html.len(), ld, final_url, read.title, named, read.image_url, ok, istatus, itype, ilen, read.price_pence, i.price_pence, read.problem
            );
        }
    }

    #[test]
    fn the_library_holds_every_product_once_without_visiting_shop() {
        let c = catalogue::test_conn();
        let before = library(&c).expect("library");
        assert_eq!(before.len(), items().len(), "all built-in products are there from the start");
        assert!(before.iter().any(|p| p.category == "Bathroom furniture" && p.fit == "generated" && p.config.is_some()));
        // Adding a built-in product to My Catalogue doesn't make a second entry.
        let added = add_to_catalogue(&c, "ik-malm-2-white").expect("add");
        let after = library(&c).expect("library");
        assert_eq!(after.len(), items().len());
        let malm = after.iter().find(|p| p.shop_key == "ik-malm-2-white").expect("malm");
        assert_eq!(malm.catalogue_id, Some(added.id));
        // A product typed into My Catalogue appears straight away.
        let mut input = catalogue::sample_input("Wickes", "OWN-1");
        input.name = "Own entry".into();
        input.category = "Base cabinets".into();
        input.room_types = vec!["kitchen".into()];
        catalogue::save_product(&c, &input, "manual").expect("save");
        let more = library(&c).expect("library");
        assert_eq!(more.len(), items().len() + 1);
        let own = more.iter().find(|p| p.code == "OWN-1").expect("own");
        assert_eq!(own.room, "kitchen");
        // Every built-in product is built by its own type's generator.
        for p in &more {
            if let Some(cfg) = &p.config {
                if !p.kind.is_empty() {
                    assert_eq!(cfg.kind, p.kind, "{}", p.name);
                }
            }
        }
    }

    #[test]
    fn model_confidence_is_honest() {
        // No product has the maker's own 3D files, so none may claim a verified model, and an
        // approximation always says why.
        for i in items() {
            let (c, why) = confidence(i);
            assert!(c == "specification" || c == "approximation", "{}", i.key);
            assert_eq!(c == "approximation", !why.is_empty(), "{}", i.key);
            if ["width", "height", "depth"].iter().any(|k| i.spec.status.get(*k).is_some_and(|v| v == "missing")) {
                assert_eq!(c, "approximation", "{}", i.key);
            }
        }
    }
}
