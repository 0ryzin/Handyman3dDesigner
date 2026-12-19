//! Local SQLite storage for customers and projects.

use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Room types a project can start with. The room model itself is not limited to these.
pub const ROOM_TYPES: [&str; 5] = ["kitchen", "bathroom", "bedroom", "utility", "other"];

pub fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn es(e: rusqlite::Error) -> String {
    e.to_string()
}

// ---------------------------------------------------------------------------
// Schema and migrations
// ---------------------------------------------------------------------------

/// Schema version this build reads and writes.
pub const LATEST_SCHEMA: i32 = 13;

/// Development build 1 schema (customers always required for a project).
const V1: &str = "
CREATE TABLE IF NOT EXISTS customers (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    phone TEXT NOT NULL DEFAULT '',
    email TEXT NOT NULL DEFAULT '',
    address TEXT NOT NULL DEFAULT '',
    notes TEXT NOT NULL DEFAULT '',
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS projects (
    id INTEGER PRIMARY KEY,
    customer_id INTEGER NOT NULL REFERENCES customers(id),
    name TEXT NOT NULL,
    room_type TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    last_opened_at INTEGER
);
CREATE TABLE IF NOT EXISTS products (
    id INTEGER PRIMARY KEY,
    retailer TEXT NOT NULL,
    category TEXT NOT NULL,
    name TEXT NOT NULL,
    code TEXT NOT NULL,
    width_mm INTEGER NOT NULL,
    height_mm INTEGER NOT NULL,
    depth_mm INTEGER NOT NULL,
    price_pence INTEGER NOT NULL,
    price_date TEXT NOT NULL,
    source TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    room_types TEXT NOT NULL DEFAULT '',
    UNIQUE (retailer, code)
);
";

/// Schema 2: a project's customer is optional. A one-off job keeps its contact
/// details on the project itself. Existing projects keep their customer link.
const V2: &str = "
CREATE TABLE projects_v2 (
    id INTEGER PRIMARY KEY,
    customer_id INTEGER REFERENCES customers(id),
    contact_name TEXT NOT NULL DEFAULT '',
    contact_phone TEXT NOT NULL DEFAULT '',
    contact_email TEXT NOT NULL DEFAULT '',
    contact_address TEXT NOT NULL DEFAULT '',
    contact_notes TEXT NOT NULL DEFAULT '',
    name TEXT NOT NULL,
    room_type TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    last_opened_at INTEGER
);
INSERT INTO projects_v2 (id, customer_id, name, room_type, created_at, updated_at, last_opened_at)
    SELECT id, customer_id, name, room_type, created_at, updated_at, last_opened_at FROM projects;
DROP TABLE projects;
ALTER TABLE projects_v2 RENAME TO projects;
CREATE INDEX idx_projects_customer ON projects(customer_id);
";

/// Schema 3: the real catalogue. Products gain photo, link, colour, finish, verified
/// date and model reference; the 40 invented development-build-1 sample products are
/// dropped (a backup is taken before any migration); projects get a basket whose
/// lines are price snapshots, so later catalogue edits never silently change a saved basket.
const V3: &str = "
CREATE TABLE products_v3 (
    id INTEGER PRIMARY KEY,
    retailer TEXT NOT NULL,
    category TEXT NOT NULL DEFAULT '',
    name TEXT NOT NULL,
    code TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    width_mm INTEGER NOT NULL DEFAULT 0,
    height_mm INTEGER NOT NULL DEFAULT 0,
    depth_mm INTEGER NOT NULL DEFAULT 0,
    price_pence INTEGER NOT NULL,
    currency TEXT NOT NULL DEFAULT 'GBP',
    image_file TEXT NOT NULL DEFAULT '',
    product_url TEXT NOT NULL DEFAULT '',
    colour TEXT NOT NULL DEFAULT '',
    finish TEXT NOT NULL DEFAULT '',
    last_verified TEXT NOT NULL DEFAULT '',
    model_ref TEXT NOT NULL DEFAULT '',
    room_types TEXT NOT NULL DEFAULT '',
    source TEXT NOT NULL DEFAULT 'manual',
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    UNIQUE (retailer, code)
);
INSERT INTO products_v3 (id, retailer, category, name, code, description, width_mm, height_mm, depth_mm,
                         price_pence, last_verified, room_types, source, created_at, updated_at)
    SELECT id, retailer, category, name, code, description, width_mm, height_mm, depth_mm,
           price_pence, price_date, room_types, source,
           CAST(strftime('%s','now') AS INTEGER), CAST(strftime('%s','now') AS INTEGER)
    FROM products WHERE source <> 'sample';
DROP TABLE products;
ALTER TABLE products_v3 RENAME TO products;
CREATE INDEX idx_products_retailer ON products(retailer, category);
CREATE TABLE basket_items (
    id INTEGER PRIMARY KEY,
    project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    product_id INTEGER REFERENCES products(id) ON DELETE SET NULL,
    retailer TEXT NOT NULL,
    name TEXT NOT NULL,
    code TEXT NOT NULL,
    product_url TEXT NOT NULL DEFAULT '',
    image_file TEXT NOT NULL DEFAULT '',
    width_mm INTEGER NOT NULL DEFAULT 0,
    height_mm INTEGER NOT NULL DEFAULT 0,
    depth_mm INTEGER NOT NULL DEFAULT 0,
    unit_price_pence INTEGER NOT NULL,
    currency TEXT NOT NULL DEFAULT 'GBP',
    price_verified TEXT NOT NULL DEFAULT '',
    quantity INTEGER NOT NULL CHECK (quantity >= 1 AND quantity <= 9999),
    added_at INTEGER NOT NULL
);
CREATE INDEX idx_basket_project ON basket_items(project_id);
";


/// Schema 4: the assisted catalogue. Suppliers become data (so sources beyond the first four can
/// be added), products gain a verification state, material, photo rights and a source note, and
/// every price change is kept in a dated history. Existing manual entries that carry a checked
/// date count as verified; photos the owner already chose count as their own.
const V4: &str = "
CREATE TABLE retailers (
    name TEXT PRIMARY KEY COLLATE NOCASE,
    hosts TEXT NOT NULL DEFAULT '',
    aliases TEXT NOT NULL DEFAULT '',
    kind TEXT NOT NULL DEFAULT 'retailer',
    builtin INTEGER NOT NULL DEFAULT 0
);
INSERT INTO retailers (name, hosts, aliases, kind, builtin) VALUES
    ('B&Q', 'diy.com', 'bq,bandq,bnq', 'retailer', 1),
    ('Howdens', 'howdens.com', 'howdensjoinery', 'retailer', 1),
    ('IKEA', 'ikea.com', '', 'retailer', 1),
    ('Wickes', 'wickes.co.uk', '', 'retailer', 1);
ALTER TABLE products ADD COLUMN material TEXT NOT NULL DEFAULT '';
ALTER TABLE products ADD COLUMN verification TEXT NOT NULL DEFAULT 'needs_checking';
ALTER TABLE products ADD COLUMN image_rights TEXT NOT NULL DEFAULT '';
ALTER TABLE products ADD COLUMN source_note TEXT NOT NULL DEFAULT '';
UPDATE products SET verification = 'verified' WHERE last_verified <> '';
UPDATE products SET image_rights = 'own' WHERE image_file <> '';
UPDATE products SET source = 'spreadsheet' WHERE source = 'import';
UPDATE products SET room_types = REPLACE(room_types, 'other', 'general');
CREATE TABLE price_history (
    id INTEGER PRIMARY KEY,
    product_id INTEGER NOT NULL REFERENCES products(id) ON DELETE CASCADE,
    price_pence INTEGER NOT NULL,
    recorded_on TEXT NOT NULL,
    note TEXT NOT NULL DEFAULT ''
);
CREATE INDEX idx_price_history_product ON price_history(product_id, recorded_on);
INSERT INTO price_history (product_id, price_pence, recorded_on, note)
    SELECT id, price_pence,
           CASE WHEN last_verified <> '' THEN last_verified ELSE date(created_at, 'unixepoch') END,
           'Carried over from an earlier version'
    FROM products;
";

/// Ordered, append-only list of schema steps.
/// V5: each project's room design (the list of edits; see `design.rs`).
const V5: &str = "
CREATE TABLE project_designs (
    project_id INTEGER PRIMARY KEY REFERENCES projects(id) ON DELETE CASCADE,
    doc TEXT NOT NULL,
    updated_at INTEGER NOT NULL
);
";

/// V6: retailer browsing. Products can keep the web address of the retailer's picture (shown live,
/// never downloaded) and the availability the page stated. Retailers get their website, a switch
/// for showing their pictures, and links from the app's categories to the retailer's own pages.
/// Only addresses confirmed to exist are seeded; the user can add more from the Shop window.
const V6: &str = "
ALTER TABLE products ADD COLUMN image_url TEXT NOT NULL DEFAULT '';
ALTER TABLE products ADD COLUMN availability TEXT NOT NULL DEFAULT '';
ALTER TABLE retailers ADD COLUMN website TEXT NOT NULL DEFAULT '';
ALTER TABLE retailers ADD COLUMN show_pictures INTEGER NOT NULL DEFAULT 1;
UPDATE retailers SET website = 'https://www.diy.com/' WHERE name = 'B&Q';
UPDATE retailers SET website = 'https://www.howdens.com/' WHERE name = 'Howdens';
UPDATE retailers SET website = 'https://www.ikea.com/gb/en/' WHERE name = 'IKEA';
UPDATE retailers SET website = 'https://www.wickes.co.uk/' WHERE name = 'Wickes';
CREATE TABLE retailer_links (
    retailer TEXT NOT NULL COLLATE NOCASE,
    room TEXT NOT NULL,
    category TEXT NOT NULL,
    url TEXT NOT NULL,
    added_by TEXT NOT NULL DEFAULT 'user',
    added_on TEXT NOT NULL DEFAULT '',
    PRIMARY KEY (retailer, room, category)
);
INSERT INTO retailer_links (retailer, room, category, url, added_by, added_on) VALUES
    ('B&Q', 'kitchen', 'Base cabinets', 'https://www.diy.com/departments/kitchen/kitchen-cabinets/cabinet-units/DIY824279.cat', 'builtin', '2026-12-10'),
    ('B&Q', 'kitchen', 'Wall cabinets', 'https://www.diy.com/departments/kitchen/kitchen-cabinets/cabinet-units/DIY824279.cat', 'builtin', '2026-12-10'),
    ('B&Q', 'kitchen', 'Tall cabinets', 'https://www.diy.com/departments/kitchen/kitchen-cabinets/cabinet-units/DIY824279.cat', 'builtin', '2026-12-10'),
    ('B&Q', 'kitchen', 'Sink units', 'https://www.diy.com/kitchen/kitchen-cabinets/complete-kitchen-units.cat', 'builtin', '2026-12-10'),
    ('Howdens', 'kitchen', 'Base cabinets', 'https://www.howdens.com/kitchens/kitchen-units/kitchen-cabinets/ready-assembled-kitchen-cabinets', 'builtin', '2026-12-10'),
    ('Howdens', 'kitchen', 'Wall cabinets', 'https://www.howdens.com/kitchens/kitchen-units/kitchen-cabinets/ready-assembled-kitchen-cabinets', 'builtin', '2026-12-10'),
    ('Howdens', 'kitchen', 'Tall cabinets', 'https://www.howdens.com/kitchens/kitchen-units/kitchen-cabinets/ready-assembled-kitchen-cabinets', 'builtin', '2026-12-10'),
    ('IKEA', 'kitchen', 'Base cabinets', 'https://www.ikea.com/gb/en/cat/kitchens-ka001/', 'builtin', '2026-12-10'),
    ('IKEA', 'kitchen', 'Wall cabinets', 'https://www.ikea.com/gb/en/cat/kitchens-ka001/', 'builtin', '2026-12-10'),
    ('IKEA', 'kitchen', 'Handles', 'https://www.ikea.com/gb/en/cat/knobs-handles-for-metod-23611', 'builtin', '2026-12-10'),
    ('Wickes', 'kitchen', 'Base cabinets', 'https://www.wickes.co.uk/Products/Kitchens/Kitchen-Cabinets/c/1060008', 'builtin', '2026-12-10'),
    ('Wickes', 'kitchen', 'Wall cabinets', 'https://www.wickes.co.uk/Products/Kitchens/Kitchen-Cabinets/c/1060008', 'builtin', '2026-12-10'),
    ('Wickes', 'kitchen', 'Tall cabinets', 'https://www.wickes.co.uk/Products/Kitchens/Kitchen-Cabinets/c/1060008', 'builtin', '2026-12-10');
";

/// V7: the built-in product catalogue (Shop). A catalogue product can carry its product details
/// (mounting, doors, drawers, basin and so on, each marked verified, uncertain or missing) and the
/// Shop entry it came from. Pictures and prices read later from a product's own page are kept
/// separately, so the shipped details are never overwritten.
const V7: &str = "
ALTER TABLE products ADD COLUMN spec TEXT NOT NULL DEFAULT '';
ALTER TABLE products ADD COLUMN shop_key TEXT NOT NULL DEFAULT '';
CREATE TABLE shop_refresh (
    key TEXT PRIMARY KEY,
    image_url TEXT NOT NULL DEFAULT '',
    price_pence INTEGER NOT NULL DEFAULT 0,
    availability TEXT NOT NULL DEFAULT '',
    checked_at INTEGER NOT NULL DEFAULT 0,
    problem TEXT NOT NULL DEFAULT ''
);
";

/// V8: basket lines can be marked bought or supplied, and can carry a price typed in by hand
/// (e.g. a Howdens trade price), kept apart from the catalogue's price.
const V8: &str = "
ALTER TABLE basket_items ADD COLUMN supplied INTEGER NOT NULL DEFAULT 0;
ALTER TABLE basket_items ADD COLUMN price_entered INTEGER NOT NULL DEFAULT 0;
";

/// V9: a basket line for a floor or wall material can follow the room (its quantity is worked out
/// from the room's measurements and updates when they change, until the person sets it by hand).
/// Lines can also be labour or other items typed in by hand ("labour", "manual"), with their own
/// category, kept apart from catalogue products ("product") and room materials.
const V9: &str = "
ALTER TABLE basket_items ADD COLUMN follows_room INTEGER NOT NULL DEFAULT 0;
ALTER TABLE basket_items ADD COLUMN line_kind TEXT NOT NULL DEFAULT 'product';
ALTER TABLE basket_items ADD COLUMN line_category TEXT NOT NULL DEFAULT '';
";

/// Ready for Smart Check (a later version): each product check is kept with when, how and where
/// it was made, and each retailer has its own refresh interval. Nothing checks automatically yet.
const V10: &str = "
CREATE TABLE product_checks (
  id INTEGER PRIMARY KEY,
  product_key TEXT NOT NULL,
  retailer TEXT NOT NULL,
  checked_at TEXT NOT NULL,
  price_pence INTEGER,
  availability TEXT NOT NULL DEFAULT '',
  source TEXT NOT NULL DEFAULT '',
  method TEXT NOT NULL DEFAULT 'manual'
);
CREATE INDEX product_checks_key ON product_checks(product_key, checked_at);
CREATE TABLE retailer_check_policy (
  retailer TEXT PRIMARY KEY,
  refresh_days INTEGER NOT NULL,
  automatic INTEGER NOT NULL DEFAULT 0,
  note TEXT NOT NULL DEFAULT ''
);
INSERT INTO retailer_check_policy (retailer, refresh_days, automatic, note) VALUES
  ('B&Q', 14, 0, 'Prices change often; product pages can be read in a browser.'),
  ('Wickes', 14, 0, 'Prices change often; product pages can be read in a browser.'),
  ('IKEA', 30, 0, 'Prices change less often; product pages can be read in a browser.'),
  ('Howdens', 90, 0, 'Trade prices need a Howdens trade account: sizes and availability only.');
";

/// Smart Check proper: each check records how it went (and the price before it), and trade prices
/// the user brings in from their own account (Howdens quotes and price lists) are kept per account.
const V11: &str = "
ALTER TABLE product_checks ADD COLUMN status TEXT NOT NULL DEFAULT 'ok';
ALTER TABLE product_checks ADD COLUMN message TEXT NOT NULL DEFAULT '';
ALTER TABLE product_checks ADD COLUMN previous_price_pence INTEGER;
UPDATE retailer_check_policy SET automatic = 1, note = 'Product pages are read in the background, a few at a time.' WHERE retailer = 'IKEA';
UPDATE retailer_check_policy SET note = 'The site refuses programs: check a product by opening it in the Shop window.' WHERE retailer IN ('B&Q', 'Wickes');
UPDATE retailer_check_policy SET note = 'Trade prices come from your own Howdens quote or price list (Import trade prices).' WHERE retailer = 'Howdens';
CREATE TABLE trade_prices (
  product_key TEXT NOT NULL,
  retailer TEXT NOT NULL,
  code TEXT NOT NULL,
  account TEXT NOT NULL DEFAULT '',
  price_pence INTEGER NOT NULL,
  includes_vat INTEGER NOT NULL,
  checked_at TEXT NOT NULL,
  source TEXT NOT NULL DEFAULT '',
  PRIMARY KEY (product_key, account)
);
CREATE TABLE smartcheck_state (
  key TEXT PRIMARY KEY,
  value TEXT NOT NULL
);
";

/// Howdens prices remember the VAT rate they were converted at, so switching the account used for
/// quotes can re-apply that account's prices exactly. Product textures from the user's own images.
const V12: &str = "
ALTER TABLE trade_prices ADD COLUMN vat_percent REAL;
UPDATE retailer_check_policy SET note = 'The site refuses programs: check the price on its website and record it with \"I checked this price\".' WHERE retailer IN ('B&Q', 'Wickes');
CREATE TABLE product_textures (
  product_key TEXT PRIMARY KEY,
  file TEXT NOT NULL,
  width_mm REAL NOT NULL,
  height_mm REAL NOT NULL,
  note TEXT NOT NULL DEFAULT '',
  added_at TEXT NOT NULL
);
";

/// Smart Check's price changes and products needing attention stay listed until reviewed (checks
/// made before this update count as seen).
const V13: &str = "
ALTER TABLE product_checks ADD COLUMN reviewed INTEGER NOT NULL DEFAULT 0;
UPDATE product_checks SET reviewed = 1;
";

pub const MIGRATIONS: &[(i32, &str)] =
    &[(1, V1), (2, V2), (3, V3), (4, V4), (5, V5), (6, V6), (7, V7), (8, V8), (9, V9), (10, V10), (11, V11), (12, V12), (13, V13)];

const NEWER: &str = "This data file was made by a newer version of Handyman 3D Designer. \
Please update the app. Your data has not been changed.";

pub fn user_version(c: &Connection) -> Result<i32, String> {
    c.query_row("PRAGMA user_version", [], |r| r.get(0))
        .map_err(es)
}

/// Brings the database up to the newest step in `steps`.
///
/// All pending steps run in ONE transaction with foreign-key checking verified
/// before commit, so a failure leaves the database exactly as it was.
pub fn migrate(c: &mut Connection, steps: &[(i32, &str)]) -> Result<(), String> {
    let current = user_version(c)?;
    let target = steps.iter().map(|s| s.0).max().unwrap_or(current);
    if current > target {
        return Err(NEWER.into());
    }
    if current == target {
        return c.execute_batch("PRAGMA foreign_keys = ON;").map_err(es);
    }
    c.execute_batch("PRAGMA foreign_keys = OFF;").map_err(es)?;
    let result = run_steps(c, steps, current, target);
    let on = c.execute_batch("PRAGMA foreign_keys = ON;").map_err(es);
    result?;
    on
}

fn run_steps(
    c: &mut Connection,
    steps: &[(i32, &str)],
    current: i32,
    target: i32,
) -> Result<(), String> {
    let tx = c.transaction().map_err(es)?;
    for (v, sql) in steps.iter().filter(|(v, _)| *v > current) {
        tx.execute_batch(sql)
            .map_err(|e| format!("Updating your data to version {v} failed: {e}"))?;
    }
    tx.pragma_update(None, "user_version", target).map_err(es)?;
    let bad: i64 = tx
        .query_row("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |r| {
            r.get(0)
        })
        .map_err(es)?;
    if bad > 0 {
        return Err(
            "Updating your data failed its consistency check, so nothing was changed.".into(),
        );
    }
    tx.commit().map_err(es)
}

/// In-memory or fresh databases: migrate straight to the latest schema.
#[cfg(test)]
pub fn init(c: &mut Connection) -> Result<(), String> {
    migrate(c, MIGRATIONS)
}

pub fn backups_dir(db_path: &Path) -> PathBuf {
    db_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("backups")
}

const KEEP_BACKUPS: usize = 5;

fn backup_before_migration(db_path: &Path, from: i32) -> Result<PathBuf, String> {
    let dir = backups_dir(db_path);
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("Could not create the backup folder: {e}"))?;
    let name = format!("handyman3d-schema{from}-before-update-{}.sqlite", now());
    let dest = dir.join(name);
    std::fs::copy(db_path, &dest)
        .map_err(|e| format!("Could not back up your data before updating it: {e}"))?;
    // Keep only the newest few backups.
    let mut files: Vec<(std::time::SystemTime, PathBuf)> = std::fs::read_dir(&dir)
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .filter(|e| {
                    e.file_name()
                        .to_string_lossy()
                        .starts_with("handyman3d-schema")
                })
                .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
                .collect()
        })
        .unwrap_or_default();
    files.sort();
    while files.len() > KEEP_BACKUPS {
        let (_, p) = files.remove(0);
        let _ = std::fs::remove_file(p);
    }
    Ok(dest)
}

/// Opens (creating if needed) the database. An existing older database is copied
/// to the backups folder first, then migrated. A database from a newer app
/// version is refused untouched.
pub fn open(path: &Path) -> Result<Connection, String> {
    let existed = path.metadata().map(|m| m.len() > 0).unwrap_or(false);
    if existed {
        let version = {
            let probe = Connection::open(path).map_err(es)?;
            user_version(&probe)?
        };
        if version > LATEST_SCHEMA {
            return Err(NEWER.into());
        }
        if version > 0 && version < LATEST_SCHEMA {
            backup_before_migration(path, version)?;
        }
    }
    let mut c = Connection::open(path).map_err(es)?;
    migrate(&mut c, MIGRATIONS)?;
    Ok(c)
}

/// Counts used by the start-up self test.
pub fn stats(c: &Connection) -> Result<(i32, i64, i64), String> {
    let customers: i64 = c
        .query_row("SELECT COUNT(*) FROM customers", [], |r| r.get(0))
        .map_err(es)?;
    let projects: i64 = c
        .query_row("SELECT COUNT(*) FROM projects", [], |r| r.get(0))
        .map_err(es)?;
    Ok((user_version(c)?, customers, projects))
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Customer {
    pub id: i64,
    pub name: String,
    pub phone: String,
    pub email: String,
    pub address: String,
    pub notes: String,
    pub project_count: i64,
    pub updated_at: i64,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CustomerInput {
    pub id: Option<i64>,
    pub name: String,
    #[serde(default)]
    pub phone: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub address: String,
    #[serde(default)]
    pub notes: String,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: i64,
    /// `None` for a one-off job whose contact details live on the project.
    pub customer_id: Option<i64>,
    pub is_one_off: bool,
    pub customer_name: String,
    pub customer_phone: String,
    pub customer_email: String,
    pub customer_address: String,
    pub name: String,
    pub room_type: String,
    pub created_at: i64,
    pub updated_at: i64,
    pub last_opened_at: Option<i64>,
}

/// Contact details for a one-off job (not stored as a customer).
#[derive(Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct ContactInput {
    pub name: String,
    #[serde(default)]
    pub phone: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub address: String,
}

fn like(q: &str) -> String {
    format!("%{}%", q.trim())
}

fn customer_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<Customer> {
    Ok(Customer {
        id: r.get(0)?,
        name: r.get(1)?,
        phone: r.get(2)?,
        email: r.get(3)?,
        address: r.get(4)?,
        notes: r.get(5)?,
        updated_at: r.get(6)?,
        project_count: r.get(7)?,
    })
}

const CUSTOMER_SELECT: &str =
    "SELECT c.id, c.name, c.phone, c.email, c.address, c.notes, c.updated_at,
        (SELECT COUNT(*) FROM projects p WHERE p.customer_id = c.id)
     FROM customers c";

pub fn list_customers(c: &Connection, query: &str) -> Result<Vec<Customer>, String> {
    let sql = format!(
        "{CUSTOMER_SELECT} WHERE c.name LIKE ?1 OR c.phone LIKE ?1 OR c.email LIKE ?1 OR c.address LIKE ?1
         ORDER BY c.name COLLATE NOCASE"
    );
    let mut st = c.prepare(&sql).map_err(es)?;
    let rows = st
        .query_map(params![like(query)], customer_row)
        .map_err(es)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(es)
}

pub fn get_customer(c: &Connection, id: i64) -> Result<Customer, String> {
    let sql = format!("{CUSTOMER_SELECT} WHERE c.id = ?1");
    c.query_row(&sql, params![id], customer_row)
        .map_err(|_| "That customer could not be found.".to_string())
}

pub fn save_customer(c: &Connection, input: &CustomerInput) -> Result<Customer, String> {
    let name = input.name.trim();
    if name.is_empty() {
        return Err("Please enter the customer's name.".into());
    }
    let t = now();
    let id = match input.id {
        Some(id) => {
            let n = c
                .execute(
                    "UPDATE customers SET name=?1, phone=?2, email=?3, address=?4, notes=?5, updated_at=?6 WHERE id=?7",
                    params![name, input.phone.trim(), input.email.trim(), input.address.trim(), input.notes.trim(), t, id],
                )
                .map_err(es)?;
            if n == 0 {
                return Err("That customer could not be found.".into());
            }
            id
        }
        None => {
            c.execute(
                "INSERT INTO customers (name, phone, email, address, notes, created_at, updated_at) VALUES (?1,?2,?3,?4,?5,?6,?6)",
                params![name, input.phone.trim(), input.email.trim(), input.address.trim(), input.notes.trim(), t],
            )
            .map_err(es)?;
            c.last_insert_rowid()
        }
    };
    get_customer(c, id)
}

pub fn delete_customer(c: &Connection, id: i64) -> Result<(), String> {
    let n: i64 = c
        .query_row(
            "SELECT COUNT(*) FROM projects WHERE customer_id=?1",
            params![id],
            |r| r.get(0),
        )
        .map_err(es)?;
    if n > 0 {
        return Err(format!(
            "This customer still has {n} project{}. Delete or move those first.",
            if n == 1 { "" } else { "s" }
        ));
    }
    c.execute("DELETE FROM customers WHERE id=?1", params![id])
        .map_err(es)?;
    Ok(())
}

fn project_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<Project> {
    let customer_id: Option<i64> = r.get(1)?;
    Ok(Project {
        id: r.get(0)?,
        customer_id,
        is_one_off: customer_id.is_none(),
        customer_name: r.get(2)?,
        customer_phone: r.get(3)?,
        customer_email: r.get(4)?,
        customer_address: r.get(5)?,
        name: r.get(6)?,
        room_type: r.get(7)?,
        created_at: r.get(8)?,
        updated_at: r.get(9)?,
        last_opened_at: r.get(10)?,
    })
}

const PROJECT_SELECT: &str = "SELECT p.id, p.customer_id,
        COALESCE(c.name, p.contact_name), COALESCE(c.phone, p.contact_phone),
        COALESCE(c.email, p.contact_email), COALESCE(c.address, p.contact_address),
        p.name, p.room_type, p.created_at, p.updated_at, p.last_opened_at
     FROM projects p LEFT JOIN customers c ON c.id = p.customer_id";

pub fn list_projects(c: &Connection, query: &str, sort: &str) -> Result<Vec<Project>, String> {
    let order = match sort {
        "name" => "p.name COLLATE NOCASE",
        "customer" => "COALESCE(c.name, p.contact_name) COLLATE NOCASE, p.name COLLATE NOCASE",
        _ => "COALESCE(p.last_opened_at, p.updated_at) DESC, p.id DESC",
    };
    let sql = format!(
        "{PROJECT_SELECT} WHERE p.name LIKE ?1 OR COALESCE(c.name, p.contact_name) LIKE ?1 OR p.room_type LIKE ?1 ORDER BY {order}"
    );
    let mut st = c.prepare(&sql).map_err(es)?;
    let rows = st
        .query_map(params![like(query)], project_row)
        .map_err(es)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(es)
}

pub fn get_project(c: &Connection, id: i64) -> Result<Project, String> {
    let sql = format!("{PROJECT_SELECT} WHERE p.id = ?1");
    c.query_row(&sql, params![id], project_row)
        .map_err(|_| "That project could not be found.".to_string())
}

/// Creates a project for an existing customer (`customer_id`) or a one-off job
/// (`contact`). Exactly one of the two must be given.
pub fn create_project(
    c: &Connection,
    customer_id: Option<i64>,
    contact: Option<&ContactInput>,
    name: &str,
    room_type: &str,
) -> Result<Project, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Please enter a project name.".into());
    }
    if !ROOM_TYPES.contains(&room_type) {
        return Err("Please choose a room type.".into());
    }
    let t = now();
    match (customer_id, contact) {
        (Some(id), None) => {
            get_customer(c, id)?;
            c.execute(
                "INSERT INTO projects (customer_id, name, room_type, created_at, updated_at, last_opened_at) VALUES (?1,?2,?3,?4,?4,?4)",
                params![id, name, room_type, t],
            )
            .map_err(es)?;
        }
        (None, Some(ct)) => {
            let who = ct.name.trim();
            if who.is_empty() {
                return Err("Please enter the customer's name.".into());
            }
            c.execute(
                "INSERT INTO projects (customer_id, contact_name, contact_phone, contact_email, contact_address, name, room_type, created_at, updated_at, last_opened_at)
                 VALUES (NULL,?1,?2,?3,?4,?5,?6,?7,?7,?7)",
                params![who, ct.phone.trim(), ct.email.trim(), ct.address.trim(), name, room_type, t],
            )
            .map_err(es)?;
        }
        (None, None) => {
            return Err("Please choose a customer or enter the customer's details.".into())
        }
        (Some(_), Some(_)) => {
            return Err("Give either an existing customer or new details, not both.".into())
        }
    }
    get_project(c, c.last_insert_rowid())
}

pub fn open_project(c: &Connection, id: i64) -> Result<Project, String> {
    c.execute(
        "UPDATE projects SET last_opened_at=?1 WHERE id=?2",
        params![now(), id],
    )
    .map_err(es)?;
    get_project(c, id)
}

pub fn rename_project(c: &Connection, id: i64, name: &str) -> Result<Project, String> {
    let name = name.trim();
    if name.is_empty() {
        return Err("Please enter a project name.".into());
    }
    c.execute(
        "UPDATE projects SET name=?1, updated_at=?2 WHERE id=?3",
        params![name, now(), id],
    )
    .map_err(es)?;
    get_project(c, id)
}

/// Deletes one project. Its customer is never touched.
pub fn delete_project(c: &Connection, id: i64) -> Result<(), String> {
    let n = c
        .execute("DELETE FROM projects WHERE id=?1", params![id])
        .map_err(es)?;
    if n == 0 {
        return Err("That project could not be found.".into());
    }
    Ok(())
}

/// Links a project to `target`, or (None) turns it into a one-off job that keeps
/// a copy of its current customer's details.
pub fn reassign_project(
    c: &Connection,
    project_id: i64,
    target: Option<i64>,
) -> Result<Project, String> {
    let n = match target {
        Some(cid) => {
            get_customer(c, cid)?;
            c.execute(
                "UPDATE projects SET customer_id=?1, contact_name='', contact_phone='', contact_email='', contact_address='', contact_notes='', updated_at=?2 WHERE id=?3",
                params![cid, now(), project_id],
            )
            .map_err(es)?
        }
        None => c
            .execute(
                "UPDATE projects SET
                    contact_name = COALESCE((SELECT name FROM customers WHERE id = customer_id), contact_name),
                    contact_phone = COALESCE((SELECT phone FROM customers WHERE id = customer_id), contact_phone),
                    contact_email = COALESCE((SELECT email FROM customers WHERE id = customer_id), contact_email),
                    contact_address = COALESCE((SELECT address FROM customers WHERE id = customer_id), contact_address),
                    contact_notes = COALESCE((SELECT notes FROM customers WHERE id = customer_id), contact_notes),
                    customer_id = NULL, updated_at = ?1
                 WHERE id = ?2",
                params![now(), project_id],
            )
            .map_err(es)?,
    };
    if n == 0 {
        return Err("That project could not be found.".into());
    }
    get_project(c, project_id)
}

/// Turns every project of `customer_id` into a one-off job that keeps a copy of
/// the customer's details, so the customer can then be deleted. No project is deleted.
pub fn detach_customer_projects(c: &Connection, customer_id: i64) -> Result<usize, String> {
    get_customer(c, customer_id)?;
    c.execute(
        "UPDATE projects SET
            contact_name = (SELECT name FROM customers WHERE id = ?1),
            contact_phone = (SELECT phone FROM customers WHERE id = ?1),
            contact_email = (SELECT email FROM customers WHERE id = ?1),
            contact_address = (SELECT address FROM customers WHERE id = ?1),
            contact_notes = (SELECT notes FROM customers WHERE id = ?1),
            customer_id = NULL, updated_at = ?2
         WHERE customer_id = ?1",
        params![customer_id, now()],
    )
    .map_err(es)
}

/// Saves a one-off job's contact details as a customer and links the project to it.
pub fn save_project_as_customer(c: &Connection, project_id: i64) -> Result<Customer, String> {
    let tx = c.unchecked_transaction().map_err(es)?;
    let (name, phone, email, address, notes, cust): (String, String, String, String, String, Option<i64>) = tx
        .query_row(
            "SELECT contact_name, contact_phone, contact_email, contact_address, contact_notes, customer_id FROM projects WHERE id=?1",
            params![project_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)),
        )
        .map_err(|_| "That project could not be found.".to_string())?;
    if cust.is_some() {
        return Err("This project already belongs to a saved customer.".into());
    }
    let customer = save_customer(
        &tx,
        &CustomerInput {
            id: None,
            name,
            phone,
            email,
            address,
            notes,
        },
    )?;
    tx.execute(
        "UPDATE projects SET customer_id=?1, contact_name='', contact_phone='', contact_email='', contact_address='', contact_notes='', updated_at=?2 WHERE id=?3",
        params![customer.id, now(), project_id],
    )
    .map_err(es)?;
    tx.commit().map_err(es)?;
    get_customer(c, customer.id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mem() -> Connection {
        let mut c = Connection::open_in_memory().expect("open");
        init(&mut c).expect("init");
        c
    }

    fn cust(name: &str) -> CustomerInput {
        CustomerInput {
            id: None,
            name: name.into(),
            phone: String::new(),
            email: String::new(),
            address: String::new(),
            notes: String::new(),
        }
    }

    fn contact(name: &str) -> ContactInput {
        ContactInput {
            name: name.into(),
            phone: "0123".into(),
            email: String::new(),
            address: "1 High St".into(),
        }
    }

    fn temp_dir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("h3d-{tag}-{}-{}", std::process::id(), now()));
        std::fs::create_dir_all(&d).expect("dir");
        d
    }

    #[test]
    fn customer_round_trip_and_edit() {
        let c = mem();
        let a = save_customer(&c, &cust("  Mrs Patel ")).expect("save");
        assert_eq!(a.name, "Mrs Patel");
        let mut edit = cust("Mrs Patel-Jones");
        edit.id = Some(a.id);
        edit.phone = "07000 000000".into();
        let b = save_customer(&c, &edit).expect("edit");
        assert_eq!(b.id, a.id);
        assert_eq!(b.phone, "07000 000000");
        assert_eq!(list_customers(&c, "jones").expect("list").len(), 1);
        assert!(save_customer(&c, &cust("   ")).is_err());
    }

    #[test]
    fn projects_belong_to_customers_and_search_sorts() {
        let c = mem();
        let a = save_customer(&c, &cust("Alice")).expect("a");
        let b = save_customer(&c, &cust("Bob")).expect("b");
        let p1 = create_project(&c, Some(a.id), None, "Kitchen refit", "kitchen").expect("p1");
        create_project(&c, Some(b.id), None, "Bathroom", "bathroom").expect("p2");
        assert_eq!(p1.customer_name, "Alice");
        assert!(!p1.is_one_off);
        assert_eq!(list_projects(&c, "", "name").expect("l").len(), 2);
        assert_eq!(list_projects(&c, "alice", "recent").expect("l").len(), 1);
        assert_eq!(list_projects(&c, "bathroom", "recent").expect("l").len(), 1);
        assert!(create_project(&c, Some(a.id), None, "x", "garage").is_err());
        assert!(create_project(&c, Some(999), None, "x", "kitchen").is_err());
        assert!(create_project(&c, Some(a.id), None, " ", "kitchen").is_err());
        assert!(create_project(&c, None, None, "x", "kitchen").is_err());
        assert!(create_project(&c, Some(a.id), Some(&contact("Z")), "x", "kitchen").is_err());
    }

    #[test]
    fn one_off_project_does_not_create_a_customer() {
        let c = mem();
        let p = create_project(
            &c,
            None,
            Some(&contact("  Mr Walker ")),
            "Utility",
            "utility",
        )
        .expect("p");
        assert!(p.is_one_off);
        assert_eq!(p.customer_id, None);
        assert_eq!(p.customer_name, "Mr Walker");
        assert_eq!(p.customer_phone, "0123");
        assert_eq!(
            list_customers(&c, "").expect("l").len(),
            0,
            "no permanent customer"
        );
        // One-off customers are searchable and sortable like any other.
        assert_eq!(list_projects(&c, "walker", "customer").expect("l").len(), 1);
        assert!(create_project(&c, None, Some(&contact("  ")), "x", "other").is_err());
    }

    #[test]
    fn deleting_a_project_never_deletes_its_customer() {
        let c = mem();
        let a = save_customer(&c, &cust("Alice")).expect("a");
        let p = create_project(&c, Some(a.id), None, "Job", "other").expect("p");
        delete_project(&c, p.id).expect("delete");
        assert!(get_project(&c, p.id).is_err());
        assert_eq!(
            get_customer(&c, a.id)
                .expect("customer still here")
                .project_count,
            0
        );
        assert!(
            delete_project(&c, p.id).is_err(),
            "second delete reports not found"
        );
    }

    #[test]
    fn customer_with_projects_cannot_be_deleted_until_projects_are_handled() {
        let c = mem();
        let a = save_customer(&c, &cust("Alice")).expect("a");
        let b = save_customer(&c, &cust("Bob")).expect("b");
        let p1 = create_project(&c, Some(a.id), None, "One", "other").expect("p1");
        let p2 = create_project(&c, Some(a.id), None, "Two", "kitchen").expect("p2");
        let msg = delete_customer(&c, a.id).expect_err("blocked");
        assert!(msg.contains("2 projects"), "{msg}");
        assert_eq!(
            list_projects(&c, "", "name").expect("l").len(),
            2,
            "nothing deleted"
        );
        // Move one project to Bob; the other stays as a one-off job.
        reassign_project(&c, p1.id, Some(b.id)).expect("move");
        assert_eq!(get_project(&c, p1.id).expect("p1").customer_name, "Bob");
        assert_eq!(detach_customer_projects(&c, a.id).expect("detach"), 1);
        let kept = get_project(&c, p2.id).expect("p2");
        assert!(kept.is_one_off);
        assert_eq!(kept.customer_name, "Alice", "contact details kept");
        delete_customer(&c, a.id).expect("now deletable");
        assert_eq!(
            list_projects(&c, "", "name").expect("l").len(),
            2,
            "no project was lost"
        );
    }

    #[test]
    fn reassign_to_none_copies_customer_details() {
        let c = mem();
        let mut input = cust("Alice");
        input.phone = "999".into();
        let a = save_customer(&c, &input).expect("a");
        let p = create_project(&c, Some(a.id), None, "Job", "other").expect("p");
        let one_off = reassign_project(&c, p.id, None).expect("detach");
        assert!(one_off.is_one_off);
        assert_eq!(
            (
                one_off.customer_name.as_str(),
                one_off.customer_phone.as_str()
            ),
            ("Alice", "999")
        );
        assert_eq!(get_customer(&c, a.id).expect("c").project_count, 0);
    }

    #[test]
    fn one_off_can_be_saved_as_a_customer_later() {
        let c = mem();
        let p = create_project(&c, None, Some(&contact("Mr Walker")), "Job", "other").expect("p");
        let cu = save_project_as_customer(&c, p.id).expect("save");
        assert_eq!(cu.name, "Mr Walker");
        assert_eq!(cu.project_count, 1);
        let linked = get_project(&c, p.id).expect("p");
        assert_eq!(linked.customer_id, Some(cu.id));
        assert!(!linked.is_one_off);
        assert!(
            save_project_as_customer(&c, p.id).is_err(),
            "already linked"
        );
    }

    #[test]
    fn data_survives_reopen() {
        let dir = temp_dir("reopen");
        let path = dir.join("t.sqlite");
        {
            let c = open(&path).expect("open");
            let a = save_customer(&c, &cust("Persisted")).expect("a");
            create_project(&c, Some(a.id), None, "Saved job", "bedroom").expect("p");
            create_project(&c, None, Some(&contact("One Off")), "Quick job", "other").expect("p2");
        }
        let c = open(&path).expect("reopen");
        let ps = list_projects(&c, "", "name").expect("list");
        assert_eq!(ps.len(), 2);
        assert_eq!(ps[1].name, "Saved job");
        assert_eq!(ps[1].customer_name, "Persisted");
        assert!(ps[0].is_one_off);
        assert!(
            !backups_dir(&path).exists(),
            "a fresh database needs no backup"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    // ----- migration v1 -> v2 -------------------------------------------------

    /// Builds a database exactly as development build 1 left it.
    fn make_v1(path: &Path) {
        let mut c = Connection::open(path).expect("open");
        migrate(&mut c, &MIGRATIONS[..1]).expect("v1");
        assert_eq!(user_version(&c).expect("v"), 1);
        c.execute_batch(
            "INSERT INTO customers (id,name,phone,email,address,notes,created_at,updated_at) VALUES (1,'Mrs Patel','0770','p@x.uk','12 Elm Rd','n',100,100),(2,'John Carter','','','','',100,100);
             INSERT INTO projects (id,customer_id,name,room_type,created_at,updated_at,last_opened_at) VALUES (1,1,'Kitchen refit','kitchen',200,300,400),(2,2,'Bathroom','bathroom',210,210,NULL),(3,1,'Loft','bedroom',220,230,NULL);
             INSERT INTO products (retailer,category,name,code,width_mm,height_mm,depth_mm,price_pence,price_date,source,description,room_types) VALUES ('IKEA','Beds','Sample bed','SMP-1',1,1,1,100,'2026-12-09','sample','','bedroom'),('Howdens','Base units','Migration test product','TEST-1',600,720,560,12345,'2026-11-01','manual','kept','kitchen');",
        )
        .expect("data");
    }

    #[test]
    fn migrating_a_real_v1_database_keeps_everything_and_makes_a_backup() {
        let dir = temp_dir("mig");
        let path = dir.join("handyman3d.sqlite");
        make_v1(&path);
        let c = open(&path).expect("migrates");
        assert_eq!(user_version(&c).expect("v"), LATEST_SCHEMA);
        let (_, customers, projects) = stats(&c).expect("stats");
        assert_eq!((customers, projects), (2, 3));
        let ps = list_projects(&c, "", "name").expect("l");
        let k = ps
            .iter()
            .find(|p| p.name == "Kitchen refit")
            .expect("kitchen");
        assert_eq!(
            (k.customer_id, k.customer_name.as_str(), k.last_opened_at),
            (Some(1), "Mrs Patel", Some(400))
        );
        assert_eq!((k.created_at, k.updated_at), (200, 300));
        assert!(!k.is_one_off);
        // The invented sample product is dropped; a non-sample product is kept and upgraded.
        let kept: Vec<(String, i64, String, String)> = c
            .prepare("SELECT name, price_pence, last_verified, currency FROM products")
            .expect("prepare")
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
            .expect("query")
            .collect::<Result<_, _>>()
            .expect("rows");
        assert_eq!(kept, vec![("Migration test product".to_string(), 12345, "2026-11-01".to_string(), "GBP".to_string())]);
        let (verification, history): (String, i64) = c
            .query_row(
                "SELECT verification, (SELECT COUNT(*) FROM price_history) FROM products",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .expect("v4 columns");
        assert_eq!((verification.as_str(), history), ("verified", 1));
        let suppliers: i64 = c.query_row("SELECT COUNT(*) FROM retailers", [], |r| r.get(0)).expect("retailers");
        assert_eq!(suppliers, 4);
        // Foreign keys are enforced again afterwards.
        assert!(c.execute("INSERT INTO projects (customer_id,name,room_type,created_at,updated_at) VALUES (999,'x','other',1,1)", []).is_err());
        // The backup is the untouched old database.
        let files: Vec<_> = std::fs::read_dir(backups_dir(&path))
            .expect("dir")
            .collect();
        assert_eq!(files.len(), 1);
        let b = Connection::open(files[0].as_ref().expect("f").path()).expect("backup opens");
        assert_eq!(user_version(&b).expect("v"), 1);
        assert_eq!(stats(&b).expect("s").2, 3);
        drop(c);
        // Opening again does not migrate or back up again.
        open(&path).expect("reopen");
        assert_eq!(
            std::fs::read_dir(backups_dir(&path)).expect("dir").count(),
            1
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_failed_migration_changes_nothing() {
        let dir = temp_dir("fail");
        let path = dir.join("t.sqlite");
        make_v1(&path);
        let mut c = Connection::open(&path).expect("open");
        let broken: Vec<(i32, &str)> = vec![
            MIGRATIONS[0],
            MIGRATIONS[1],
            MIGRATIONS[2],
            MIGRATIONS[3],
            MIGRATIONS[4],
            MIGRATIONS[5],
            MIGRATIONS[6],
            (8, "DELETE FROM projects; THIS IS NOT VALID SQL;"),
        ];
        let err = migrate(&mut c, &broken).expect_err("must fail");
        assert!(err.contains("version 8"), "{err}");
        assert_eq!(user_version(&c).expect("v"), 1, "still version 1");
        assert_eq!(stats(&c).expect("s").2, 3, "all projects still there");
        assert!(
            c.prepare("SELECT contact_name FROM projects").is_err(),
            "old table shape intact"
        );
        // Foreign keys are back on even after the failure.
        let fk: i64 = c
            .query_row("PRAGMA foreign_keys", [], |r| r.get(0))
            .expect("fk");
        assert_eq!(fk, 1);
        // And a correct migration still works afterwards.
        migrate(&mut c, MIGRATIONS).expect("recovers");
        assert_eq!(user_version(&c).expect("v"), LATEST_SCHEMA);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_database_from_a_newer_app_is_refused_untouched() {
        let dir = temp_dir("newer");
        let path = dir.join("t.sqlite");
        {
            let c = Connection::open(&path).expect("open");
            c.execute_batch("CREATE TABLE keep_me (x); PRAGMA user_version = 99;")
                .expect("setup");
        }
        let before = std::fs::read(&path).expect("read");
        let err = open(&path).expect_err("refused");
        assert!(err.contains("newer version"), "{err}");
        assert_eq!(
            std::fs::read(&path).expect("read"),
            before,
            "file unchanged"
        );
        assert!(!backups_dir(&path).exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn only_the_newest_backups_are_kept() {
        let dir = temp_dir("prune");
        let path = dir.join("t.sqlite");
        make_v1(&path);
        let bdir = backups_dir(&path);
        std::fs::create_dir_all(&bdir).expect("dir");
        for i in 0..7 {
            std::fs::write(
                bdir.join(format!("handyman3d-schema1-before-update-{i}.sqlite")),
                b"x",
            )
            .expect("w");
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
        backup_before_migration(&path, 1).expect("backup");
        assert_eq!(std::fs::read_dir(&bdir).expect("d").count(), KEEP_BACKUPS);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
