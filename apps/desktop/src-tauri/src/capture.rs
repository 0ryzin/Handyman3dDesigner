//! "Add to My Catalogue" from a retailer page the user is looking at in the Shop window.
//!
//! When the user presses the button, the Shop window hands over that one page: its address, title,
//! the structured product data the page publishes for search engines (schema.org JSON-LD and
//! OpenGraph tags), and its visible text. Nothing is fetched by the app and nothing happens in the
//! background. This module turns that into a candidate product for the user to check: structured
//! data first (most reliable), then the same local text reading used for pasted page text.
//! Missing values are left missing; nothing is invented. Everything starts as "Needs checking".

use crate::candidates::Candidate;
use crate::extract;
use crate::retailers::Retailer;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Captured {
    /// "product" (add to the catalogue) or "link" (use this page as a category link).
    pub kind: String,
    pub url: String,
    pub title: String,
    /// Contents of each `<script type="application/ld+json">`.
    pub json_ld: Vec<String>,
    /// Selected `<meta>` tags (og:*, product:*).
    pub meta: BTreeMap<String, String>,
    /// Visible page text (shortened by the page script).
    pub text: String,
}

/// What the structured data said.
#[derive(Debug, Default, PartialEq)]
pub struct Structured {
    pub name: String,
    pub code: String,
    pub brand: String,
    pub description: String,
    pub image: String,
    pub price: String,
    pub currency: String,
    pub availability: String,
    pub colour: String,
    pub material: String,
    pub width_mm: i64,
    pub height_mm: i64,
    pub depth_mm: i64,
}

fn text_of(v: &Value) -> String {
    match v {
        Value::String(s) => s.trim().to_string(),
        Value::Number(n) => n.to_string(),
        Value::Array(a) => a.first().map(text_of).unwrap_or_default(),
        Value::Object(o) => o
            .get("name")
            .or_else(|| o.get("@value"))
            .or_else(|| o.get("url"))
            .map(text_of)
            .unwrap_or_default(),
        _ => String::new(),
    }
}

fn is_type(v: &Value, t: &str) -> bool {
    match v.get("@type") {
        Some(Value::String(s)) => s == t,
        Some(Value::Array(a)) => a.iter().any(|x| x.as_str() == Some(t)),
        _ => false,
    }
}

/// Every object of type `Product` (or `ProductGroup`) anywhere in a JSON-LD document.
fn products(v: &Value, out: &mut Vec<Value>) {
    match v {
        Value::Array(a) => a.iter().for_each(|x| products(x, out)),
        Value::Object(o) => {
            if is_type(v, "Product") || is_type(v, "ProductGroup") {
                out.push(v.clone());
            }
            if let Some(g) = o.get("@graph") {
                products(g, out);
            }
            if let Some(m) = o.get("mainEntity") {
                products(m, out);
            }
        }
        _ => {}
    }
}

/// A schema.org QuantitativeValue (or plain "60 cm") in millimetres.
fn quantity_mm(v: &Value) -> i64 {
    let (num, unit) = match v {
        Value::Object(o) => (
            o.get("value").map(text_of).unwrap_or_default(),
            o.get("unitCode")
                .or_else(|| o.get("unitText"))
                .map(text_of)
                .unwrap_or_default(),
        ),
        other => {
            let t = text_of(other);
            let (n, u): (String, String) = t.chars().partition(|c| c.is_ascii_digit() || *c == '.');
            (n, u.trim().to_string())
        }
    };
    let Ok(n) = num.trim().parse::<f64>() else {
        return 0;
    };
    let mm = match unit.to_lowercase().as_str() {
        "cmt" | "cm" => n * 10.0,
        "mtr" | "m" => n * 1000.0,
        "mmt" | "mm" | "" => n,
        "inh" | "in" => n * 25.4,
        _ => return 0,
    };
    if mm > 0.0 && mm < 100_000.0 {
        mm.round() as i64
    } else {
        0
    }
}

fn availability_words(s: &str) -> String {
    let t = s.rsplit('/').next().unwrap_or(s);
    match t {
        "InStock" => "In stock".into(),
        "OutOfStock" => "Out of stock".into(),
        "PreOrder" => "Pre-order".into(),
        "BackOrder" => "Back order".into(),
        "LimitedAvailability" => "Limited availability".into(),
        "InStoreOnly" => "In store only".into(),
        "OnlineOnly" => "Online only".into(),
        "Discontinued" => "Discontinued".into(),
        "" => String::new(),
        other => other.to_string(),
    }
}

/// Reads the page's structured product data. The first Product found wins.
pub fn structured(cap: &Captured) -> Structured {
    let mut found = Vec::new();
    for raw in &cap.json_ld {
        if let Ok(v) = serde_json::from_str::<Value>(raw) {
            products(&v, &mut found);
        }
    }
    let mut s = Structured::default();
    if let Some(p) = found.first() {
        s.name = p.get("name").map(text_of).unwrap_or_default();
        s.code = ["sku", "mpn", "productID", "gtin13", "gtin"]
            .iter()
            .find_map(|k| p.get(*k).map(text_of).filter(|t| !t.is_empty()))
            .unwrap_or_default();
        s.brand = p.get("brand").map(text_of).unwrap_or_default();
        s.description = p.get("description").map(text_of).unwrap_or_default();
        s.image = p.get("image").map(text_of).unwrap_or_default();
        s.colour = p.get("color").map(text_of).unwrap_or_default();
        s.material = p.get("material").map(text_of).unwrap_or_default();
        s.width_mm = p.get("width").map(quantity_mm).unwrap_or(0);
        s.height_mm = p.get("height").map(quantity_mm).unwrap_or(0);
        s.depth_mm = p.get("depth").map(quantity_mm).unwrap_or(0);
        let offer = match p.get("offers") {
            Some(Value::Array(a)) => a.first().cloned(),
            Some(o @ Value::Object(_)) => Some(o.clone()),
            _ => None,
        };
        if let Some(o) = offer {
            s.price = o
                .get("price")
                .or_else(|| o.get("lowPrice"))
                .map(text_of)
                .unwrap_or_default();
            s.currency = o.get("priceCurrency").map(text_of).unwrap_or_default();
            s.availability =
                availability_words(&o.get("availability").map(text_of).unwrap_or_default());
        }
    }
    let m = |k: &str| cap.meta.get(k).cloned().unwrap_or_default();
    if s.name.is_empty() {
        s.name = m("og:title");
    }
    if s.image.is_empty() {
        s.image = m("og:image");
    }
    if s.price.is_empty() {
        s.price = m("product:price:amount");
        s.currency = m("product:price:currency");
    }
    if s.description.is_empty() {
        s.description = m("og:description");
    }
    s
}

/// The candidate product for this page, for the user to check before it is saved.
pub fn to_candidate(list: &[Retailer], cap: &Captured) -> Candidate {
    // The page text, read the same way as pasted text (retailer from the address, sizes, codes…).
    let block = format!("{}\n{}\n{}", cap.url, cap.title, cap.text);
    let mut c = extract::extract_page(list, &block, "");
    c.input.source = "shop".into();
    c.input.verification = "needs_checking".into();
    c.input.product_url = crate::util::check_https_url(&cap.url).unwrap_or_default();
    if !c.input.product_url.is_empty() {
        c.set("productUrl", "found");
    }
    let s = structured(cap);
    for (field, value) in [
        ("name", &s.name),
        ("code", &s.code),
        ("colour", &s.colour),
        ("material", &s.material),
    ] {
        if value.is_empty() {
            continue;
        }
        let slot = match field {
            "name" => &mut c.input.name,
            "code" => &mut c.input.code,
            "colour" => &mut c.input.colour,
            _ => &mut c.input.material,
        };
        *slot = value.clone();
        c.field_status.insert(field.into(), "found".into());
    }
    if !s.description.is_empty() {
        c.input.description = s.description.chars().take(2000).collect();
    }
    if !s.price.is_empty() {
        if s.currency.is_empty() || s.currency.eq_ignore_ascii_case("GBP") {
            c.input.price = s.price.clone();
            c.set("price", "found");
        } else {
            c.notes.push(format!(
                "The page gave the price in {}; only pounds are supported, so the price is left empty.",
                s.currency
            ));
            c.input.price.clear();
            c.set("price", "missing");
        }
    }
    for (field, v, slot) in [
        ("width", s.width_mm, &mut c.input.width_mm),
        ("height", s.height_mm, &mut c.input.height_mm),
        ("depth", s.depth_mm, &mut c.input.depth_mm),
    ] {
        if v > 0 {
            *slot = v;
            c.field_status.insert(field.into(), "found".into());
        }
    }
    if let Ok(img) = crate::util::check_https_url(&s.image) {
        if !img.is_empty() {
            c.input.image_url = img;
            c.set("image", "found");
        }
    }
    if c.input.image_url.is_empty() {
        c.set("image", "missing");
    }
    c.input.availability = s.availability.clone();
    let date = crate::util::today_iso();
    c.input.source_note = format!(
        "Added from the {} website on {date}{}",
        if c.input.retailer.is_empty() {
            "retailer's"
        } else {
            c.input.retailer.as_str()
        },
        if s.brand.is_empty() {
            String::new()
        } else {
            format!(" · brand {}", s.brand)
        }
    );
    if s.name.is_empty() && s.code.is_empty() {
        c.notes.push(
            "This page didn't include structured product details, so everything was read from its text. Please check each field."
                .into(),
        );
    }
    if c.input.price.trim().is_empty() {
        c.notes
            .push("No price was shown on the page. It's kept without a price.".into());
    }
    c.raw = cap.url.clone();
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::retailers::Retailer;

    fn list() -> Vec<Retailer> {
        crate::retailers::list(&crate::catalogue::test_conn()).expect("list")
    }

    /// TEST FIXTURE shaped like the schema.org data product pages publish. Not a real product.
    const FIXTURE_LD: &str = r#"{"@context":"https://schema.org","@graph":[{"@type":"BreadcrumbList"},
      {"@type":"Product","name":"TEST FIXTURE Base Unit 600mm","sku":"TF-600",
       "image":["https://example.invalid/img/tf600.jpg"],"brand":{"@type":"Brand","name":"Fixture Co"},
       "color":"Sage","width":{"@type":"QuantitativeValue","value":60,"unitCode":"CMT"},
       "height":{"@type":"QuantitativeValue","value":720,"unitCode":"MMT"},
       "offers":{"@type":"Offer","price":"89.00","priceCurrency":"GBP","availability":"https://schema.org/InStock"}}]}"#;

    #[test]
    fn structured_product_data_is_read_first_and_marked_found() {
        let cap = Captured {
            kind: "product".into(),
            url: "https://www.diy.com/departments/test-fixture/0000000000001_BQ.prd".into(),
            title: "Something else entirely".into(),
            json_ld: vec!["not json".into(), FIXTURE_LD.into()],
            meta: BTreeMap::new(),
            text: "TEST FIXTURE page text\nDepth: 575mm\n".into(),
        };
        let c = to_candidate(&list(), &cap);
        let i = &c.input;
        assert_eq!(i.retailer, "B&Q");
        assert_eq!(i.name, "TEST FIXTURE Base Unit 600mm");
        assert_eq!(i.code, "TF-600");
        assert_eq!(i.price, "89.00");
        assert_eq!((i.width_mm, i.height_mm), (600, 720), "cm converted to mm");
        assert_eq!(
            i.depth_mm, 575,
            "the page text fills what the data left out"
        );
        assert_eq!(i.image_url, "https://example.invalid/img/tf600.jpg");
        assert_eq!(i.availability, "In stock");
        assert_eq!(i.source, "shop");
        assert_eq!(
            i.verification, "needs_checking",
            "never verified automatically"
        );
        assert_eq!(
            c.field_status.get("price").map(String::as_str),
            Some("found")
        );
        assert!(i.source_note.contains("Fixture Co"));
    }

    #[test]
    fn nothing_is_invented_when_the_page_has_little() {
        let cap = Captured {
            kind: "product".into(),
            url: "https://www.howdens.com/kitchens/test-fixture-thing".into(),
            title: "TEST FIXTURE".into(),
            ..Default::default()
        };
        let c = to_candidate(&list(), &cap);
        assert_eq!(c.input.retailer, "Howdens");
        assert_eq!(c.input.price, "");
        assert!(c.input.image_url.is_empty());
        assert_eq!(
            c.field_status.get("image").map(String::as_str),
            Some("missing")
        );
        assert!(c.notes.iter().any(|n| n.contains("No price")));
    }

    #[test]
    fn other_currencies_are_not_turned_into_pounds_and_meta_tags_are_a_fallback() {
        let mut meta = BTreeMap::new();
        meta.insert("og:title".to_string(), "TEST FIXTURE Tap".to_string());
        meta.insert(
            "og:image".to_string(),
            "https://example.invalid/tap.jpg".to_string(),
        );
        meta.insert("product:price:amount".to_string(), "49".to_string());
        meta.insert("product:price:currency".to_string(), "EUR".to_string());
        let cap = Captured {
            kind: "product".into(),
            url: "https://www.ikea.com/gb/en/p/test-fixture-tap-12345678/".into(),
            meta,
            ..Default::default()
        };
        let c = to_candidate(&list(), &cap);
        assert_eq!(c.input.name, "TEST FIXTURE Tap");
        assert_eq!(c.input.image_url, "https://example.invalid/tap.jpg");
        assert_eq!(c.input.price, "");
        assert!(c.notes.iter().any(|n| n.contains("EUR")));
    }
}
