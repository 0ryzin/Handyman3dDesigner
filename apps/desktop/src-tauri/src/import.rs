//! Importing products from CSV or XLSX files the owner prepared. Nothing is fetched from the web:
//! a photo column may only hold the name or path of a picture file on this computer.

use crate::catalogue::{self, ProductInput};
use crate::images;
use crate::util;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// (key, label, header names that map to it automatically)
pub const FIELDS: &[(&str, &str, &[&str])] = &[
    ("retailer", "Retailer", &["retailer", "shop", "store", "supplier", "brand"]),
    ("category", "Category", &["category", "type", "range", "department"]),
    ("name", "Product name", &["name", "productname", "product", "title", "description short"]),
    ("code", "Product code", &["code", "productcode", "sku", "itemcode", "articlenumber", "article", "partnumber", "ref", "reference"]),
    ("description", "Description", &["description", "details", "longdescription", "notes"]),
    ("width", "Width", &["width", "w", "widthmm"]),
    ("height", "Height", &["height", "h", "heightmm"]),
    ("depth", "Depth", &["depth", "d", "depthmm", "length"]),
    ("price", "Price (£)", &["price", "pricegbp", "cost", "unitprice", "rrp", "pricepounds"]),
    ("image", "Photo file", &["image", "photo", "picture", "imagefile", "photofile", "imagepath"]),
    ("url", "Product link", &["url", "link", "producturl", "productlink", "weblink", "website"]),
    ("colour", "Colour", &["colour", "color"]),
    ("finish", "Finish", &["finish", "material"]),
    ("verified", "Last verified", &["lastverified", "verified", "verifieddate", "pricedate", "dateverified", "checked"]),
    ("rooms", "Room types", &["rooms", "roomtypes", "room", "roomtype"]),
    ("model", "3D model reference", &["model", "modelref", "modelfile", "3dmodel", "3dmodelreference", "modelreference"]),
];

pub const TEMPLATE_HEADERS: [&str; 16] = [
    "Retailer", "Category", "Name", "Code", "Description", "Width", "Height", "Depth", "Price", "Photo file",
    "Product link", "Colour", "Finish", "Last verified", "Room types", "3D model reference",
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
    #[serde(default)]
    pub update_existing: bool,
}

fn default_unit() -> String {
    "mm".into()
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RowIssue {
    /// Row number as shown in a spreadsheet (header is row 1).
    pub row: usize,
    pub message: String,
}

#[derive(Serialize, Deserialize, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Report {
    pub created: usize,
    pub updated: usize,
    pub skipped_existing: usize,
    pub photos_added: usize,
    /// Rows that were not imported.
    pub errors: Vec<RowIssue>,
    /// Rows that were imported but had a problem (for example a photo that could not be found).
    pub warnings: Vec<RowIssue>,
}

#[derive(Debug)]
pub struct Table {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

fn norm(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).flat_map(|c| c.to_lowercase()).collect()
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
    let mut wb = open_workbook_auto(path).map_err(|_| "That spreadsheet could not be opened. Is it a valid .xlsx file?".to_string())?;
    let name = wb.sheet_names().first().cloned().ok_or("The spreadsheet has no sheets.")?;
    let range = wb.worksheet_range(&name).map_err(|_| "The first sheet could not be read.".to_string())?;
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
    match path.extension().and_then(|e| e.to_str()).map(|e| e.to_lowercase()).as_deref() {
        Some("csv") | Some("txt") | Some("tsv") => read_csv(path),
        Some("xlsx") | Some("xlsm") | Some("xls") => read_xlsx(path),
        _ => Err("Please choose a .csv or .xlsx file.".into()),
    }
}

pub fn suggest_mapping(headers: &[String]) -> HashMap<String, Option<usize>> {
    let normed: Vec<String> = headers.iter().map(|h| norm(h)).collect();
    let mut used = vec![false; headers.len()];
    let mut out = HashMap::new();
    // Exact header matches first (in field order), so "description" is not stolen by "name".
    for (key, _, names) in FIELDS {
        let mut found = None;
        for (i, h) in normed.iter().enumerate() {
            if !used[i] && names.iter().any(|n| norm(n) == *h) {
                found = Some(i);
                break;
            }
        }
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
            .map(|(k, l, _)| FieldInfo { key: k, label: l, required: matches!(*k, "name" | "code" | "price") })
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
    let lower = raw.to_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("www.") {
        return Err("Photos can't be downloaded from web addresses. Save the picture to this computer and put its file name here.".into());
    }
    let p = PathBuf::from(raw);
    let full = if p.is_absolute() { p } else { base.join(p) };
    if full.is_file() {
        Ok(full)
    } else {
        Err(format!("The photo file “{raw}” was not found next to the spreadsheet."))
    }
}

/// Imports (or, with `dry_run`, only checks) the file. A dry run changes nothing.
pub fn run_import(
    c: &Connection,
    path: &Path,
    opts: &ImportOptions,
    images_dir: &Path,
    dry_run: bool,
) -> Result<Report, String> {
    let table = read_table(path)?;
    for key in ["name", "code", "price"] {
        if opts.mapping.get(key).copied().flatten().is_none() {
            let label = FIELDS.iter().find(|f| f.0 == key).map(|f| f.1).unwrap_or(key);
            return Err(format!("Please choose which column holds the “{label}”."));
        }
    }
    let has_retailer_col = opts.mapping.get("retailer").copied().flatten().is_some();
    let default_retailer = if opts.default_retailer.trim().is_empty() {
        None
    } else {
        Some(
            catalogue::canonical_retailer(&opts.default_retailer)
                .ok_or("The retailer you chose is not one of B&Q, Howdens, IKEA or Wickes.")?,
        )
    };
    if !has_retailer_col && default_retailer.is_none() {
        return Err("Please choose a retailer for these products, or map a retailer column.".into());
    }
    let base = path.parent().unwrap_or(Path::new("."));
    let tx = c.unchecked_transaction().map_err(|e| e.to_string())?;
    let mut report = Report::default();
    for (n, row) in table.rows.iter().enumerate() {
        let rownum = n + 2;
        let fail = |report: &mut Report, m: String| report.errors.push(RowIssue { row: rownum, message: m });
        let g = |k: &str| get(row, &opts.mapping, k);
        let retailer_cell = g("retailer");
        let retailer = if retailer_cell.trim().is_empty() {
            match default_retailer {
                Some(r) => r.to_string(),
                None => {
                    fail(&mut report, "This row has no retailer.".into());
                    continue;
                }
            }
        } else {
            match catalogue::canonical_retailer(&retailer_cell) {
                Some(r) => r.to_string(),
                None => {
                    fail(&mut report, format!("“{retailer_cell}” is not one of B&Q, Howdens, IKEA or Wickes."));
                    continue;
                }
            }
        };
        let mut input = ProductInput {
            retailer: retailer.clone(),
            category: g("category"),
            name: g("name"),
            code: g("code"),
            description: g("description"),
            price: g("price"),
            product_url: g("url"),
            colour: g("colour"),
            finish: g("finish"),
            last_verified: g("verified"),
            model_ref: g("model"),
            room_types: g("rooms")
                .split([',', ';', '/', '|'])
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect(),
            ..ProductInput::default()
        };
        let mut dims = [0i64; 3];
        let mut bad_dim = None;
        for (i, key) in ["width", "height", "depth"].iter().enumerate() {
            match util::parse_dimension_mm(&g(key), &opts.unit) {
                Ok(v) => dims[i] = v,
                Err(e) => bad_dim = Some(format!("{}: {e}", FIELDS.iter().find(|f| f.0 == *key).map(|f| f.1).unwrap_or(key))),
            }
        }
        if let Some(e) = bad_dim {
            fail(&mut report, e);
            continue;
        }
        input.width_mm = dims[0];
        input.height_mm = dims[1];
        input.depth_mm = dims[2];
        if input.code.trim().is_empty() {
            fail(&mut report, "This row has no product code.".into());
            continue;
        }
        let existing = match catalogue::find_by_code(c, &retailer, &input.code) {
            Ok(e) => e,
            Err(e) => {
                fail(&mut report, e);
                continue;
            }
        };
        if let Some(old) = &existing {
            if !opts.update_existing {
                report.skipped_existing += 1;
                continue;
            }
            // Keep what is already stored wherever the file has nothing for that cell.
            let keep = |new: &mut String, old: &str| {
                if new.trim().is_empty() {
                    *new = old.to_string();
                }
            };
            keep(&mut input.category, &old.category);
            keep(&mut input.description, &old.description);
            keep(&mut input.product_url, &old.product_url);
            keep(&mut input.colour, &old.colour);
            keep(&mut input.finish, &old.finish);
            keep(&mut input.last_verified, &old.last_verified);
            keep(&mut input.model_ref, &old.model_ref);
            if input.price.trim().is_empty() {
                input.price = util::pence_plain(old.price_pence);
            }
            if input.room_types.is_empty() {
                input.room_types = old.room_types.clone();
            }
            if dims == [0, 0, 0] {
                input.width_mm = old.width_mm;
                input.height_mm = old.height_mm;
                input.depth_mm = old.depth_mm;
            }
            input.image_file = old.image_file.clone();
            input.id = Some(old.id);
        }
        let photo_cell = g("image");
        let mut photo_added = false;
        if !photo_cell.trim().is_empty() {
            match resolve_photo(photo_cell.trim(), base) {
                Ok(p) => {
                    if dry_run {
                        photo_added = true;
                    } else {
                        match images::import_image(&p, images_dir) {
                            Ok(name) => {
                                input.image_file = name;
                                photo_added = true;
                            }
                            Err(e) => report.warnings.push(RowIssue { row: rownum, message: e }),
                        }
                    }
                }
                Err(e) => report.warnings.push(RowIssue { row: rownum, message: e }),
            }
        }
        match catalogue::save_product(c, &input, "import") {
            Ok(_) => {
                if existing.is_some() {
                    report.updated += 1;
                } else {
                    report.created += 1;
                }
                if photo_added {
                    report.photos_added += 1;
                }
            }
            Err(e) => {
                // A photo stored for a row that then failed is cleaned up later by remove_unused.
                fail(&mut report, e);
            }
        }
    }
    if dry_run {
        tx.rollback().map_err(|e| e.to_string())?;
    } else {
        tx.commit().map_err(|e| e.to_string())?;
    }
    Ok(report)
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

/// An empty template: only the header row. No example products are included.
pub fn write_template(path: &Path) -> Result<(), String> {
    let body = format!("\u{feff}{}\r\n", csv_line(&TEMPLATE_HEADERS));
    std::fs::write(path, body).map_err(|e| format!("The template could not be saved: {e}"))
}

/// Saves the rows that could not be imported, with the reason, so they can be fixed and re-imported.
pub fn write_error_report(path: &Path, report: &Report) -> Result<(), String> {
    let mut body = String::from("\u{feff}");
    body.push_str(&csv_line(&["Row", "Result", "Problem"]));
    body.push_str("\r\n");
    for (list, label) in [(&report.errors, "Not imported"), (&report.warnings, "Imported with a problem")] {
        for i in list {
            body.push_str(&csv_line(&[&i.row.to_string(), label, &i.message]));
            body.push_str("\r\n");
        }
    }
    std::fs::write(path, body).map_err(|e| format!("The report could not be saved: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalogue::{count_products, list_products, test_conn, ProductQuery};

    fn tmpdir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("h3d-imp-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("mkdir");
        d
    }

    fn opts(m: &HashMap<String, Option<usize>>) -> ImportOptions {
        ImportOptions { mapping: m.clone(), default_retailer: String::new(), unit: "mm".into(), update_existing: false }
    }

    fn png(path: &Path) {
        let img = image::RgbaImage::from_pixel(20, 20, image::Rgba([10, 120, 60, 255]));
        img.save(path).expect("png");
    }

    const CSV: &str = "Retailer,SKU,Name,Price,Width,Colour,Last verified,Photo file,Link\n\
        Howdens,H-1,Test base unit,\"1,234.50\",60 cm,White,05/12/2026,pic.png,https://www.example.co.uk/a\n\
        Wickes,W-1,Test tap,19.99,,Chrome,,missing.png,\n\
        Screwfix,S-1,Bad shop,5,,,,,\n\
        IKEA,I-1,Bad price,12.345,,,,,\n\
        IKEA,,No code,5,,,,,\n\
        IKEA,I-2,Bad link,5,,,,,http://insecure.example.com\n\
        IKEA,I-3,Web photo,5,,,,https://x.com/p.jpg,\n";

    #[test]
    fn mapping_is_guessed_from_headers() {
        let h: Vec<String> = ["Shop", "Item Code", "Product Name", "Description", "Price (GBP)", "Colour", "Photo", "URL"].iter().map(|s| s.to_string()).collect();
        let m = suggest_mapping(&h);
        assert_eq!(m["retailer"], Some(0));
        assert_eq!(m["code"], Some(1));
        assert_eq!(m["name"], Some(2));
        assert_eq!(m["description"], Some(3));
        assert_eq!(m["price"], Some(4));
        assert_eq!(m["colour"], Some(5));
        assert_eq!(m["image"], Some(6));
        assert_eq!(m["url"], Some(7));
        assert_eq!(m["width"], None);
    }

    #[test]
    fn csv_import_reports_each_problem_and_imports_the_good_rows() {
        let dir = tmpdir("a");
        png(&dir.join("pic.png"));
        let f = dir.join("p.csv");
        std::fs::write(&f, CSV).expect("write");
        let c = test_conn();
        let pv = preview(&f).expect("preview");
        assert_eq!(pv.row_count, 7);
        assert_eq!(pv.mapping["code"], Some(1));
        let o = opts(&pv.mapping);
        let imgs = dir.join("images");

        let dry = run_import(&c, &f, &o, &imgs, true).expect("dry");
        assert_eq!((dry.created, dry.errors.len()), (3, 4), "{dry:?}");
        assert_eq!(count_products(&c).expect("n"), 0, "a dry run changes nothing");
        assert!(!imgs.exists(), "and stores no photos");

        let r = run_import(&c, &f, &o, &imgs, false).expect("import");
        assert_eq!((r.created, r.updated, r.photos_added), (3, 0, 1), "{r:?}");
        let rows: Vec<usize> = r.errors.iter().map(|e| e.row).collect();
        assert_eq!(rows, vec![4, 5, 6, 7], "{:?}", r.errors);
        assert!(r.errors[0].message.contains("Screwfix"));
        assert!(r.errors[1].message.contains("decimal places"));
        assert!(r.errors[2].message.contains("product code"));
        assert!(r.errors[3].message.contains("https://"), "{:?}", r.errors[3]);
        assert_eq!(r.warnings.len(), 2, "{:?}", r.warnings);
        assert!(r.warnings[0].message.contains("missing.png"));
        assert!(r.warnings[1].message.contains("can't be downloaded"));

        let p = catalogue::find_by_code(&c, "Howdens", "H-1").expect("find").expect("exists");
        assert_eq!(p.price_pence, 123_450);
        assert_eq!(p.width_mm, 600, "60 cm");
        assert_eq!(p.last_verified, "2026-12-05");
        assert_eq!(p.source, "import");
        assert!(catalogue::valid_image_name(&p.image_file));
        assert!(imgs.join(&p.image_file).exists());
        assert!(catalogue::find_by_code(&c, "Wickes", "W-1").expect("w").is_some_and(|p| p.image_file.is_empty()), "missing photo: product still imported");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn web_photo_addresses_are_never_followed() {
        let dir = tmpdir("b");
        let f = dir.join("p.csv");
        std::fs::write(&f, "Retailer,Code,Name,Price,Photo\nIKEA,I-3,Web photo,5,https://x.com/p.jpg\n").expect("w");
        let c = test_conn();
        let m = preview(&f).expect("pv").mapping;
        let r = run_import(&c, &f, &opts(&m), &dir.join("i"), false).expect("run");
        assert_eq!(r.created, 1);
        assert!(r.warnings[0].message.contains("can't be downloaded"));
        assert!(!dir.join("i").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn existing_products_are_skipped_or_updated_without_losing_data() {
        let dir = tmpdir("c");
        let c = test_conn();
        let mut first = catalogue::sample_input("IKEA", "X1");
        first.colour = "Birch".into();
        first.description = "Keep me".into();
        catalogue::save_product(&c, &first, "manual").expect("seed");
        let f = dir.join("u.csv");
        std::fs::write(&f, "Code,Name,Price,Colour\nX1,New name,20.00,\n").expect("w");
        let m = preview(&f).expect("pv").mapping;
        let mut o = opts(&m);
        o.default_retailer = "ikea".into();
        let r = run_import(&c, &f, &o, &dir, false).expect("skip");
        assert_eq!((r.created, r.updated, r.skipped_existing), (0, 0, 1));
        o.update_existing = true;
        let r = run_import(&c, &f, &o, &dir, false).expect("update");
        assert_eq!((r.created, r.updated), (0, 1));
        let p = catalogue::find_by_code(&c, "IKEA", "X1").expect("f").expect("e");
        assert_eq!((p.name.as_str(), p.price_pence), ("New name", 2000));
        assert_eq!((p.colour.as_str(), p.description.as_str()), ("Birch", "Keep me"), "empty cells keep stored values");
        assert_eq!(count_products(&c).expect("n"), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn required_columns_and_retailer_must_be_chosen() {
        let dir = tmpdir("d");
        let f = dir.join("r.csv");
        std::fs::write(&f, "Name,Code,Price\nA,1,5\n").expect("w");
        let c = test_conn();
        let mut m = preview(&f).expect("pv").mapping;
        let e = run_import(&c, &f, &opts(&m), &dir, false).expect_err("no retailer");
        assert!(e.contains("retailer"), "{e}");
        m.insert("price".into(), None);
        let mut o = opts(&m);
        o.default_retailer = "Wickes".into();
        let e = run_import(&c, &f, &o, &dir, false).expect_err("no price");
        assert!(e.contains("Price"), "{e}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn semicolon_files_bom_and_bad_extensions() {
        let dir = tmpdir("e");
        let f = dir.join("s.csv");
        std::fs::write(&f, "\u{feff}Retailer;Code;Name;Price\nWickes;1;Thing;5,50\n").expect("w");
        let c = test_conn();
        let m = preview(&f).expect("pv").mapping;
        let r = run_import(&c, &f, &opts(&m), &dir, false).expect("run");
        assert_eq!(r.created, 1, "{r:?}");
        assert_eq!(list_products(&c, &ProductQuery::default()).expect("l")[0].price_pence, 550);
        assert!(read_table(&dir.join("x.pdf")).is_err());
        std::fs::write(dir.join("empty.csv"), "").expect("w");
        assert!(read_table(&dir.join("empty.csv")).is_err());
        std::fs::write(dir.join("hdr.csv"), "Name,Code\n").expect("w");
        assert!(read_table(&dir.join("hdr.csv")).unwrap_err().contains("no products"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn template_has_headers_only_and_maps_to_everything() {
        let dir = tmpdir("f");
        let t = dir.join("t.csv");
        write_template(&t).expect("template");
        let text = std::fs::read_to_string(&t).expect("read");
        assert_eq!(text.lines().count(), 1, "no invented example products");
        let headers: Vec<String> = TEMPLATE_HEADERS.iter().map(|s| s.to_string()).collect();
        let m = suggest_mapping(&headers);
        for (key, _, _) in FIELDS {
            assert!(m[*key].is_some(), "template column for {key} is not recognised");
        }
        let rep = Report {
            errors: vec![RowIssue { row: 3, message: "Bad, \"quoted\" thing".into() }],
            ..Report::default()
        };
        let e = dir.join("e.csv");
        write_error_report(&e, &rep).expect("report");
        assert!(std::fs::read_to_string(&e).expect("r").contains("\"Bad, \"\"quoted\"\" thing\""));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
