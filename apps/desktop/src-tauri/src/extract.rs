//! Local extraction of product details from text the owner pasted (page text or web addresses).
//! Nothing here touches the network. Every field says whether it was read from a labelled place
//! (`found`), inferred (`guessed`) or not found (`missing`); nothing is invented, and every
//! extracted row starts as "needs checking".

use crate::candidates::Candidate;
use crate::retailers::{self, Retailer};
use crate::taxonomy;
use crate::util;
use regex::Regex;
use std::collections::HashSet;
use std::sync::OnceLock;

macro_rules! re {
    ($p:expr) => {{
        static R: OnceLock<Regex> = OnceLock::new();
        R.get_or_init(|| Regex::new($p).expect("valid regex"))
    }};
}

#[derive(Debug, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Extracted {
    pub candidates: Vec<Candidate>,
    /// Lines or blocks that were skipped, with the reason.
    pub ignored: Vec<String>,
}

fn short(s: &str, n: usize) -> String {
    let t: String = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if t.chars().count() > n {
        format!("{}…", t.chars().take(n).collect::<String>())
    } else {
        t
    }
}

/// Splits pasted text into blocks at lines made only of `---`, `===`, `___`, `###` or `***`.
pub fn split_blocks(text: &str) -> Vec<String> {
    let sep = re!(r"^\s*(?:-{3,}|={3,}|_{3,}|#{3,}|\*{3,})\s*$");
    let mut blocks = Vec::new();
    let mut cur = String::new();
    for line in text.lines() {
        if sep.is_match(line) {
            if !cur.trim().is_empty() {
                blocks.push(std::mem::take(&mut cur));
            }
            cur.clear();
        } else {
            cur.push_str(line);
            cur.push('\n');
        }
    }
    if !cur.trim().is_empty() {
        blocks.push(cur);
    }
    blocks
}

fn find_urls(text: &str) -> Vec<String> {
    re!(r#"https?://[^\s<>"')\]]+"#)
        .find_iter(text)
        .map(|m| {
            m.as_str()
                .trim_end_matches(['.', ',', ';', ':'])
                .to_string()
        })
        .collect()
}

/// A product code read from a link, using what is known about each starting supplier's address
/// shapes. These shapes are assumptions from public link patterns and are always marked as guesses.
pub fn url_code(retailer: &str, url: &str) -> Option<String> {
    match retailer {
        "IKEA" => re!(r"-s?(\d{8})/?(?:[?#].*)?$").captures(url).map(|c| {
            let d = &c[1];
            format!("{}.{}.{}", &d[0..3], &d[3..6], &d[6..8])
        }),
        "Wickes" => re!(r"/p/(\d{4,})").captures(url).map(|c| c[1].to_string()),
        "B&Q" => re!(r"(\d{8,14})(?:_BQ)?(?:\.prd)?/?(?:[?#].*)?$")
            .captures(url)
            .map(|c| c[1].to_string()),
        _ => None,
    }
}

/// Howdens links carry the colour, the size and the code in the last part of the address, e.g.
/// `white-720mm-x-1000mm-x-575mm-ready-assembled-base-cabinet-rkc8272`. Howdens words the size as
/// height x width x depth. Returns (colour, height, width, depth, code).
pub fn howdens_slug(url: &str) -> Option<(String, i64, i64, i64, String)> {
    let path = url.split(['?', '#']).next()?.trim_end_matches('/');
    let seg = path.rsplit('/').next()?.to_lowercase();
    let c =
        re!(r"^([a-z][a-z-]*?)-(\d{2,4})mm-x-(\d{2,4})mm-x-(\d{2,4})mm-.*-([a-z]{2,4}\d{3,6})$")
            .captures(&seg)?;
    let n = |i: usize| c[i].parse::<i64>().ok();
    Some((
        c[1].replace('-', " "),
        n(2)?,
        n(3)?,
        n(4)?,
        c[5].to_uppercase(),
    ))
}

fn name_from_url(url: &str) -> Option<String> {
    let path = url.split(['?', '#']).next()?;
    let seg = path
        .trim_end_matches('/')
        .rsplit('/')
        .find(|s| s.chars().any(|c| c.is_alphabetic()) && s.contains('-'))?;
    let seg = seg.trim_end_matches(".html").trim_end_matches(".prd");
    let words: Vec<&str> = seg
        .split('-')
        .filter(|w| {
            !w.is_empty()
                && !(w.len() > 5 && w.chars().all(|c| c.is_ascii_digit()))
                && !(w.starts_with('s')
                    && w.len() == 9
                    && w[1..].chars().all(|c| c.is_ascii_digit()))
        })
        .collect();
    if words.is_empty() {
        return None;
    }
    let mut s = words.join(" ");
    if let Some(f) = s.get(0..1) {
        s = format!("{}{}", f.to_uppercase(), &s[1..]);
    }
    Some(s)
}

fn base_candidate(source: &str, note: &str, raw: &str) -> Candidate {
    // The pasted text is kept whole (up to a generous cap) so it can be inspected next to the extracted fields.
    let mut c = Candidate {
        raw: short(raw, 20_000),
        ..Candidate::default()
    };
    c.input.source = source.into();
    c.input.source_note = note.into();
    c.input.verification = "needs_checking".into();
    c.input.currency = "GBP".into();
    c
}

fn set_missing(c: &mut Candidate) {
    let i = &c.input;
    let checks = [
        ("retailer", i.retailer.is_empty()),
        ("name", i.name.is_empty()),
        ("code", i.code.is_empty()),
        ("price", i.price.is_empty()),
        ("width", i.width_mm == 0),
        ("height", i.height_mm == 0),
        ("depth", i.depth_mm == 0),
        ("category", i.category.is_empty()),
        ("colour", i.colour.is_empty()),
        ("material", i.material.is_empty()),
        ("finish", i.finish.is_empty()),
        ("productUrl", i.product_url.is_empty()),
    ];
    for (f, missing) in checks {
        if missing {
            c.field_status.insert(f.into(), "missing".into());
        }
    }
}

/// One candidate per distinct web address on the pasted lines.
pub fn from_urls(list: &[Retailer], text: &str, hint: &str) -> Extracted {
    let mut out = Extracted::default();
    let mut seen = HashSet::new();
    let hint = retailers::resolve(list, hint);
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let urls = find_urls(line);
        if urls.is_empty() {
            out.ignored
                .push(format!("Not a web address, skipped: “{}”", short(line, 60)));
            continue;
        }
        for url in urls {
            let key = util::url_key(&url);
            if !seen.insert(key) {
                out.ignored
                    .push(format!("Repeated link, skipped: {}", short(&url, 70)));
                continue;
            }
            let mut c = base_candidate("pasted-url", "Pasted web address", &url);
            c.input.product_url = url.clone();
            c.set("productUrl", "found");
            let host = retailers::host_of(&url);
            match retailers::by_host(list, &host) {
                Some(r) => {
                    c.input.retailer = r;
                    c.set("retailer", "found");
                }
                None => match &hint {
                    Some(r) => {
                        c.input.retailer = r.clone();
                        c.set("retailer", "guessed");
                        c.notes.push(format!("The link's site ({host}) isn't a known supplier; used “{r}” as chosen."));
                    }
                    None => c.notes.push(format!(
                        "{host} isn't a known supplier. Choose one, or add it under Suppliers."
                    )),
                },
            }
            if c.input.retailer == "Howdens" {
                if let Some((colour, h, w, d, code)) = howdens_slug(&url) {
                    c.input.code = code;
                    c.set("code", "guessed");
                    c.input.colour = colour
                        .split(' ')
                        .map(|w| {
                            let mut ch = w.chars();
                            ch.next()
                                .map(|f| f.to_uppercase().collect::<String>() + ch.as_str())
                                .unwrap_or_default()
                        })
                        .collect::<Vec<_>>()
                        .join(" ");
                    c.set("colour", "guessed");
                    c.input.height_mm = h;
                    c.input.width_mm = w;
                    c.input.depth_mm = d;
                    for f in ["height", "width", "depth"] {
                        c.set(f, "guessed");
                    }
                    c.notes.push("Colour, code and size were read from the link (Howdens words sizes as height x width x depth); check them against the page.".into());
                }
            }
            if c.input.code.is_empty() {
                if let Some(code) = url_code(&c.input.retailer, &url) {
                    c.input.code = code;
                    c.set("code", "guessed");
                    c.notes
                        .push("The code was read from the link; check it against the page.".into());
                }
            }
            if let Some(mut n) = name_from_url(&url) {
                // The code is its own field; don't leave it on the end of the name.
                let last = n.rsplit(' ').next().unwrap_or("").to_string();
                if !last.is_empty() && last.eq_ignore_ascii_case(&c.input.code) {
                    n.truncate(n.len() - last.len());
                    n = n.trim_end().to_string();
                }
                c.input.name = n;
                c.set("name", "guessed");
                c.notes
                    .push("The name was made from the link; check it against the page.".into());
            }
            c.notes.push(
                "Price and size are not in a link. Paste the page text, or type them in.".into(),
            );
            set_missing(&mut c);
            out.candidates.push(c);
        }
    }
    out
}

/// One candidate per pasted block of page text (blocks are separated by a line of `---`).
pub fn from_pages(list: &[Retailer], text: &str, hint: &str) -> Extracted {
    let mut out = Extracted::default();
    let mut seen = HashSet::new();
    for block in split_blocks(text) {
        let c = extract_page(list, &block, hint);
        if !c.input.product_url.is_empty() && !seen.insert(util::url_key(&c.input.product_url)) {
            out.ignored.push(format!(
                "Repeated product, skipped: “{}”",
                short(&c.input.name, 60)
            ));
            continue;
        }
        out.candidates.push(c);
    }
    out
}

const NAV_LINES: &[&str] = &[
    "skip to content",
    "skip to main content",
    "skip to navigation",
    "basket",
    "menu",
    "search",
    "sign in",
    "log in",
    "my account",
    "account",
    "home",
    "add to basket",
    "add to cart",
    "add to trolley",
    "click & collect",
    "wishlist",
    "save",
    "share",
    "print",
    "reviews",
    "write a review",
    "description",
    "product details",
    "specifications",
    "delivery",
    "returns",
    "in stock",
    "out of stock",
    "free delivery",
    "compare",
    "back",
    "close",
    "cookies",
];

fn is_junk_line(l: &str) -> bool {
    let t = l.to_lowercase();
    let t = t.trim_end_matches(':');
    t.chars().count() < 4
        || NAV_LINES.contains(&t)
        || t.starts_with('£')
        || t.starts_with("http")
        || re!(r"^[\d\s.,£/()-]+$").is_match(t)
        || re!(
            r"^(?:was|now|save|from|rrp|price|rated|\d+(?:\.\d+)? ?(?:out of|stars?|reviews?))\b"
        )
        .is_match(t)
        || (t.matches('›').count() + t.matches(" > ").count() + t.matches(" / ").count()) >= 1
        || t.ends_with(':')
}

fn clean_title(l: &str) -> String {
    let s = re!(r"\s+[|\u{2013}\u{2014}-]\s+(?:B&Q|Wickes|IKEA|Howdens)[^|]*$").replace(l, "");
    s.trim().to_string()
}

fn unit_number(num: &str, unit: &str) -> Option<i64> {
    util::parse_dimension_mm(&format!("{}{}", num.replace(',', "."), unit), "mm")
        .ok()
        .filter(|v| *v > 0)
}

#[derive(Default)]
struct Dims {
    width: Option<(i64, bool)>,
    height: Option<(i64, bool)>,
    depth: Option<(i64, bool)>,
}

fn put(
    slot: &mut Option<(i64, bool)>,
    v: i64,
    certain: bool,
    label: &str,
    notes: &mut Vec<String>,
) -> bool {
    match *slot {
        None => {
            *slot = Some((v, certain));
        }
        Some((old, _)) if old == v => {}
        Some((old, _)) => {
            notes.push(format!(
                "Two different {label} values were found ({old} mm and {v} mm); used the first."
            ));
            *slot = Some((old, false));
        }
    }
    true
}

/// Extracts what it can from one pasted page. `hint` is the supplier chosen in the paste screen.
pub fn extract_page(list: &[Retailer], block: &str, hint: &str) -> Candidate {
    let mut c = base_candidate("pasted-text", "Pasted page text", block);
    let lines: Vec<String> = block
        .lines()
        .map(|l| l.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|l| !l.is_empty())
        .collect();
    let lower = block.to_lowercase();

    // --- link and supplier
    let urls = find_urls(block);
    let known_url = urls
        .iter()
        .find(|u| retailers::by_host(list, &retailers::host_of(u)).is_some());
    if let Some(u) = known_url.or(urls.first()) {
        c.input.product_url = u.clone();
        c.set("productUrl", "found");
    }
    if let Some(r) = known_url.and_then(|u| retailers::by_host(list, &retailers::host_of(u))) {
        c.input.retailer = r;
        c.set("retailer", "found");
    } else if let Some(r) = retailers::resolve(list, hint) {
        c.input.retailer = r;
        c.set("retailer", "found");
    } else if let Some(r) = list.iter().find(|r| {
        let k = r.name.to_lowercase();
        k.len() >= 3 && lower.contains(&k)
    }) {
        c.input.retailer = r.name.clone();
        c.set("retailer", "guessed");
        c.notes.push(format!(
            "The supplier “{}” was guessed from the text.",
            r.name
        ));
    }

    // --- price
    let price_re = re!(r"£\s?(\d{1,3}(?:,\d{3})+(?:\.\d{1,2})?|\d+(?:\.\d{1,2})?)");
    let skip_before = [
        "was",
        "save",
        "saving",
        "rrp",
        "delivery",
        "spend",
        "over",
        "off",
        "trade",
        "finance",
        "per month",
        "/month",
        "p/m",
        "worth",
        "from",
    ];
    let mut prices: Vec<(String, bool)> = Vec::new();
    for line in &lines {
        for m in price_re.captures_iter(line) {
            let whole = m.get(0).map(|x| x.start()).unwrap_or(0);
            let end = m.get(0).map(|x| x.end()).unwrap_or(0);
            let before_all = line[..whole].to_lowercase();
            let before: String = before_all
                .chars()
                .rev()
                .take(22)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect();
            let after: String = line[end..].to_lowercase().chars().take(18).collect();
            if skip_before
                .iter()
                .any(|w| before.trim_end().ends_with(w) || before.contains(&format!("{w} ")))
                && !before.contains("now")
            {
                continue;
            }
            if after.trim_start().starts_with("off") || after.contains("per month") {
                continue;
            }
            let per_unit = after.contains("m²")
                || after.contains("m2")
                || after.contains("per m")
                || after.contains("/m")
                || after.contains("sq");
            let n = m[1].replace(',', "");
            if !prices.iter().any(|(p, _)| *p == n) {
                prices.push((n, per_unit));
            }
        }
    }
    let chosen = prices.iter().find(|p| !p.1).or(prices.first()).cloned();
    if let Some((p, per_unit)) = chosen.as_ref() {
        c.input.price = p.clone();
        if prices.len() == 1 && !per_unit {
            c.set("price", "found");
        } else {
            c.set("price", "guessed");
            if prices.len() > 1 {
                let all: Vec<String> = prices.iter().map(|(p, _)| format!("£{p}")).collect();
                c.notes.push(format!("Several prices were found ({}); used the first one that is not a per-unit price. Check which is the current price.", all.join(", ")));
            }
            if *per_unit {
                c.notes.push("This looks like a price per square metre or per length, not for one item. Check the price for what you would buy.".into());
            }
        }
    } else if block.contains('$') || block.contains('€') {
        c.input.currency = if block.contains('€') {
            "EUR".into()
        } else {
            "USD".into()
        };
        c.notes
            .push("The prices on this page are not in pounds, which isn't supported yet.".into());
    }

    // --- code
    let label = re!(
        r"(?i)\b(?:(?:product|item|article|model|part|catalogue|stock)\s*(?:code|number|no\.?|ref(?:erence)?)|sku)\b\s*[:#\-]?\s*(.*)$"
    );
    let code_shape = re!(r"^[A-Za-z0-9][A-Za-z0-9\-./]{2,40}$");
    'codes: for (i, line) in lines.iter().enumerate() {
        if let Some(m) = label.captures(line) {
            let rest = m[1].trim().to_string();
            let candidate = if rest.is_empty() {
                lines.get(i + 1).cloned().unwrap_or_default()
            } else {
                rest
            };
            let token = candidate
                .split_whitespace()
                .next()
                .unwrap_or("")
                .trim_end_matches([',', ';', '.'])
                .to_string();
            if code_shape.is_match(&token) && token.chars().any(|ch| ch.is_ascii_digit()) {
                c.input.code = token;
                c.set("code", "found");
                break 'codes;
            }
        }
    }
    if c.input.code.is_empty() {
        if let Some(m) = re!(r"\b\d{3}\.\d{3}\.\d{2}\b").find(block) {
            c.input.code = m.as_str().to_string();
            c.set("code", "guessed");
            c.notes
                .push("The code looks like an article number found in the text; check it.".into());
        }
    }
    if c.input.code.is_empty() {
        if let Some(code) = url_code(&c.input.retailer, &c.input.product_url) {
            c.input.code = code;
            c.set("code", "guessed");
            c.notes
                .push("The code was read from the link; check it against the page.".into());
        }
    }

    // --- breadcrumb
    let mut crumbs: Vec<String> = Vec::new();
    for l in &lines {
        let n = l.matches('›').count() + l.matches(" > ").count() + l.matches(" / ").count();
        if n >= 1 && !l.starts_with("http") {
            crumbs = l
                .split(['›', '>', '/'])
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("home"))
                .collect();
            if !crumbs.is_empty() {
                break;
            }
        }
    }

    // --- name
    let name_line = lines
        .iter()
        .find(|l| !is_junk_line(l) && l.chars().count() <= 150);
    if let Some(n) = name_line {
        c.input.name = clean_title(n);
        c.set("name", "guessed");
    } else if let Some(n) = name_from_url(&c.input.product_url) {
        c.input.name = n;
        c.set("name", "guessed");
        c.notes
            .push("No product name was found in the text; made one from the link.".into());
    }

    // --- dimensions
    let mut d = Dims::default();
    let mut notes: Vec<String> = Vec::new();
    let labelled = re!(
        r"(?i)\b(width|height|depth|length|thickness|diameter)\b\s*(?:\([^)]*\))?\s*[:\-]?\s*(\d+(?:[.,]\d+)?)\s*(mm|cm|m)\b"
    );
    let mut extra: Vec<String> = Vec::new();
    for m in labelled.captures_iter(block) {
        let Some(v) = unit_number(&m[2], &m[3]) else {
            continue;
        };
        let which = m[1].to_lowercase();
        let placed = match which.as_str() {
            "width" => put(&mut d.width, v, true, "width", &mut notes),
            "height" => put(&mut d.height, v, true, "height", &mut notes),
            "depth" => put(&mut d.depth, v, true, "depth", &mut notes),
            "thickness" => d.depth.is_none() && put(&mut d.depth, v, false, "depth", &mut notes),
            "length" => {
                (d.width.is_none() && put(&mut d.width, v, false, "width", &mut notes))
                    || (d.depth.is_none() && put(&mut d.depth, v, false, "depth", &mut notes))
            }
            _ => d.width.is_none() && put(&mut d.width, v, false, "width", &mut notes),
        };
        if !placed {
            extra.push(format!("{} {} mm", m[1].to_lowercase(), v));
        }
    }
    if d.width.is_none() && d.height.is_none() && d.depth.is_none() {
        let triple = re!(
            r"(\d+(?:[.,]\d+)?)\s*(?:x|×)\s*(\d+(?:[.,]\d+)?)\s*(?:x|×)\s*(\d+(?:[.,]\d+)?)\s*(mm|cm|m)\b"
        );
        if let Some(m) = triple.captures(block) {
            let (st, en) = (
                m.get(0).map(|x| x.start()).unwrap_or(0),
                m.get(0).map(|x| x.end()).unwrap_or(0),
            );
            let window = &block
                [floor_boundary(block, st.saturating_sub(60))..floor_boundary(block, en + 60)];
            let order = re!(r"(?i)\b(w|h|d|l|width|height|depth|length)\s*[x×]\s*(w|h|d|l|width|height|depth|length)\s*[x×]\s*(w|h|d|l|width|height|depth|length)\b").captures(&window);
            let vals = [
                unit_number(&m[1], &m[4]),
                unit_number(&m[2], &m[4]),
                unit_number(&m[3], &m[4]),
            ];
            let slots: [char; 3] = match &order {
                Some(o) => {
                    let f = |s: &str| s.chars().next().unwrap_or('w').to_ascii_lowercase();
                    [f(&o[1]), f(&o[2]), f(&o[3])]
                }
                None => ['w', 'h', 'd'],
            };
            let certain = order.is_some();
            if let [Some(a), Some(b), Some(cc)] = vals {
                for (ch, v) in slots.iter().zip([a, b, cc]) {
                    match ch {
                        'w' => d.width = Some((v, certain)),
                        'h' => d.height = Some((v, certain)),
                        'd' | 'l' => {
                            if *ch == 'l' && d.width.is_none() {
                                d.width = Some((v, certain));
                            } else {
                                d.depth = Some((v, certain));
                            }
                        }
                        _ => {}
                    }
                }
                if !certain {
                    notes.push("A size like “a × b × c” had no labels; it was read as width × height × depth. Check the order.".into());
                }
            }
        } else if re!(r"(\d+(?:[.,]\d+)?)\s*(?:x|×)\s*(\d+(?:[.,]\d+)?)\s*(mm|cm|m)\b")
            .is_match(block)
        {
            notes.push(
                "A size with only two numbers was found without labels. Enter the sizes by hand."
                    .into(),
            );
        }
    }
    for (slot, field, target) in [
        (&d.width, "width", 0),
        (&d.height, "height", 1),
        (&d.depth, "depth", 2),
    ] {
        if let Some((v, certain)) = slot {
            match target {
                0 => c.input.width_mm = *v,
                1 => c.input.height_mm = *v,
                _ => c.input.depth_mm = *v,
            }
            c.set(field, if *certain { "found" } else { "guessed" });
        }
    }
    if !extra.is_empty() {
        notes.push(format!(
            "Other sizes on the page were not used: {}.",
            extra.join(", ")
        ));
    }
    c.notes.extend(notes);

    // --- colour, material, finish
    let kv = re!(r"(?i)^(?:[a-z]+ )?(colour|color|material|finish)\s*[:\-]\s*(.{1,60})$");
    let bare = re!(r"(?i)^(?:[a-z]+ )?(colour|color|material|finish)$");
    for (i, l) in lines.iter().enumerate() {
        let (key, val) = if let Some(m) = kv.captures(l) {
            (m[1].to_lowercase(), m[2].trim().to_string())
        } else if let Some(m) = bare.captures(l) {
            match lines.get(i + 1) {
                Some(next) if next.chars().count() <= 60 && !next.ends_with(':') => {
                    (m[1].to_lowercase(), next.clone())
                }
                _ => continue,
            }
        } else {
            continue;
        };
        let (field, slot) = match key.as_str() {
            "colour" | "color" => ("colour", &mut c.input.colour),
            "material" => ("material", &mut c.input.material),
            _ => ("finish", &mut c.input.finish),
        };
        if slot.is_empty() {
            *slot = val;
            c.field_status.insert(field.into(), "found".into());
        }
    }

    // --- category and room
    let title = format!("{} {}", c.input.name, crumbs.join(" "));
    match taxonomy::guess(&title) {
        Some((room, cat)) => {
            c.input.room_types = vec![room.to_string()];
            c.set("roomTypes", "guessed");
            if !cat.is_empty() {
                c.input.category = cat.to_string();
                c.set("category", "guessed");
            }
        }
        None => {}
    }
    if c.input.category.is_empty() {
        if let Some(last) = crumbs
            .iter()
            .rev()
            .find(|s| !s.eq_ignore_ascii_case(&c.input.name))
        {
            c.input.category = last.clone();
            c.set("category", "guessed");
        }
    }
    set_missing(&mut c);
    if c.input.room_types.is_empty() {
        c.set("roomTypes", "missing");
    }
    c
}

fn floor_boundary(s: &str, mut i: usize) -> usize {
    i = i.min(s.len());
    while i > 0 && !s.is_char_boundary(i) {
        i -= 1;
    }
    i
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::test_conn;

    fn list() -> Vec<Retailer> {
        retailers::list(&test_conn()).expect("suppliers")
    }

    // TEST FIXTURES: invented text in the general shape of a product page. Not real products.
    const FIXTURE_A: &str = "Skip to content\nBasket\nHome › Kitchens › Worktops › Laminate worktops\nTEST FIXTURE Oak Effect Worktop 3000mm\nProduct code: 999001\nWas £120.00\nNow £89.50\nSave £30.50\nWidth: 600 mm\nThickness: 38 mm\nLength: 3000 mm\nColour: Oak\nMaterial: Laminate\nFinish: Matt\nhttps://www.wickes.co.uk/TEST-FIXTURE-Oak-Worktop/p/999001\n";
    const FIXTURE_B: &str = "TEST FIXTURE Wall Shelf\nArticle number\n123.456.78\n£12.99\nWidth: 80 cm\nDepth: 20 cm\nHeight: 3 cm\nWhite\nhttps://www.ikea.com/gb/en/p/test-fixture-wall-shelf-12345678/\n";
    const FIXTURE_C: &str = "TEST FIXTURE Base Unit\nSKU: TF-BASE-600\n£149\nDimensions: 600 x 720 x 560 mm (W x H x D)\nFinish: Gloss\n";
    const FIXTURE_D: &str = "TEST FIXTURE Vinyl Flooring\nItem number: 55512\n£24.99 per m²\nPack price £49.98\nThickness 4 mm\n";

    #[test]
    fn labelled_page_text_is_read_field_by_field() {
        let c = extract_page(&list(), FIXTURE_A, "");
        let i = &c.input;
        assert_eq!(i.retailer, "Wickes");
        assert_eq!(i.name, "TEST FIXTURE Oak Effect Worktop 3000mm");
        assert_eq!(i.code, "999001");
        assert_eq!(
            i.price, "89.50",
            "the 'was' and 'save' amounts are not the price"
        );
        assert_eq!((i.width_mm, i.depth_mm, i.height_mm), (600, 38, 0));
        assert_eq!(
            (i.colour.as_str(), i.material.as_str(), i.finish.as_str()),
            ("Oak", "Laminate", "Matt")
        );
        assert_eq!(i.room_types, vec!["kitchen"]);
        assert_eq!(i.category, "Worktops");
        assert_eq!(
            i.product_url,
            "https://www.wickes.co.uk/TEST-FIXTURE-Oak-Worktop/p/999001"
        );
        assert_eq!(
            i.verification, "needs_checking",
            "extracted rows always start as needing a check"
        );
        assert_eq!(
            (i.source.as_str(), i.currency.as_str()),
            ("pasted-text", "GBP")
        );
        let st = |f: &str| c.field_status.get(f).map(String::as_str);
        assert_eq!(
            (st("code"), st("price"), st("width"), st("depth")),
            (Some("found"), Some("found"), Some("found"), Some("guessed"))
        );
        assert_eq!(
            (st("height"), st("name"), st("category")),
            (Some("missing"), Some("guessed"), Some("guessed"))
        );
        assert!(
            c.notes
                .iter()
                .any(|n| n.contains("Other sizes") && n.contains("length 3000")),
            "{:?}",
            c.notes
        );
    }

    #[test]
    fn values_on_the_line_after_their_label_and_other_units() {
        let c = extract_page(&list(), FIXTURE_B, "");
        let i = &c.input;
        assert_eq!(
            (i.retailer.as_str(), i.code.as_str(), i.price.as_str()),
            ("IKEA", "123.456.78", "12.99")
        );
        assert_eq!((i.width_mm, i.depth_mm, i.height_mm), (800, 200, 30));
        assert_eq!(
            c.field_status.get("colour").map(String::as_str),
            Some("missing"),
            "an unlabelled word is not a colour"
        );
        assert_eq!(i.name, "TEST FIXTURE Wall Shelf");
    }

    #[test]
    fn a_labelled_triple_is_certain_and_an_unlabelled_one_is_a_guess() {
        let c = extract_page(&list(), FIXTURE_C, "wickes");
        assert_eq!(
            (c.input.width_mm, c.input.height_mm, c.input.depth_mm),
            (600, 720, 560)
        );
        assert_eq!(
            c.field_status.get("width").map(String::as_str),
            Some("found")
        );
        assert_eq!(
            (
                c.input.code.as_str(),
                c.input.price.as_str(),
                c.input.retailer.as_str()
            ),
            ("TF-BASE-600", "149", "Wickes")
        );
        assert_eq!(c.input.finish, "Gloss");
        let g = extract_page(
            &list(),
            "TEST FIXTURE Shelf\nCode: AB-123\n£10\nSize 300 x 200 x 20 cm\n",
            "ikea",
        );
        assert_eq!(
            (g.input.width_mm, g.input.height_mm, g.input.depth_mm),
            (3000, 2000, 200)
        );
        assert_eq!(
            g.field_status.get("width").map(String::as_str),
            Some("guessed")
        );
        assert!(g.notes.iter().any(|n| n.contains("no labels")));
    }

    #[test]
    fn per_unit_prices_and_several_prices_are_flagged_not_trusted() {
        let c = extract_page(&list(), FIXTURE_D, "wickes");
        assert_eq!(
            c.input.price, "49.98",
            "a pack price is preferred to a per-m² price"
        );
        assert_eq!(
            c.field_status.get("price").map(String::as_str),
            Some("guessed")
        );
        assert!(
            c.notes.iter().any(|n| n.contains("Several prices")),
            "{:?}",
            c.notes
        );
        let u = extract_page(
            &list(),
            "TEST FIXTURE Vinyl Tile\nCode: V-1\n£24.99 per m²\n",
            "wickes",
        );
        assert_eq!(u.input.price, "24.99");
        assert!(
            u.notes.iter().any(|n| n.contains("per square metre")),
            "{:?}",
            u.notes
        );
        assert_eq!(c.input.depth_mm, 4);
        assert_eq!(c.input.category, "Vinyl", "keyword guess uses the taxonomy");
        assert_eq!(c.input.room_types, vec!["flooring"]);
    }

    #[test]
    fn nothing_is_invented_when_the_text_has_nothing() {
        let c = extract_page(&list(), "Home\nBasket\n", "");
        assert_eq!(
            (
                c.input.name.as_str(),
                c.input.code.as_str(),
                c.input.price.as_str(),
                c.input.retailer.as_str()
            ),
            ("", "", "", "")
        );
        for f in ["name", "code", "price", "retailer", "width"] {
            assert_eq!(
                c.field_status.get(f).map(String::as_str),
                Some("missing"),
                "{f}"
            );
        }
        let d = extract_page(
            &list(),
            "TEST FIXTURE Imported Thing\nProduct code: ZZ-1\n$45.00\n",
            "ikea",
        );
        assert_eq!(d.input.currency, "USD");
        assert_eq!(d.input.price, "");
    }

    #[test]
    fn retailer_comes_from_the_link_then_the_chosen_supplier_then_the_text() {
        let l = list();
        let by_link = extract_page(&l, "TEST FIXTURE Thing\nhttps://www.diy.com/departments/test-fixture-thing/1234567890123_BQ.prd\n", "ikea");
        assert_eq!(by_link.input.retailer, "B&Q");
        assert_eq!(
            by_link.input.code, "1234567890123",
            "from the link, as a guess"
        );
        assert_eq!(
            by_link.field_status.get("code").map(String::as_str),
            Some("guessed")
        );
        let by_text = extract_page(&l, "TEST FIXTURE Thing\nSold by Howdens\n", "");
        assert_eq!(
            (
                by_text.input.retailer.as_str(),
                by_text.field_status.get("retailer").map(String::as_str)
            ),
            ("Howdens", Some("guessed"))
        );
    }

    #[test]
    fn several_blocks_become_several_rows_and_repeats_are_dropped() {
        let text = format!("{FIXTURE_A}\n---\n{FIXTURE_B}\n=====\n{FIXTURE_A}\n");
        assert_eq!(split_blocks(&text).len(), 3);
        let e = from_pages(&list(), &text, "");
        assert_eq!(e.candidates.len(), 2, "the repeated page is dropped");
        assert_eq!(e.ignored.len(), 1);
        assert_eq!(split_blocks("  \n---\n\n").len(), 0);
    }

    #[test]
    fn pasted_addresses_give_rows_with_only_what_the_link_says() {
        let text = "https://www.ikea.com/gb/en/p/test-fixture-wall-shelf-12345678/\nnot a link at all\nhttps://www.wickes.co.uk/TEST-FIXTURE-Thing/p/777888\nhttps://www.ikea.com/gb/en/p/test-fixture-wall-shelf-12345678/?x=1\nhttp://www.diy.com/x\nhttps://unknown.example.com/p/thing\n";
        let e = from_urls(&list(), text, "");
        assert_eq!(e.candidates.len(), 4);
        assert_eq!(e.ignored.len(), 2, "{:?}", e.ignored);
        let ikea = &e.candidates[0];
        assert_eq!(
            (ikea.input.retailer.as_str(), ikea.input.code.as_str()),
            ("IKEA", "123.456.78")
        );
        assert_eq!(ikea.input.name, "Test fixture wall shelf");
        assert_eq!(ikea.input.price, "");
        assert_eq!(
            ikea.field_status.get("price").map(String::as_str),
            Some("missing")
        );
        assert_eq!(e.candidates[1].input.code, "777888");
        assert_eq!(
            e.candidates[3].input.retailer, "",
            "an unknown site is left for the owner to choose"
        );
        let hinted = from_urls(&list(), "https://unknown.example.com/p/thing\n", "wickes");
        assert_eq!(
            (
                hinted.candidates[0].input.retailer.as_str(),
                hinted.candidates[0]
                    .field_status
                    .get("retailer")
                    .map(String::as_str)
            ),
            ("Wickes", Some("guessed"))
        );
    }

    // ---- Owner-supplied real product links (2026-12-10). Only the LINKS are real here; no page text was
    // supplied, so nothing below claims that real page text has been validated.

    const BQ_01: &str = "https://www.diy.com/departments/jd-greta-kitchen-base-sink-unit-1000mm-cabinet-with-doors-100cm-white-matt/5060925060157_BQ.prd";
    const BQ_02: &str = "https://www.diy.com/departments/kitchen-kit-base-unit-1000mm-w-shaker-cabinet-door-ultra-matt-cashmere/5056396803911_BQ.prd";
    const HD_01: &str = "https://www.howdens.com/kitchens/kitchen-cabinets/white-720mm-x-1000mm-x-575mm-ready-assembled-base-cabinet-rkc8272";
    const HD_02: &str = "https://www.howdens.com/kitchens/kitchen-cabinets/natural-oak-720mm-x-1000mm-x-575mm-ready-assembled-base-cabinet-rkc1272";
    const IK_01: &str =
        "https://www.ikea.com/gb/en/p/knoxhult-base-cabinet-with-doors-and-drawer-white-30326790/";
    const IK_02: &str = "https://www.ikea.com/gb/en/p/metod-base-cabinet-f-sink-w-2-doors-front-black-grey-voxtorp-oak-effect-s79587267/";

    #[test]
    fn owner_supplied_links_give_the_codes_the_owner_expects() {
        let text = [BQ_01, BQ_02, HD_01, HD_02, IK_01, IK_02].join("\n");
        let e = from_urls(&list(), &text, "");
        assert_eq!(e.candidates.len(), 6);
        let by = |i: usize| &e.candidates[i].input;
        assert_eq!(
            (by(0).retailer.as_str(), by(0).code.as_str()),
            ("B&Q", "5060925060157")
        );
        assert_eq!(by(1).code, "5056396803911");
        assert_eq!(
            (by(2).retailer.as_str(), by(2).code.as_str()),
            ("Howdens", "RKC8272")
        );
        assert_eq!(by(3).code, "RKC1272");
        // IKEA article numbers are kept in the dotted form IKEA prints (303.267.90 = 30326790).
        assert_eq!(by(4).code.replace('.', ""), "30326790");
        assert_eq!(by(5).code.replace('.', ""), "79587267");
        for c in &e.candidates {
            assert_eq!(
                c.input.price, "",
                "no price is supplied, so none is invented"
            );
            assert_eq!(
                c.field_status.get("price").map(String::as_str),
                Some("missing")
            );
            assert_eq!(c.input.verification, "needs_checking");
            assert_eq!(
                c.field_status.get("code").map(String::as_str),
                Some("guessed"),
                "a code read from a link is never certain"
            );
        }
    }

    #[test]
    fn howdens_links_give_size_as_height_width_depth_and_are_marked_as_guesses() {
        let e = from_urls(&list(), HD_01, "");
        let c = &e.candidates[0];
        assert_eq!(
            (c.input.width_mm, c.input.height_mm, c.input.depth_mm),
            (1000, 720, 575)
        );
        assert_eq!(c.input.colour, "White");
        assert_eq!(
            c.field_status.get("width").map(String::as_str),
            Some("guessed")
        );
        assert!(
            !c.input.name.to_lowercase().contains("rkc8272"),
            "the code is not left on the name: {}",
            c.input.name
        );
        let e2 = from_urls(&list(), HD_02, "");
        assert_eq!(e2.candidates[0].input.colour, "Natural Oak");
    }

    #[test]
    fn the_two_howdens_cabinets_are_variants_not_duplicates() {
        let e = from_urls(&list(), &format!("{HD_01}\n{HD_02}"), "");
        let (a, b) = (&e.candidates[0].input, &e.candidates[1].input);
        assert_ne!(a.code, b.code);
        let ka = crate::catalogue::variant_key(&a.name, &a.colour, &a.finish);
        let kb = crate::catalogue::variant_key(&b.name, &b.colour, &b.finish);
        assert!(ka.is_some());
        assert_eq!(ka, kb, "same range, different colour: related variants");
    }
}
