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
    let image_url = r.as_ref().map(|r| r.image_url.clone()).unwrap_or_default();
    let fit = crate::products::from_catalogue(&as_product(i, &image_url));
    Ok(ShopEntry {
        item: i.clone(),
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
        image_url: r.as_ref().map(|r| r.image_url.clone()).unwrap_or_default(),
        availability: r.as_ref().map(|r| r.availability.clone()).unwrap_or_default(),
    };
    let p = catalogue::save_product(c, &input, "shop")?;
    catalogue::set_spec(c, p.id, &i.spec, &i.key)?;
    catalogue::get_product(c, p.id)
}

/// What was read from a product's page.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct PageRead {
    pub image_url: String,
    pub price_pence: i64,
    pub availability: String,
    pub problem: String,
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
    PageRead {
        image_url: if image.starts_with("https://") { image } else { String::new() },
        price_pence,
        availability: s.availability,
        problem: String::new(),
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
    // The retailer's own product-image servers.
    let hosts: &[&str] = if url.contains("ikea.com") {
        &["ikea.com/gb/en/images/products/", "ikea.com/global/assets/", "ikea.com/ext/ingkadam/"]
    } else if url.contains("diy.com") {
        &["media.diy.com/"]
    } else if url.contains("wickes.co.uk") {
        &["wickes.co.uk/medias/", "media.wickes.co.uk/", "wickes.co.uk/images/"]
    } else {
        &[]
    };
    if let Ok(re) = regex::Regex::new(r#"(?i)(?:https:)?(?://|\\/\\/)[a-z0-9.\-]+(?:/|\\/)[^"'\s<>)]+?\.(?:jpe?g|png|webp|avif)(?:\?[^"'\s<>)]*)?"#) {
        for m in re.find_iter(html) {
            let u = clean(m.as_str());
            if u.starts_with("https://") && hosts.iter().any(|h| u.contains(h)) && !u.contains("logo") && !u.contains("icon") {
                return u;
            }
        }
    }
    String::new()
}

/// Reads one product page (blocking). Never retries and never works round a refusal.
pub fn fetch(retailer: &str, url: &str) -> PageRead {
    if !hosts_ok(retailer, url) {
        return PageRead { problem: "That link isn't on the retailer's own website.".into(), ..Default::default() };
    }
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(15))
        .redirects(3)
        .user_agent(USER_AGENT)
        .build();
    match agent.get(url).set("Accept", "text/html").set("Accept-Language", "en-GB").call() {
        Ok(resp) => match resp.into_string() {
            Ok(html) => read_html(url, &html),
            Err(_) => PageRead { problem: "The page was too large or couldn't be read.".into(), ..Default::default() },
        },
        Err(ureq::Error::Status(code, _)) => PageRead {
            problem: match code {
                403 | 429 | 503 => format!(
                    "{retailer}'s website didn't let the app read this page (it may only allow web browsers). Open it in your browser to see the picture and price."
                ),
                404 | 410 => "The retailer's page has gone; the product may have been withdrawn.".into(),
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

/// The retailer and address to read for a Shop product.
pub fn page_of(key: &str) -> Result<(String, String), String> {
    let i = find(key)?;
    Ok((i.retailer.clone(), i.url.clone()))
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
            let complete = i.width_mm > 0 && i.height_mm > 0 && i.depth_mm > 0;
            if complete {
                assert_eq!(fit.status, "generated", "{}: {}", i.key, fit.message);
                let cfg = fit.config.expect("config");
                assert_eq!(cfg.kind, i.spec.kind, "{}", i.key);
                assert_eq!(cfg.width_mm, i.width_mm, "{}", i.key);
                assert!(!crate::products::generate(&cfg).is_empty(), "{}", i.key);
            } else {
                assert_eq!(fit.status, "needs-sizes", "{}", i.key);
            }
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
        // Pages without structured data: the picture is still found on the retailer's image server.
        let plain = read_html(
            "https://www.diy.com/departments/test-fixture/1_BQ.prd",
            r#"<html><img src="/icons/logo.png"><img src="https://media.diy.com/is/image/Kingfisher/TEST-FIXTURE_01c.jpg?wid=600"></html>"#,
        );
        assert_eq!(plain.image_url, "https://media.diy.com/is/image/Kingfisher/TEST-FIXTURE_01c.jpg?wid=600");
        let tw = read_html("https://www.wickes.co.uk/p/1", r#"<meta name="twitter:image" content="https://www.wickes.co.uk/medias/TEST-FIXTURE.jpg">"#);
        assert_eq!(tw.image_url, "https://www.wickes.co.uk/medias/TEST-FIXTURE.jpg");
        let blocked = read_html("https://www.diy.com/x", "<html><title>Access Denied</title></html>");
        assert!(blocked.problem.contains("only a person"), "{}", blocked.problem);
        let c = catalogue::test_conn();
        record(&c, "ik-malm-2-white", &r).expect("record");
        let e = get(&c, "ik-malm-2-white").expect("entry");
        assert_eq!(e.image_url, "https://www.ikea.com/test-fixture.jpg");
        assert!(!hosts_ok("IKEA", "https://example.com/p"));
    }
}
