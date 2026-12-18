//! Spreadsheet import (CSV or XLSX). A file never goes straight into the catalogue: it becomes
//! candidates in the review table, where problems, duplicates and variants are shown and rows
//! can be corrected or unticked before the chosen ones are saved together.
//! A photo column may only name a picture file on this computer; web addresses are never fetched.

use crate::candidates::{Candidate, RowIssue};
use crate::extract::Extracted;
use crate::images;
use crate::retailers::{self, Retailer};
use crate::taxonomy;
use crate::util;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// (key, label, header names that map to it automatically)
pub const FIELDS: &[(&str, &str, &[&str])] = &[
    (
        "retailer",
        "Retailer or source",
        &[
            "retailer",
            "shop",
            "store",
            "supplier",
            "brand",
            "manufacturer",
        ],
    ),
    (
        "name",
        "Product name",
        &["name", "productname", "product", "title"],
    ),
    (
        "code",
        "Product code",
        &[
            "code",
            "productcode",
            "sku",
            "itemcode",
            "articlenumber",
            "article",
            "partnumber",
            "ref",
            "reference",
            "productcodesku",
        ],
    ),
    (
        "category",
        "Category",
        &["category", "type", "range", "department"],
    ),
    (
        "room",
        "Room type",
        &["room", "rooms", "roomtype", "roomtypes", "suitableroom"],
    ),
    (
        "description",
        "Description",
        &["description", "details", "longdescription", "notes"],
    ),
    ("width", "Width", &["width", "w", "widthmm"]),
    ("height", "Height", &["height", "h", "heightmm"]),
    ("depth", "Depth", &["depth", "d", "depthmm", "length"]),
    (
        "unit",
        "Measurement units",
        &[
            "unit",
            "units",
            "measurementunits",
            "measurementunit",
            "dimensionunit",
        ],
    ),
    ("material", "Material", &["material"]),
    ("colour", "Colour", &["colour", "color"]),
    ("finish", "Finish", &["finish"]),
    (
        "price",
        "Price (£)",
        &[
            "price",
            "pricegbp",
            "cost",
            "unitprice",
            "rrp",
            "pricepounds",
        ],
    ),
    ("currency", "Currency", &["currency"]),
    (
        "url",
        "Product link",
        &[
            "url",
            "link",
            "producturl",
            "productlink",
            "weblink",
            "website",
        ],
    ),
    (
        "image",
        "Photo file",
        &[
            "image",
            "photo",
            "picture",
            "imagefile",
            "photofile",
            "imagepath",
            "imageurl",
            "imagereference",
            "imageurlorlocalimagereference",
        ],
    ),
    (
        "model",
        "3D model reference",
        &[
            "model",
            "modelref",
            "modelfile",
            "3dmodel",
            "3dmodelreference",
            "modelreference",
        ],
    ),
    ("source", "Source", &["source", "datasource"]),
    (
        "verified",
        "Last verified date",
        &[
            "lastverified",
            "verified",
            "verifieddate",
            "pricedate",
            "dateverified",
            "checked",
            "lastverifieddate",
        ],
    ),
    (
        "verification",
        "Verified or needs checking",
        &["verification", "verificationstatus", "status"],
    ),
    (
        "licence",
        "Data usage / licence",
        &[
            "licence",
            "license",
            "datalicence",
            "datausagepermissionsorlicence",
            "datausagepermissions",
            "permissions",
            "usagerights",
        ],
    ),
];

/// Header, and a correctly formatted example, for the master template. The example is clearly
/// not a real product and is skipped on import.
pub const TEMPLATE: &[(&str, &str, &str)] = &[
    ("retailer", "Retailer", "IKEA"),
    (
        "name",
        "Product name",
        "EXAMPLE – NOT A REAL PRODUCT: oak effect shelf",
    ),
    ("code", "Product code", "EXAMPLE-000"),
    ("category", "Category", "Shelving and storage"),
    ("room", "Room type", "bedroom"),
    (
        "description",
        "Description",
        "Example only. Delete this row.",
    ),
    ("width", "Width", "800"),
    ("height", "Height", "30"),
    ("depth", "Depth", "200"),
    ("unit", "Measurement units", "mm"),
    ("material", "Material", "Particleboard"),
    ("colour", "Colour", "Oak effect"),
    ("finish", "Finish", "Matt"),
    ("price", "Price", "12.99"),
    ("currency", "Currency", "GBP"),
    (
        "url",
        "Product URL",
        "https://example.com/this-is-not-a-real-link",
    ),
    (
        "image",
        "Image URL or local image reference",
        "example-shelf.jpg",
    ),
    ("model", "3D model reference", ""),
    ("source", "Source", "Retailer product page, checked by hand"),
    ("verified", "Last verified date", "2026-12-01"),
    ("verification", "Verification", "Needs checking"),
    (
        "licence",
        "Data usage permissions or licence",
        "Personal use, details typed by hand",
    ),
];

pub const EXAMPLE_MARKER: &str = "not a real product";

const INSTRUCTIONS: &[&str] = &[
    "Handyman 3D Designer: master product spreadsheet",
    "",
    "Fill in one product per row on the Products sheet. The first row is an EXAMPLE, clearly marked as not a real product; delete it or leave it (it is skipped on import).",
    "Required: Retailer (or source), Product name, Product code and Price. Everything else is optional, but the more you fill in, the better the catalogue works.",
    "Retailer: B&Q, Howdens, IKEA, Wickes, or any supplier added under Suppliers in the app.",
    "Room type: kitchen, bathroom, bedroom, utility, flooring or general. Separate several with commas. Leave empty if it suits any room.",
    "Category: free text; see the Rooms and categories sheet for the usual names.",
    "Width, Height, Depth: numbers. Measurement units: mm, cm or m (default mm). A size such as 60cm also works.",
    "Price: pounds, e.g. 129.99. Currency: GBP (other currencies are not supported yet).",
    "Product URL: the retailer's own page, starting with https://. The app opens it in your browser and never downloads anything from it.",
    "Image URL or local image reference: the NAME of a picture file saved in the same folder as this spreadsheet. Web addresses are NOT downloaded; they are only noted.",
    "Only use photographs you took, have a licence for, or have permission to use. Photos you name here are recorded as your own.",
    "Source and Data usage permissions or licence: say where the details came from and on what terms. Anything you write is kept with the product.",
    "Last verified date: the day you checked the price on the retailer's page (2026-12-01 or 01/12/2026).",
    "Verification: write Verified only if you checked this row against the retailer's page yourself. Otherwise write Needs checking (the default).",
    "Products already in the catalogue (same retailer and code) can be skipped or updated at the review step; empty cells never erase stored details.",
];

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct FieldInfo {
    pub key: &'static str,
    pub label: &'static str,
    pub required: bool,
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Preview {
    pub headers: Vec<String>,
    pub sample_rows: Vec<Vec<String>>,
    pub row_count: usize,
    pub mapping: HashMap<String, Option<usize>>,
    pub fields: Vec<FieldInfo>,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ImportOptions {
    pub mapping: HashMap<String, Option<usize>>,
    /// Used when the file has no retailer column or a row's retailer cell is empty.
    #[serde(default)]
    pub default_retailer: String,
    /// `mm`, `cm` or `m` for sizes without a unit.
    #[serde(default = "default_unit")]
    pub unit: String,
}

fn default_unit() -> String {
    "mm".into()
}

#[derive(Debug)]
pub struct Table {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

fn norm(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(|c| c.to_lowercase())
        .collect()
}

fn cell_float(f: f64) -> String {
    if f.fract() == 0.0 && f.abs() < 1e15 {
        format!("{}", f as i64)
    } else {
        format!("{f}")
    }
}

fn read_csv(path: &Path) -> Result<Table, String> {
    let bytes = std::fs::read(path).map_err(|_| "That file could not be opened.".to_string())?;
    let text = String::from_utf8_lossy(&bytes);
    let text = text.trim_start_matches('\u{feff}');
    let first = text.lines().next().unwrap_or("");
    let delim = [b',', b';', b'\t']
        .into_iter()
        .max_by_key(|d| first.bytes().filter(|b| b == d).count())
        .unwrap_or(b',');
    let mut rdr = csv::ReaderBuilder::new()
        .delimiter(delim)
        .has_headers(false)
        .flexible(true)
        .from_reader(text.as_bytes());
    let mut all: Vec<Vec<String>> = Vec::new();
    for rec in rdr.records() {
        let rec = rec.map_err(|e| format!("The file could not be read as CSV: {e}"))?;
        all.push(rec.iter().map(|s| s.trim().to_string()).collect());
    }
    table_from(all)
}

fn read_xlsx(path: &Path) -> Result<Table, String> {
    use calamine::{open_workbook_auto, Data, Reader};
    let mut wb = open_workbook_auto(path).map_err(|_| {
        "That spreadsheet could not be opened. Is it a valid .xlsx file?".to_string()
    })?;
    let names = wb.sheet_names();
    // The sheet called Products if there is one, otherwise the first.
    let name = names
        .iter()
        .find(|n| n.eq_ignore_ascii_case("products"))
        .or(names.first())
        .cloned()
        .ok_or("The spreadsheet has no sheets.")?;
    let range = wb
        .worksheet_range(&name)
        .map_err(|_| "The sheet could not be read.".to_string())?;
    let all: Vec<Vec<String>> = range
        .rows()
        .map(|r| {
            r.iter()
                .map(|d| match d {
                    Data::Empty => String::new(),
                    Data::String(s) => s.trim().to_string(),
                    Data::Float(f) => cell_float(*f),
                    Data::Int(i) => i.to_string(),
                    Data::Bool(b) => b.to_string(),
                    Data::DateTime(dt) => util::excel_serial_to_iso(dt.as_f64()),
                    Data::DateTimeIso(s) | Data::DurationIso(s) => s.trim().to_string(),
                    Data::Error(_) => String::new(),
                })
                .collect()
        })
        .collect();
    table_from(all)
}

fn table_from(mut all: Vec<Vec<String>>) -> Result<Table, String> {
    all.retain(|r| r.iter().any(|c| !c.is_empty()));
    if all.is_empty() {
        return Err("The file is empty.".into());
    }
    let headers = all.remove(0);
    if all.is_empty() {
        return Err("The file has a header row but no products.".into());
    }
    Ok(Table { headers, rows: all })
}

pub fn read_table(path: &Path) -> Result<Table, String> {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase())
        .as_deref()
    {
        Some("csv") | Some("txt") | Some("tsv") => read_csv(path),
        Some("xlsx") | Some("xlsm") | Some("xls") => read_xlsx(path),
        _ => Err("Please choose a .csv or .xlsx file.".into()),
    }
}

pub fn suggest_mapping(headers: &[String]) -> HashMap<String, Option<usize>> {
    let normed: Vec<String> = headers.iter().map(|h| norm(h)).collect();
    let mut used = vec![false; headers.len()];
    let mut out = HashMap::new();
    // Exact header matches, in field order, so "description" is not taken by "name".
    for (key, _, names) in FIELDS {
        let found = normed
            .iter()
            .enumerate()
            .find(|(i, h)| !used[*i] && names.iter().any(|n| norm(n) == **h))
            .map(|(i, _)| i);
        if let Some(i) = found {
            used[i] = true;
        }
        out.insert(key.to_string(), found);
    }
    out
}

pub fn preview(path: &Path) -> Result<Preview, String> {
    let t = read_table(path)?;
    Ok(Preview {
        mapping: suggest_mapping(&t.headers),
        sample_rows: t.rows.iter().take(5).cloned().collect(),
        row_count: t.rows.len(),
        headers: t.headers,
        fields: FIELDS
            .iter()
            .map(|(k, l, _)| FieldInfo {
                key: k,
                label: l,
                required: matches!(*k, "name" | "code" | "price"),
            })
            .collect(),
    })
}

fn get(row: &[String], mapping: &HashMap<String, Option<usize>>, key: &str) -> String {
    mapping
        .get(key)
        .copied()
        .flatten()
        .and_then(|i| row.get(i))
        .cloned()
        .unwrap_or_default()
}

fn resolve_photo(raw: &str, base: &Path) -> Result<PathBuf, String> {
    let p = PathBuf::from(raw);
    let full = if p.is_absolute() { p } else { base.join(p) };
    if full.is_file() {
        Ok(full)
    } else {
        Err(format!(
            "The photo file “{raw}” was not found next to the spreadsheet."
        ))
    }
}

fn room_ids(cell: &str, notes: &mut Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for part in cell
        .split([',', ';', '/', '|'])
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty())
    {
        let id = taxonomy::ROOMS
            .iter()
            .find(|(id, label)| *id == part || label.to_lowercase() == part)
            .map(|(id, _)| id.to_string());
        match id {
            Some(id) if !out.contains(&id) => out.push(id),
            Some(_) => {}
            None => notes.push(format!("The room “{part}” is not one of kitchen, bathroom, bedroom, utility, flooring or general; it was left out.")),
        }
    }
    out
}

/// Reads the spreadsheet into review-table rows. Nothing is saved; photos named in the file are
/// copied (shrunk) into the app's photo folder.
pub fn file_candidates(
    list: &[Retailer],
    path: &Path,
    opts: &ImportOptions,
    images_dir: &Path,
) -> Result<Extracted, String> {
    let table = read_table(path)?;
    for key in ["name", "code", "price"] {
        if opts.mapping.get(key).copied().flatten().is_none() {
            let label = FIELDS
                .iter()
                .find(|f| f.0 == key)
                .map(|f| f.1)
                .unwrap_or(key);
            return Err(format!("Please choose which column holds the “{label}”."));
        }
    }
    let default_retailer = if opts.default_retailer.trim().is_empty() {
        None
    } else {
        Some(
            retailers::resolve(list, &opts.default_retailer)
                .ok_or("That supplier is not known. Add it under Suppliers first.")?,
        )
    };
    let has_retailer_col = opts.mapping.get("retailer").copied().flatten().is_some();
    if !has_retailer_col && default_retailer.is_none() {
        return Err(
            "Please choose a supplier for these products, or map a retailer column.".into(),
        );
    }
    let base = path.parent().unwrap_or(Path::new("."));
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let mut out = Extracted::default();
    for (n, row) in table.rows.iter().enumerate() {
        let rownum = n + 2;
        if row
            .iter()
            .any(|c| c.to_lowercase().contains(EXAMPLE_MARKER))
        {
            out.ignored.push(format!(
                "Row {rownum} is the marked example row and was skipped."
            ));
            continue;
        }
        let g = |k: &str| get(row, &opts.mapping, k);
        let mut c = Candidate {
            row: Some(rownum),
            raw: row.join(" | ").chars().take(300).collect(),
            ..Candidate::default()
        };
        let i = &mut c.input;
        let r = g("retailer");
        i.retailer = if r.trim().is_empty() {
            default_retailer.clone().unwrap_or_default()
        } else {
            retailers::resolve(list, &r).unwrap_or(r.trim().to_string())
        };
        i.name = g("name");
        i.code = g("code");
        i.category = g("category");
        i.description = g("description");
        i.material = g("material");
        i.colour = g("colour");
        i.finish = g("finish");
        i.price = g("price");
        i.product_url = g("url");
        i.model_ref = g("model");
        i.last_verified = g("verified");
        i.source = "spreadsheet".into();
        let cur = g("currency");
        i.currency = match cur.trim() {
            "" | "£" => "GBP".into(),
            other => other.to_uppercase(),
        };
        i.verification = if g("verification").trim().to_lowercase().starts_with("verif") {
            "verified".into()
        } else {
            "needs_checking".into()
        };
        let mut notes = Vec::new();
        i.room_types = room_ids(&g("room"), &mut notes);
        let unit_cell = g("unit");
        let unit = match unit_cell.trim().to_lowercase().as_str() {
            "mm" | "cm" | "m" => unit_cell.trim().to_lowercase(),
            "" => opts.unit.clone(),
            other => {
                notes.push(format!(
                    "The unit “{other}” is not mm, cm or m; used {}.",
                    opts.unit
                ));
                opts.unit.clone()
            }
        };
        for (key, label) in [("width", "Width"), ("height", "Height"), ("depth", "Depth")] {
            match util::parse_dimension_mm(&g(key), &unit) {
                Ok(v) => match key {
                    "width" => i.width_mm = v,
                    "height" => i.height_mm = v,
                    _ => i.depth_mm = v,
                },
                Err(e) => notes.push(format!("{label}: {e} It was left empty.")),
            }
        }
        // Where the details came from, kept with the product.
        let mut note_parts = vec![format!("File: {file_name}")];
        let (src, lic) = (g("source"), g("licence"));
        if !src.trim().is_empty() {
            note_parts.push(format!("Source: {}", src.trim()));
        }
        if !lic.trim().is_empty() {
            note_parts.push(format!("Licence: {}", lic.trim()));
        }
        let photo = g("image");
        let photo = photo.trim();
        if !photo.is_empty() {
            let lower = photo.to_lowercase();
            if lower.starts_with("http://")
                || lower.starts_with("https://")
                || lower.starts_with("www.")
            {
                notes.push("Photos can't be downloaded from web addresses. The address was kept in the source note; save the picture to this computer and name the file instead.".into());
                note_parts.push(format!("Image reference: {photo}"));
            } else {
                match resolve_photo(photo, base).and_then(|p| images::import_image(&p, images_dir))
                {
                    Ok(name) => {
                        c.input.image_file = name;
                        c.input.image_rights = "own".into();
                        notes.push(
                            "The photo is recorded as your own. Change it if it is licensed."
                                .into(),
                        );
                    }
                    Err(e) => notes.push(e),
                }
            }
        }
        c.input.source_note = note_parts.join(". ");
        c.notes = notes;
        for (key, field) in [
            ("name", "name"),
            ("code", "code"),
            ("price", "price"),
            ("category", "category"),
            ("colour", "colour"),
            ("material", "material"),
            ("finish", "finish"),
            ("url", "productUrl"),
            ("width", "width"),
            ("height", "height"),
            ("depth", "depth"),
            ("room", "roomTypes"),
            ("retailer", "retailer"),
        ] {
            let v = if key == "retailer" {
                c.input.retailer.clone()
            } else {
                g(key)
            };
            c.set(
                field,
                if v.trim().is_empty() {
                    "missing"
                } else {
                    "found"
                },
            );
        }
        out.candidates.push(c);
    }
    Ok(out)
}

fn csv_line(fields: &[&str]) -> String {
    fields
        .iter()
        .map(|f| {
            if f.contains([',', '"', '\n', '\r']) {
                format!("\"{}\"", f.replace('"', "\"\""))
            } else {
                f.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(",")
}

/// The master template as CSV: the header row and one clearly marked example row.
pub fn write_template_csv(path: &Path) -> Result<(), String> {
    let headers: Vec<&str> = TEMPLATE.iter().map(|t| t.1).collect();
    let example: Vec<&str> = TEMPLATE.iter().map(|t| t.2).collect();
    let body = format!(
        "\u{feff}{}\r\n{}\r\n",
        csv_line(&headers),
        csv_line(&example)
    );
    std::fs::write(path, body).map_err(|e| format!("The template could not be saved: {e}"))
}

/// The master template as a workbook: Products (header and example), Instructions, and the
/// rooms and categories the app suggests.
pub fn write_template_xlsx(path: &Path) -> Result<(), String> {
    use rust_xlsxwriter::Workbook;
    let x = |e: rust_xlsxwriter::XlsxError| format!("The template could not be created: {e}");
    let mut wb = Workbook::new();
    {
        let ws = wb.add_worksheet();
        ws.set_name("Products").map_err(x)?;
        for (c, (_, header, example)) in TEMPLATE.iter().enumerate() {
            let col = c as u16;
            ws.write_string(0, col, *header).map_err(x)?;
            ws.write_string(1, col, *example).map_err(x)?;
            ws.set_column_width(col, 22).map_err(x)?;
        }
    }
    {
        let ws = wb.add_worksheet();
        ws.set_name("Instructions").map_err(x)?;
        ws.set_column_width(0, 130).map_err(x)?;
        for (r, line) in INSTRUCTIONS.iter().enumerate() {
            ws.write_string(r as u32, 0, *line).map_err(x)?;
        }
    }
    {
        let ws = wb.add_worksheet();
        ws.set_name("Rooms and categories").map_err(x)?;
        ws.set_column_width(0, 20).map_err(x)?;
        ws.set_column_width(1, 40).map_err(x)?;
        ws.write_string(0, 0, "Room type").map_err(x)?;
        ws.write_string(0, 1, "Usual categories").map_err(x)?;
        for (r, (id, cats)) in taxonomy::CATEGORIES.iter().enumerate() {
            ws.write_string(r as u32 + 1, 0, *id).map_err(x)?;
            ws.write_string(r as u32 + 1, 1, cats.join(", "))
                .map_err(x)?;
        }
    }
    wb.save(path).map_err(x)
}

/// Saves rows that could not be imported, with the reason, so they can be fixed and re-imported.
pub fn write_error_report(path: &Path, issues: &[RowIssue]) -> Result<(), String> {
    let mut body = String::from("\u{feff}");
    body.push_str(&csv_line(&["Row", "Problem"]));
    body.push_str("\r\n");
    for i in issues {
        body.push_str(&csv_line(&[&i.row.to_string(), &i.message]));
        body.push_str("\r\n");
    }
    std::fs::write(path, body).map_err(|e| format!("The report could not be saved: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::candidates::{check, commit, DupMode};
    use crate::catalogue::{count_products, list_products, test_conn, ProductQuery};

    fn tmpdir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("h3d-imp-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("mkdir");
        d
    }

    fn opts(m: &HashMap<String, Option<usize>>) -> ImportOptions {
        ImportOptions {
            mapping: m.clone(),
            default_retailer: String::new(),
            unit: "mm".into(),
        }
    }

    fn png(path: &Path) {
        image::RgbaImage::from_pixel(20, 20, image::Rgba([10, 120, 60, 255]))
            .save(path)
            .expect("png");
    }

    // TEST FIXTURE rows: invented, not real products.
    const CSV: &str = "Retailer,SKU,Name,Price,Width,Colour,Last verified,Photo file,Link,Room\n\
        Howdens,H-1,TEST FIXTURE base unit,\"1,234.50\",60 cm,White,05/12/2026,pic.png,https://www.example.co.uk/a,Kitchen\n\
        Wickes,W-1,TEST FIXTURE tap,19.99,,Chrome,,missing.png,,garage\n\
        Screwfix,S-1,TEST FIXTURE bad shop,5,,,,,,\n\
        IKEA,I-1,TEST FIXTURE bad price,12.345,,,,,,\n\
        IKEA,,TEST FIXTURE no code,5,,,,,,\n\
        IKEA,I-3,TEST FIXTURE web photo,5,,,,https://x.com/p.jpg,,\n";

    #[test]
    fn mapping_is_guessed_from_headers_including_the_template_headers() {
        let h: Vec<String> = [
            "Shop",
            "Item Code",
            "Product Name",
            "Description",
            "Price (GBP)",
            "Colour",
            "Photo",
            "URL",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let m = suggest_mapping(&h);
        assert_eq!(
            (
                m["retailer"],
                m["code"],
                m["name"],
                m["description"],
                m["price"]
            ),
            (Some(0), Some(1), Some(2), Some(3), Some(4))
        );
        assert_eq!(
            (m["colour"], m["image"], m["url"], m["width"]),
            (Some(5), Some(6), Some(7), None)
        );
        let t: Vec<String> = TEMPLATE.iter().map(|t| t.1.to_string()).collect();
        let m = suggest_mapping(&t);
        for (key, _, _) in FIELDS {
            assert!(
                m[*key].is_some(),
                "template column for {key} is not recognised"
            );
        }
    }

    #[test]
    fn a_file_becomes_review_rows_then_good_rows_are_saved() {
        let dir = tmpdir("a");
        png(&dir.join("pic.png"));
        let f = dir.join("p.csv");
        std::fs::write(&f, CSV).expect("write");
        let c = test_conn();
        let list = retailers::list(&c).expect("l");
        let pv = preview(&f).expect("preview");
        assert_eq!(pv.row_count, 6);
        let imgs = dir.join("images");
        let e = file_candidates(&list, &f, &opts(&pv.mapping), &imgs).expect("candidates");
        assert_eq!(e.candidates.len(), 6);
        assert_eq!(
            count_products(&c).expect("n"),
            0,
            "reading a file saves nothing"
        );
        let first = &e.candidates[0];
        assert_eq!(
            (
                first.input.price.as_str(),
                first.input.width_mm,
                first.input.last_verified.as_str()
            ),
            ("1,234.50", 600, "05/12/2026")
        );
        assert_eq!(first.input.room_types, vec!["kitchen"]);
        assert_eq!(
            (
                first.input.source.as_str(),
                first.input.image_rights.as_str()
            ),
            ("spreadsheet", "own")
        );
        assert!(first.input.source_note.contains("File: p.csv"));
        assert!(imgs.join(&first.input.image_file).exists());
        assert!(e.candidates[1]
            .notes
            .iter()
            .any(|n| n.contains("missing.png")));
        assert!(e.candidates[1].notes.iter().any(|n| n.contains("garage")));
        assert!(e.candidates[5]
            .notes
            .iter()
            .any(|n| n.contains("can't be downloaded")));
        assert!(
            e.candidates[5]
                .input
                .source_note
                .contains("https://x.com/p.jpg"),
            "the address is noted, not fetched"
        );
        assert!(e.candidates[5].input.image_file.is_empty());

        let checked = check(&c, e.candidates).expect("check");
        let bad: Vec<usize> = checked
            .iter()
            .filter(|k| !k.errors.is_empty())
            .filter_map(|k| k.row)
            .collect();
        assert_eq!(
            bad,
            vec![4, 5, 6],
            "{:?}",
            checked.iter().map(|k| &k.errors).collect::<Vec<_>>()
        );
        assert!(checked[2].errors[0].contains("not a known supplier"));
        assert!(checked[3].errors[0].contains("decimal places"));
        assert!(checked[4].errors[0].contains("product code"));
        let good: Vec<Candidate> = checked
            .into_iter()
            .filter(|k| k.errors.is_empty())
            .collect();
        let r = commit(&c, good, DupMode::Skip).expect("commit");
        assert_eq!((r.created, r.failed.len()), (3, 0));
        let ps = list_products(&c, &ProductQuery::default()).expect("l");
        assert_eq!(ps.len(), 3);
        let h = ps.iter().find(|p| p.code == "H-1").expect("H-1");
        assert_eq!(
            (
                h.price_pence,
                h.width_mm,
                h.last_verified.as_str(),
                h.verification.as_str()
            ),
            (123_450, 600, "2026-12-05", "needs_checking")
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_template_round_trips_and_its_example_is_never_imported() {
        let dir = tmpdir("b");
        let c = test_conn();
        let list = retailers::list(&c).expect("l");
        for (file, write) in [
            (
                "t.csv",
                write_template_csv as fn(&Path) -> Result<(), String>,
            ),
            (
                "t.xlsx",
                write_template_xlsx as fn(&Path) -> Result<(), String>,
            ),
        ] {
            let f = dir.join(file);
            write(&f).expect("write template");
            let pv = preview(&f).expect("preview");
            assert_eq!(
                pv.row_count, 1,
                "{file}: the header plus the single example row"
            );
            assert_eq!(pv.headers.len(), TEMPLATE.len());
            let e = file_candidates(&list, &f, &opts(&pv.mapping), &dir).expect("candidates");
            assert!(
                e.candidates.is_empty(),
                "{file}: the example row must be skipped"
            );
            assert_eq!(e.ignored.len(), 1);
        }
        // A real row in the template's own layout is read in full.
        let f = dir.join("filled.csv");
        let headers: Vec<&str> = TEMPLATE.iter().map(|t| t.1).collect();
        let mut row: Vec<String> = TEMPLATE.iter().map(|t| t.2.to_string()).collect();
        row[1] = "TEST FIXTURE filled row".into();
        row[2] = "TF-1".into();
        row[16] = "".into();
        row[15] = "https://www.example.co.uk/test-fixture".into();
        std::fs::write(
            &f,
            format!(
                "{}\n{}\n",
                csv_line(&headers),
                csv_line(&row.iter().map(String::as_str).collect::<Vec<_>>())
            ),
        )
        .expect("w");
        let pv = preview(&f).expect("pv");
        let e = file_candidates(&list, &f, &opts(&pv.mapping), &dir).expect("cands");
        let i = &e.candidates[0].input;
        assert_eq!(
            (
                i.retailer.as_str(),
                i.price.as_str(),
                i.material.as_str(),
                i.currency.as_str()
            ),
            ("IKEA", "12.99", "Particleboard", "GBP")
        );
        assert_eq!((i.width_mm, i.height_mm, i.depth_mm), (800, 30, 200));
        assert!(
            i.source_note.contains("Retailer product page")
                && i.source_note.contains("Licence: Personal use")
        );
        assert_eq!(i.verification, "needs_checking");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn required_columns_and_supplier_must_be_chosen_and_other_formats_work() {
        let dir = tmpdir("c");
        let f = dir.join("r.csv");
        std::fs::write(
            &f,
            "Name;Code;Price;Width;Unit;Status\nTEST FIXTURE A;1;5,50;60;cm;Verified\n",
        )
        .expect("w");
        let c = test_conn();
        let list = retailers::list(&c).expect("l");
        let mut m = preview(&f).expect("pv").mapping;
        assert!(file_candidates(&list, &f, &opts(&m), &dir)
            .unwrap_err()
            .contains("supplier"));
        let mut o = opts(&m);
        o.default_retailer = "wickes".into();
        let e = file_candidates(&list, &f, &o, &dir).expect("semicolons and a decimal comma");
        let i = &e.candidates[0].input;
        assert_eq!(
            (
                i.retailer.as_str(),
                i.price.as_str(),
                i.width_mm,
                i.verification.as_str()
            ),
            ("Wickes", "5,50", 600, "verified")
        );
        assert_eq!(check(&c, e.candidates).expect("check")[0].errors.len(), 0);
        o.default_retailer = "nowhere".into();
        assert!(file_candidates(&list, &f, &o, &dir).is_err());
        m.insert("price".into(), None);
        let mut o2 = opts(&m);
        o2.default_retailer = "wickes".into();
        assert!(file_candidates(&list, &f, &o2, &dir)
            .unwrap_err()
            .contains("Price"));
        assert!(read_table(&dir.join("x.pdf")).is_err());
        std::fs::write(dir.join("hdr.csv"), "Name,Code\n").expect("w");
        assert!(read_table(&dir.join("hdr.csv"))
            .unwrap_err()
            .contains("no products"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn problem_lists_are_saved_as_spreadsheets() {
        let dir = tmpdir("d");
        let e = dir.join("e.csv");
        write_error_report(
            &e,
            &[RowIssue {
                row: 3,
                message: "Bad, \"quoted\" thing".into(),
            }],
        )
        .expect("report");
        assert!(std::fs::read_to_string(&e)
            .expect("r")
            .contains("\"Bad, \"\"quoted\"\" thing\""));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
