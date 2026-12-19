//! Handyman 3D Designer desktop host (Tauri 2).

mod accessories;
mod appliances;
mod basket;
mod materials;
mod candidates;
mod capture;
mod catalogue;
mod db;
mod design;
mod engine;
mod extract;
mod features;
mod finishing;
mod glass;
mod bathroom;
mod furniture;
mod fittings;
mod kitchen;
mod worktop;
mod sink;
mod fronts;
mod options;
mod panels;
mod smartfit;
mod smartpaint;
mod ceilinglight;
mod smartcheck;
mod smartrun;
mod taps;
mod textures;
mod tradeprices;
mod openings_style;
mod shower;
mod images;
mod products;
mod import;
mod retailers;
mod shop;
mod taxonomy;
mod util;

use rusqlite::Connection;
use serde::Serialize;
use std::sync::Mutex;
use tauri::{Manager, State};

/// Label shown in the app and used for release naming.
const BUILD_LABEL: &str = "Version 0.3.3 (development)";

/// Database file name inside the data folder.
const DB_FILE: &str = "handyman3d.sqlite";

/// The database, or the reason it could not be opened (shown on the loading screen).
struct Db(Mutex<Result<Connection, String>>);

fn with_db<T>(
    db: &State<'_, Db>,
    f: impl FnOnce(&Connection) -> Result<T, String>,
) -> Result<T, String> {
    let guard =
        db.0.lock()
            .map_err(|_| "The database is busy, please try again.".to_string())?;
    match &*guard {
        Ok(c) => f(c),
        Err(e) => Err(e.clone()),
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AppInfo {
    name: &'static str,
    version: &'static str,
    build_label: &'static str,
    data_path: String,
    engine: Result<engine::EngineCheck, String>,
}

#[tauri::command]
fn app_info(app: tauri::AppHandle) -> AppInfo {
    AppInfo {
        name: "Handyman 3D Designer",
        version: env!("CARGO_PKG_VERSION"),
        build_label: BUILD_LABEL,
        data_path: data_dir(&app).display().to_string(),
        engine: engine::self_check(),
    }
}

#[tauri::command]
fn list_customers(db: State<'_, Db>, query: String) -> Result<Vec<db::Customer>, String> {
    with_db(&db, |c| db::list_customers(c, &query))
}

#[tauri::command]
fn save_customer(db: State<'_, Db>, customer: db::CustomerInput) -> Result<db::Customer, String> {
    with_db(&db, |c| db::save_customer(c, &customer))
}

#[tauri::command]
fn delete_customer(db: State<'_, Db>, id: i64) -> Result<(), String> {
    with_db(&db, |c| db::delete_customer(c, id))
}

#[tauri::command]
fn detach_customer_projects(db: State<'_, Db>, customer_id: i64) -> Result<usize, String> {
    with_db(&db, |c| db::detach_customer_projects(c, customer_id))
}

#[tauri::command]
fn list_projects(
    db: State<'_, Db>,
    query: String,
    sort: String,
) -> Result<Vec<db::Project>, String> {
    with_db(&db, |c| db::list_projects(c, &query, &sort))
}

#[tauri::command]
fn create_project(
    db: State<'_, Db>,
    customer_id: Option<i64>,
    contact: Option<db::ContactInput>,
    name: String,
    room_type: String,
) -> Result<db::Project, String> {
    with_db(&db, |c| {
        db::create_project(c, customer_id, contact.as_ref(), &name, &room_type)
    })
}

#[tauri::command]
fn open_project(db: State<'_, Db>, id: i64) -> Result<db::Project, String> {
    with_db(&db, |c| db::open_project(c, id))
}

#[tauri::command]
fn rename_project(db: State<'_, Db>, id: i64, name: String) -> Result<db::Project, String> {
    with_db(&db, |c| db::rename_project(c, id, &name))
}

#[tauri::command]
fn delete_project(db: State<'_, Db>, id: i64) -> Result<(), String> {
    with_db(&db, |c| db::delete_project(c, id))
}

#[tauri::command]
fn reassign_project(
    db: State<'_, Db>,
    project_id: i64,
    customer_id: Option<i64>,
) -> Result<db::Project, String> {
    with_db(&db, |c| db::reassign_project(c, project_id, customer_id))
}

#[tauri::command]
fn save_project_as_customer(db: State<'_, Db>, project_id: i64) -> Result<db::Customer, String> {
    with_db(&db, |c| db::save_project_as_customer(c, project_id))
}

#[tauri::command]
fn catalogue_facets(db: State<'_, Db>) -> Result<Vec<catalogue::Facet>, String> {
    with_db(&db, catalogue::facets)
}

#[tauri::command]
fn list_products(
    db: State<'_, Db>,
    query: catalogue::ProductQuery,
) -> Result<Vec<catalogue::Product>, String> {
    with_db(&db, |c| catalogue::list_products(c, &query))
}

#[tauri::command]
fn save_product(
    db: State<'_, Db>,
    product: catalogue::ProductInput,
) -> Result<catalogue::Product, String> {
    with_db(&db, |c| catalogue::save_product(c, &product, "manual"))
}

#[tauri::command]
fn delete_product(app: tauri::AppHandle, db: State<'_, Db>, id: i64) -> Result<(), String> {
    with_db(&db, |c| {
        catalogue::delete_product(c, id)?;
        let keep = catalogue::referenced_images(c)?;
        images::remove_unused(&images::images_dir(&data_dir(&app)), &keep);
        Ok(())
    })
}

/// Lets the owner choose a photo file on this computer and stores a shrunk copy.
/// Returns the stored photo name, or nothing if the dialog was cancelled.
#[tauri::command]
async fn pick_photo(app: tauri::AppHandle) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    let picked = app
        .dialog()
        .file()
        .set_title("Choose a product photo")
        .add_filter("Pictures", &["jpg", "jpeg", "png", "webp"])
        .blocking_pick_file();
    let Some(file) = picked else { return Ok(None) };
    let path = file.into_path().map_err(|e| e.to_string())?;
    images::import_image(&path, &images::images_dir(&data_dir(&app))).map(Some)
}

/// A stored photo as a `data:` URL (empty when the file is missing).
#[tauri::command]
fn product_image(app: tauri::AppHandle, name: String) -> Result<String, String> {
    images::read_data_url(&images::images_dir(&data_dir(&app)), &name)
}

/// Opens a product page in the normal web browser. Only https addresses are allowed.
#[tauri::command]
fn open_url(app: tauri::AppHandle, url: String) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    let url = util::check_https_url(&url)?;
    if url.is_empty() {
        return Err("This product has no web link.".into());
    }
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| format!("The web page could not be opened: {e}"))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PickedFile {
    path: String,
    name: String,
}

#[tauri::command]
async fn pick_import_file(app: tauri::AppHandle) -> Result<Option<PickedFile>, String> {
    use tauri_plugin_dialog::DialogExt;
    let picked = app
        .dialog()
        .file()
        .set_title("Choose a product spreadsheet")
        .add_filter("Spreadsheets", &["csv", "xlsx"])
        .blocking_pick_file();
    let Some(file) = picked else { return Ok(None) };
    let path = file.into_path().map_err(|e| e.to_string())?;
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    Ok(Some(PickedFile {
        path: path.display().to_string(),
        name,
    }))
}

#[tauri::command]
fn import_preview(path: String) -> Result<import::Preview, String> {
    import::preview(std::path::Path::new(&path))
}

/// Reads a spreadsheet into review rows. Nothing is saved.
#[tauri::command]
fn import_candidates(
    app: tauri::AppHandle,
    db: State<'_, Db>,
    path: String,
    options: import::ImportOptions,
) -> Result<extract::Extracted, String> {
    with_db(&db, |c| {
        let list = retailers::list(c)?;
        import::file_candidates(
            &list,
            std::path::Path::new(&path),
            &options,
            &images::images_dir(&data_dir(&app)),
        )
    })
}

/// Rows from pasted web addresses (one per line).
#[tauri::command]
fn extract_urls(db: State<'_, Db>, text: String, hint: String) -> Result<extract::Extracted, String> {
    with_db(&db, |c| Ok(extract::from_urls(&retailers::list(c)?, &text, &hint)))
}

/// Rows from pasted page text (pages separated by a line of dashes).
#[tauri::command]
fn extract_pages(db: State<'_, Db>, text: String, hint: String) -> Result<extract::Extracted, String> {
    with_db(&db, |c| Ok(extract::from_pages(&retailers::list(c)?, &text, &hint)))
}

/// Re-checks every review row (problems, duplicates, variants) after edits.
#[tauri::command]
fn check_candidates(
    db: State<'_, Db>,
    candidates: Vec<candidates::Candidate>,
) -> Result<Vec<candidates::Candidate>, String> {
    with_db(&db, |c| candidates::check(c, candidates))
}

/// Saves the chosen review rows together.
#[tauri::command]
fn commit_candidates(
    db: State<'_, Db>,
    candidates: Vec<candidates::Candidate>,
    mode: candidates::DupMode,
) -> Result<candidates::CommitReport, String> {
    with_db(&db, |c| candidates::commit(c, candidates, mode))
}

/// Saves the master spreadsheet template (`csv` or `xlsx`) where the owner chooses.
#[tauri::command]
async fn save_master_template(app: tauri::AppHandle, format: String) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    let xlsx = format == "xlsx";
    let picked = app
        .dialog()
        .file()
        .set_title("Save the master product spreadsheet")
        .set_file_name(if xlsx { "Handyman3D master product spreadsheet.xlsx" } else { "Handyman3D master product spreadsheet.csv" })
        .add_filter(if xlsx { "Excel workbook" } else { "CSV spreadsheet" }, if xlsx { &["xlsx"] } else { &["csv"] })
        .blocking_save_file();
    let Some(file) = picked else { return Ok(None) };
    let path = file.into_path().map_err(|e| e.to_string())?;
    if xlsx {
        import::write_template_xlsx(&path)?;
    } else {
        import::write_template_csv(&path)?;
    }
    Ok(Some(path.display().to_string()))
}

/// Saves a final render (a PNG data URL from the 3D view) where the owner chooses.
#[tauri::command]
async fn save_render(app: tauri::AppHandle, data_url: String, name: String) -> Result<Option<String>, String> {
    use base64::Engine;
    use tauri_plugin_dialog::DialogExt;
    let b64 = data_url.strip_prefix("data:image/png;base64,").ok_or("The picture wasn't made, so there's nothing to save.")?;
    let bytes = base64::engine::general_purpose::STANDARD.decode(b64).map_err(|_| "The picture couldn't be read.".to_string())?;
    let clean: String = name.chars().filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.')).collect();
    let picked = app
        .dialog()
        .file()
        .set_title("Save the picture")
        .set_file_name(format!("{}.png", if clean.trim().is_empty() { "Room design" } else { clean.trim() }))
        .add_filter("PNG picture", &["png"])
        .blocking_save_file();
    let Some(file) = picked else { return Ok(None) };
    let path = file.into_path().map_err(|e| e.to_string())?;
    std::fs::write(&path, bytes).map_err(|e| format!("The picture couldn't be saved there: {e}"))?;
    Ok(Some(path.display().to_string()))
}

#[tauri::command]
async fn save_import_report(
    app: tauri::AppHandle,
    issues: Vec<candidates::RowIssue>,
) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    let picked = app
        .dialog()
        .file()
        .set_title("Save the import problems list")
        .set_file_name("Import problems.csv")
        .add_filter("CSV spreadsheet", &["csv"])
        .blocking_save_file();
    let Some(file) = picked else { return Ok(None) };
    let path = file.into_path().map_err(|e| e.to_string())?;
    import::write_error_report(&path, &issues)?;
    Ok(Some(path.display().to_string()))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RoomInfo {
    id: &'static str,
    label: &'static str,
    categories: Vec<&'static str>,
}

/// The rooms and the categories suggested under each.
#[tauri::command]
fn taxonomy() -> Vec<RoomInfo> {
    taxonomy::ROOMS
        .iter()
        .map(|(id, label)| RoomInfo {
            id,
            label,
            categories: taxonomy::CATEGORIES
                .iter()
                .find(|(r, _)| r == id)
                .map(|(_, c)| c.to_vec())
                .unwrap_or_default(),
        })
        .collect()
}

#[tauri::command]
fn list_retailers(db: State<'_, Db>) -> Result<Vec<retailers::Retailer>, String> {
    with_db(&db, retailers::list)
}

#[tauri::command]
fn save_retailer(
    db: State<'_, Db>,
    name: String,
    hosts: String,
    aliases: String,
    kind: String,
) -> Result<retailers::Retailer, String> {
    with_db(&db, |c| retailers::save(c, &name, &hosts, &aliases, &kind))
}

#[tauri::command]
fn delete_retailer(db: State<'_, Db>, name: String) -> Result<(), String> {
    with_db(&db, |c| retailers::delete(c, &name))
}

/// Marks products as checked today, optionally with a corrected price (one product only).
#[tauri::command]
fn confirm_products(
    db: State<'_, Db>,
    ids: Vec<i64>,
    new_price: Option<String>,
) -> Result<Vec<catalogue::Product>, String> {
    with_db(&db, |c| catalogue::confirm_products(c, &ids, new_price.as_deref()))
}

#[tauri::command]
fn price_history(db: State<'_, Db>, product_id: i64) -> Result<Vec<catalogue::PricePoint>, String> {
    with_db(&db, |c| catalogue::price_history(c, product_id))
}

#[tauri::command]
fn recheck_list(db: State<'_, Db>) -> Result<Vec<catalogue::Product>, String> {
    with_db(&db, |c| catalogue::recheck_list(c, catalogue::RECHECK_DAYS))
}

#[tauri::command]
fn catalogue_duplicates(db: State<'_, Db>) -> Result<Vec<catalogue::DupGroup>, String> {
    with_db(&db, catalogue::catalogue_duplicates)
}

#[tauri::command]
fn get_basket(db: State<'_, Db>, project_id: i64) -> Result<basket::Basket, String> {
    with_db(&db, |c| basket::get_basket(c, project_id))
}

#[tauri::command]
fn add_to_basket(
    db: State<'_, Db>,
    project_id: i64,
    product_id: i64,
    quantity: i64,
) -> Result<basket::Basket, String> {
    with_db(&db, |c| basket::add_item(c, project_id, product_id, quantity))
}

#[tauri::command]
fn set_basket_quantity(
    db: State<'_, Db>,
    item_id: i64,
    quantity: i64,
) -> Result<basket::Basket, String> {
    with_db(&db, |c| basket::set_quantity(c, item_id, quantity))
}

#[tauri::command]
fn remove_basket_item(db: State<'_, Db>, item_id: i64) -> Result<basket::Basket, String> {
    with_db(&db, |c| basket::remove_item(c, item_id))
}

#[tauri::command]
fn refresh_basket_price(db: State<'_, Db>, item_id: i64) -> Result<basket::Basket, String> {
    with_db(&db, |c| basket::refresh_price(c, item_id))
}

#[tauri::command]
fn clear_basket(db: State<'_, Db>, project_id: i64) -> Result<basket::Basket, String> {
    with_db(&db, |c| basket::clear(c, project_id))
}

#[tauri::command]
fn basket_ensure_quantity(db: State<'_, Db>, project_id: i64, product_id: i64, quantity: i64) -> Result<basket::Basket, String> {
    with_db(&db, |c| basket::ensure_quantity(c, project_id, product_id, quantity))
}

#[tauri::command]
fn basket_add_material(db: State<'_, Db>, project_id: i64, product_id: i64, quantity: i64) -> Result<basket::Basket, String> {
    with_db(&db, |c| basket::add_material(c, project_id, product_id, quantity))
}

#[tauri::command]
fn basket_add_manual(db: State<'_, Db>, project_id: i64, kind: String, name: String, category: String, unit_pence: i64, quantity: i64) -> Result<basket::Basket, String> {
    with_db(&db, |c| basket::add_manual(c, project_id, &kind, &name, &category, unit_pence, quantity))
}

#[tauri::command]
fn set_basket_supplied(db: State<'_, Db>, item_id: i64, supplied: bool) -> Result<basket::Basket, String> {
    with_db(&db, |c| basket::set_supplied(c, item_id, supplied))
}

#[tauri::command]
fn set_basket_price(db: State<'_, Db>, item_id: i64, pence: i64) -> Result<basket::Basket, String> {
    with_db(&db, |c| basket::set_price(c, item_id, pence))
}

#[tauri::command]
fn basket_count(db: State<'_, Db>, project_id: i64) -> Result<i64, String> {
    with_db(&db, |c| basket::basket_count(c, project_id))
}

fn data_dir(app: &tauri::AppHandle) -> std::path::PathBuf {
    if let Ok(p) = std::env::var("H3D_DATA_DIR") {
        return p.into();
    }
    app.path()
        .app_data_dir()
        .unwrap_or_else(|_| std::env::temp_dir().join("Handyman3DDesigner"))
}

/// Called by the interface once it has loaded its first data. Normal runs ignore it.
/// With `H3D_SMOKE_OUT` set (used by the installer test in CI) it writes a result
/// file and exits, proving the window, interface, IPC, database and engine all work.
#[tauri::command]
fn app_ready(app: tauri::AppHandle, db: State<'_, Db>) -> Result<(), String> {
    let Ok(out) = std::env::var("H3D_SMOKE_OUT") else {
        background_price_checks(app.clone());
        return Ok(());
    };
    let (products, schema, customers, projects) = with_db(&db, |c| {
        let p = catalogue::count_products(c)?;
        let (v, cu, pr) = db::stats(c)?;
        Ok((p, v, cu, pr))
    })?;
    let engine = engine::self_check();
    let backups = std::fs::read_dir(db::backups_dir(&data_dir(&app).join(DB_FILE)))
        .map(|d| d.count())
        .unwrap_or(0);
    let report = serde_json::json!({
        "frontendLoaded": true,
        "version": env!("CARGO_PKG_VERSION"),
        "buildLabel": BUILD_LABEL,
        "productCount": products,
        "schemaVersion": schema,
        "customerCount": customers,
        "projectCount": projects,
        "backupFiles": backups,
        "engineOk": engine.is_ok(),
        "engineFloorAreaM2": engine.as_ref().map(|e| e.floor_area_m2).unwrap_or(0.0),
        "dataDir": data_dir(&app).display().to_string(),
        // Settings kept outside the database must survive an update too.
        "businessName": std::fs::read_to_string(business_file(&app)).ok()
            .and_then(|t| serde_json::from_str::<BusinessProfile>(&t).ok()).map(|b| b.trading_name).unwrap_or_default(),
    });
    std::fs::write(&out, report.to_string()).map_err(|e| e.to_string())?;
    app.exit(0);
    Ok(())
}

/// Smart Check in the background: after start-up (never holding it up) it checks the products of
/// retailers whose pages a program may read (IKEA), overdue ones first, one page every few
/// seconds, at most 40 a session. It stops at the first refusal and never works round one; a
/// failed check is recorded and leaves the price alone. B&Q and Wickes refuse programs (checked
/// from the Shop window) and Howdens' pages are never read (trade prices are imported).
fn background_price_checks(app: tauri::AppHandle) {
    start_price_checks(app, 8);
}

/// Starts Smart Check's automatic run on its own thread, `delay` seconds from now, unless one is
/// already running. Start-up never waits for it.
fn start_price_checks(app: tauri::AppHandle, delay: u64) {
    use tauri::{Emitter, Manager};
    if smartrun::status(None).state == "checking" {
        return;
    }
    smartrun::begin();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(delay));
        let due: Vec<String> = {
            let state = app.state::<Db>();
            let Ok(guard) = state.0.lock() else { return };
            let Ok(c) = guard.as_ref() else { return };
            smartcheck::set_state(c, "lastRunStarted", &smartcheck::now_iso());
            smartcheck::due_automatic(c, smartcheck::today(), 500)
        };
        let state = app.state::<Db>();
        let notify = |s: &smartrun::RunStatus| {
            let _ = app.emit("smartcheck", s);
        };
        // One page every few seconds; while the connection is down, try again every minute for
        // up to 15 minutes, then stop (the next start-up carries on).
        let pause = |offline: bool| {
            std::thread::sleep(std::time::Duration::from_secs(if offline { 60 } else { 4 }));
            true
        };
        smartrun::run(&state.0, due, &|k| shop::read_item(k).unwrap_or_default(), &pause, 15, &notify);
    });
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BackupInfo {
    name: String,
    bytes: u64,
    /// Seconds since 1970.
    modified: u64,
}

/// The database backups kept in the data folder (made before every update and migration).
#[tauri::command]
fn backups_list(app: tauri::AppHandle) -> Vec<BackupInfo> {
    let dir = db::backups_dir(&data_dir(&app).join(DB_FILE));
    let mut v: Vec<BackupInfo> = std::fs::read_dir(dir)
        .map(|d| {
            d.filter_map(Result::ok)
                .filter(|e| e.file_name().to_string_lossy().ends_with(".sqlite"))
                .filter_map(|e| {
                    let m = e.metadata().ok()?;
                    let modified = m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
                    Some(BackupInfo { name: e.file_name().to_string_lossy().to_string(), bytes: m.len(), modified })
                })
                .collect()
        })
        .unwrap_or_default();
    v.sort_by(|a, b| b.modified.cmp(&a.modified));
    v
}

/// Puts a backup back in place of the current database. The current database is kept as a
/// backup first ("before-restore-…"), so a restore can itself be undone. An older backup is
/// brought up to date by the usual migration (with its own backup) as it is opened.
#[tauri::command]
fn backup_restore(app: tauri::AppHandle, db: State<'_, Db>, name: String) -> Result<(), String> {
    if name.contains(['/', '\\']) || name.contains("..") || !name.ends_with(".sqlite") {
        return Err("That isn't one of the app's backups.".into());
    }
    let path = data_dir(&app).join(DB_FILE);
    let dir = db::backups_dir(&path);
    let from = dir.join(&name);
    if !from.is_file() {
        return Err("That backup is no longer there.".into());
    }
    let mut g = db.0.lock().map_err(|_| "The database is busy, please try again.".to_string())?;
    // Close the current database before its file is replaced.
    *g = Err("The database is being restored.".into());
    let stamp = smartcheck::now_iso().replace([':', '-'], "");
    let keep = dir.join(format!("before-restore-{stamp}.sqlite"));
    let copied = std::fs::copy(&path, &keep).map_err(|e| format!("The current data couldn't be kept as a backup, so nothing was changed ({e})."));
    let result = copied.and_then(|_| std::fs::copy(&from, &path).map_err(|e| format!("The backup couldn't be put back ({e}); your data is unchanged.")));
    if let Err(e) = result {
        *g = db::open(&path);
        return Err(e);
    }
    match db::open(&path) {
        Ok(c) => {
            *g = Ok(c);
            Ok(())
        }
        Err(e) => {
            // Put the data back as it was.
            let _ = std::fs::copy(&keep, &path);
            *g = db::open(&path);
            Err(format!("That backup couldn't be opened ({e}); your data is as it was."))
        }
    }
}

#[tauri::command]
fn smartcheck_run_status(db: State<'_, Db>) -> Result<smartrun::RunStatus, String> {
    with_db(&db, |c| Ok(smartrun::status(Some(c))))
}

#[tauri::command]
fn smartcheck_changes(db: State<'_, Db>) -> Result<Vec<smartrun::Change>, String> {
    with_db(&db, smartrun::changes)
}

#[tauri::command]
fn smartcheck_mark_reviewed(db: State<'_, Db>, key: String) -> Result<smartrun::RunStatus, String> {
    with_db(&db, |c| {
        smartrun::mark_reviewed(c, &key)?;
        Ok(smartrun::status(Some(c)))
    })
}

#[tauri::command]
fn smartcheck_support() -> Vec<smartrun::Support> {
    smartrun::support()
}

/// Runs the automatic checks again now (if they aren't already running).
#[tauri::command]
fn smartcheck_check_now(app: tauri::AppHandle) {
    start_price_checks(app, 0);
}

// ---- Business profile (shown on customer proposals)

/// The handyman business's own details for customer proposals and quotes: trading name, logo
/// (a picture as a data URL), contact details and footer note. Kept in the app's data folder.
#[derive(serde::Serialize, serde::Deserialize, Default, Clone, Debug)]
#[serde(rename_all = "camelCase", default)]
struct BusinessProfile {
    trading_name: String,
    logo: String,
    contact_name: String,
    address: String,
    phone: String,
    email: String,
    website: String,
    /// Shown at the end of proposals (e.g. terms, how long the quote is valid).
    notes: String,
}

fn business_file(app: &tauri::AppHandle) -> std::path::PathBuf {
    data_dir(app).join("business.json")
}

/// Smart Fit: how the placed wall panels meet and which profiles go there, with the finishes the
/// trims of a panel's system come in.
#[tauri::command]
fn smartfit_joins(db: State<'_, Db>, project_id: i64) -> Result<Vec<smartfit::Join>, String> {
    with_db(&db, |c| Ok(design::get(c, project_id)?.room.map(|r| smartfit::joins(&r)).unwrap_or_default()))
}

#[tauri::command]
fn smartfit_finishes(panel_key: String) -> Vec<String> {
    smartfit::finishes_for(&panel_key)
}

fn smartcheck_from_page(c: &rusqlite::Connection, input: &catalogue::ProductInput) {
    let code = input.code.trim();
    if code.is_empty() {
        return;
    }
    let Some(item) = shop::items().iter().find(|i| i.retailer == input.retailer && i.code == code) else { return };
    let price: f64 = input.price.trim().trim_start_matches('£').replace(',', "").parse().unwrap_or(0.0);
    let read = shop::PageRead { price_pence: (price * 100.0).round() as i64, ..Default::default() };
    // Same sanity check as a page read: a price far from the known one is probably a misread.
    let p = read.price_pence;
    if p <= 0 || (item.price_pence > 0 && (p * 2 < item.price_pence || p > item.price_pence * 3)) {
        return;
    }
    let before = smartcheck::current_price(c, &item.key);
    let row = smartcheck::outcome(&item.key, &item.retailer, &read, before, "shop window", &format!("{}'s product page, opened in the Shop window", item.retailer));
    let _ = smartcheck::record(c, &row);
    let _ = shop::record(c, &item.key, &read);
}

/// Howdens trade prices from the user's own quote or price list (pasted text).
#[tauri::command]
fn trade_import_text(db: State<'_, Db>, text: String, account: String, includes_vat: bool, vat_percent: f64) -> Result<tradeprices::ImportReport, String> {
    let prices = tradeprices::read_text(&text);
    if prices.is_empty() {
        return Err("No Howdens product codes (like RKC8272 or LAM3412) were found in that text.".into());
    }
    with_db(&db, |c| tradeprices::import(c, &prices, account.trim(), includes_vat, vat_percent, "Copied from your Howdens account or quote"))
}

/// The catalogue appliances for a housing's space ("main" or "second"): those that fit first.
#[tauri::command]
fn appliance_choices(config: products::ProductConfig, slot: String) -> Vec<appliances::ApplianceChoice> {
    appliances::choices(&config, &slot)
}

/// A texture for a product from an image the user is allowed to use (stored photo name from
/// `pick_photo`), covering `width_mm` × `height_mm` of the real surface.
#[tauri::command]
fn texture_set(db: State<'_, Db>, key: String, file: String, width_mm: f64, height_mm: f64, note: String) -> Result<(), String> {
    with_db(&db, |c| textures::set(c, &key, &file, width_mm, height_mm, note.trim()))
}

#[tauri::command]
fn texture_remove(db: State<'_, Db>, key: String) -> Result<(), String> {
    with_db(&db, |c| textures::remove(c, &key))
}

#[tauri::command]
fn texture_list(db: State<'_, Db>) -> Result<Vec<textures::UserTexture>, String> {
    with_db(&db, textures::list)
}

/// The plinth, cornice, pelmet, end panels and fillers the project's kitchen units need, with
/// matching products.
#[tauri::command]
fn kitchen_finishing(db: State<'_, Db>, project_id: i64) -> Result<Vec<finishing::Need>, String> {
    with_db(&db, |c| {
        let items = design::placed_items(c, project_id)?;
        let walls = design::get(c, project_id)?.room.map(|r| r.walls).unwrap_or_default();
        Ok(finishing::needs(&items, &walls))
    })
}

/// Puts a matched finishing product in the basket (at least this many).
#[tauri::command]
fn kitchen_finishing_add(db: State<'_, Db>, project_id: i64, key: String, quantity: i64) -> Result<basket::Basket, String> {
    with_db(&db, |c| {
        let p = shop::add_to_catalogue(c, &key)?;
        basket::ensure_quantity(c, project_id, p.id, quantity.max(1))
    })
}

/// The catalogue shower glass for a tray, or bath screens for a bath.
#[tauri::command]
fn glass_choices(config: products::ProductConfig) -> Vec<taps::TapChoice> {
    glass::choices(&config)
}

/// The catalogue shower kits for a shower tray or bath.
#[tauri::command]
fn shower_choices(config: products::ProductConfig) -> Vec<taps::TapChoice> {
    taps::shower_choices(&config)
}

/// The catalogue taps for a sink, basin or bath: those that fit first, the rest with the reason.
#[tauri::command]
fn tap_choices(config: products::ProductConfig) -> Vec<taps::TapChoice> {
    taps::choices(&config)
}

/// What pasted text would bring in, shown before anything is saved.
#[tauri::command]
fn trade_preview_text(db: State<'_, Db>, text: String, account: String) -> Result<tradeprices::Preview, String> {
    let prices = tradeprices::read_text(&text);
    with_db(&db, |c| Ok(tradeprices::preview(c, &prices, account.trim(), &text)))
}

#[tauri::command]
fn trade_prices_list(db: State<'_, Db>) -> Result<Vec<tradeprices::TradeRow>, String> {
    with_db(&db, |c| tradeprices::list(c, smartcheck::today()))
}

#[tauri::command]
fn trade_price_remove(db: State<'_, Db>, key: String, account: String) -> Result<(), String> {
    with_db(&db, |c| tradeprices::remove(c, &key, &account))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TradeAccounts {
    accounts: Vec<String>,
    chosen: String,
}

#[tauri::command]
fn trade_accounts(db: State<'_, Db>) -> Result<TradeAccounts, String> {
    with_db(&db, |c| Ok(TradeAccounts { accounts: tradeprices::accounts(c)?, chosen: tradeprices::chosen_account(c) }))
}

#[tauri::command]
fn trade_use_account(db: State<'_, Db>, account: String, vat_percent: f64) -> Result<usize, String> {
    with_db(&db, |c| tradeprices::use_account(c, &account, vat_percent))
}

/// Opens Howdens' own website in a separate window, so the user can sign in to their trade account
/// and see their prices without leaving the app. The window is a plain browser: the app adds no
/// script to it, has no access to what it shows or what is typed into it (it has none of the main
/// window's permissions), and it is private (incognito), so nothing (sign-in, cookies) is kept
/// once it is closed and nothing is shared with the user's normal browser. Only https pages open.
#[tauri::command]
fn howdens_open_window(app: tauri::AppHandle) -> Result<(), String> {
    use tauri::Manager;
    if let Some(w) = app.get_webview_window("howdens") {
        let _ = w.unminimize();
        return w.set_focus().map_err(|e| e.to_string());
    }
    let url = "https://www.howdens.com/".parse::<tauri::Url>().map_err(|e| e.to_string())?;
    tauri::WebviewWindowBuilder::new(&app, "howdens", tauri::WebviewUrl::External(url))
        .title("Howdens (official website) — sign in here; Handyman 3D Designer can't see this window")
        .inner_size(1280.0, 860.0)
        .incognito(true)
        .on_navigation(|u| u.scheme() == "https")
        .build()
        .map(|_| ())
        .map_err(|e| format!("The Howdens window couldn't be opened: {e}"))
}

/// Howdens trade prices from a CSV or XLSX file the user chose (a quote, project list or price list).
#[tauri::command]
fn trade_import_file(db: State<'_, Db>, path: String, account: String, includes_vat: bool, vat_percent: f64) -> Result<tradeprices::ImportReport, String> {
    let t = import::read_table(std::path::Path::new(&path))?;
    let prices = tradeprices::rows_to_prices(&t.headers, &t.rows);
    if prices.is_empty() {
        return Err("No Howdens product codes (like RKC8272 or LAM3412) were found in that file.".into());
    }
    let name = std::path::Path::new(&path).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    with_db(&db, |c| tradeprices::import(c, &prices, account.trim(), includes_vat, vat_percent, &format!("Your Howdens price file ({name})")))
}

/// One trade price typed in by the user for a product.
#[tauri::command]
fn trade_price_set(db: State<'_, Db>, code: String, price: String, account: String, includes_vat: bool, vat_percent: f64) -> Result<tradeprices::ImportReport, String> {
    let p = tradeprices::money(&price).ok_or("Please type a price, like 98.50.")?;
    with_db(&db, |c| tradeprices::import(c, &[(code, Some(p))], account.trim(), includes_vat, vat_percent, "Typed in from your Howdens account"))
}

/// A price the user checked on the retailer's website themselves.
#[tauri::command]
fn smartcheck_manual(db: State<'_, Db>, key: String, price: String) -> Result<shop::ShopEntry, String> {
    let p = tradeprices::money(&price).ok_or("Please type the price shown on the website, like 129.00.")?;
    let item = shop::items().iter().find(|i| i.key == key).ok_or("That product isn't in the Shop.")?;
    with_db(&db, |c| {
        smartcheck::manual_check(c, &key, &item.retailer, p)?;
        shop::get(c, &key)
    })
}

#[tauri::command]
fn smartcheck_history(db: State<'_, Db>, key: String) -> Result<Vec<smartcheck::CheckRow>, String> {
    with_db(&db, |c| smartcheck::history(c, &key))
}

#[tauri::command]
fn smartcheck_overdue(db: State<'_, Db>, retailer: String) -> Result<Vec<smartcheck::Overdue>, String> {
    with_db(&db, |c| Ok(smartcheck::overdue(c, &retailer, smartcheck::today())))
}

#[tauri::command]
fn smartcheck_last_run(db: State<'_, Db>) -> Result<String, String> {
    with_db(&db, |c| Ok(smartcheck::get_state(c, "lastRun")))
}

/// How current each retailer's product details are.
#[tauri::command]
fn smartcheck_status(db: State<'_, Db>) -> Result<Vec<smartcheck::RetailerChecks>, String> {
    with_db(&db, |c| Ok(smartcheck::status(Some(c), smartcheck::today())))
}

/// Timings for the "Show smoothness" readout: how long the last room build took.
#[tauri::command]
fn perf_info() -> serde_json::Value {
    serde_json::json!({ "lastBuildMs": design::LAST_BUILD_MS.load(std::sync::atomic::Ordering::Relaxed) })
}

#[tauri::command]
fn business_get(app: tauri::AppHandle) -> Result<BusinessProfile, String> {
    match std::fs::read_to_string(business_file(&app)) {
        Ok(t) => serde_json::from_str(&t)
            .map_err(|e| format!("The business details couldn't be read ({e}).")),
        Err(_) => Ok(BusinessProfile::default()),
    }
}

#[tauri::command]
fn business_save(
    app: tauri::AppHandle,
    profile: BusinessProfile,
) -> Result<BusinessProfile, String> {
    if profile.logo.len() > 3_000_000 {
        return Err("That logo picture is too large: please use one under 2 MB.".into());
    }
    if !profile.logo.is_empty() && !profile.logo.starts_with("data:image/") {
        return Err("The logo must be a picture (PNG or JPEG).".into());
    }
    let path = business_file(&app);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let text = serde_json::to_string_pretty(&profile).map_err(|e| e.to_string())?;
    std::fs::write(&path, text)
        .map_err(|e| format!("The business details couldn't be saved ({e})."))?;
    Ok(profile)
}

// ---- Room design

#[tauri::command]
fn design_materials(db: State<'_, Db>, project_id: i64) -> Result<Vec<materials::MaterialLine>, String> {
    with_db(&db, |c| Ok(design::get(c, project_id)?.room.map(|r| materials::for_room(&r)).unwrap_or_default()))
}

#[tauri::command]
fn design_get(db: State<'_, Db>, project_id: i64) -> Result<design::DesignView, String> {
    with_db(&db, |c| design::get(c, project_id))
}

#[tauri::command]
fn design_preview(recipe: design::RoomRecipe) -> Result<design::RoomView, String> {
    design::preview(&recipe)
}

#[tauri::command]
fn design_apply(
    db: State<'_, Db>,
    project_id: i64,
    edit: design::Edit,
) -> Result<design::DesignView, String> {
    with_db(&db, |c| design::apply(c, project_id, edit))
}

#[tauri::command]
fn design_try(
    db: State<'_, Db>,
    project_id: i64,
    edit: design::Edit,
) -> Result<design::DesignView, String> {
    with_db(&db, |c| design::try_edit(c, project_id, edit))
}

#[tauri::command]
fn design_door(
    db: State<'_, Db>,
    project_id: i64,
    label: String,
    degrees: i32,
) -> Result<design::DesignView, String> {
    with_db(&db, |c| design::set_door_open(c, project_id, &label, degrees))
}

#[tauri::command]
fn design_undo(db: State<'_, Db>, project_id: i64) -> Result<design::DesignView, String> {
    with_db(&db, |c| design::undo(c, project_id))
}

#[tauri::command]
fn design_redo(db: State<'_, Db>, project_id: i64) -> Result<design::DesignView, String> {
    with_db(&db, |c| design::redo(c, project_id))
}

// ---- Shop window and retailer catalogue

#[tauri::command]
fn shop_list(db: State<'_, Db>) -> Result<Vec<shop::ShopEntry>, String> {
    with_db(&db, shop::list)
}

/// The shared product library: built-in products and My Catalogue, once each.
#[tauri::command]
fn product_library(db: State<'_, Db>) -> Result<Vec<shop::LibraryProduct>, String> {
    with_db(&db, shop::library)
}

#[tauri::command]
fn shop_get(db: State<'_, Db>, key: String) -> Result<shop::ShopEntry, String> {
    with_db(&db, |c| shop::get(c, &key))
}

/// Adds a Shop product to My Catalogue (or finds the catalogue product it already became).
#[tauri::command]
fn shop_add(db: State<'_, Db>, key: String) -> Result<catalogue::Product, String> {
    with_db(&db, |c| shop::add_to_catalogue(c, &key))
}

/// Reads one Shop product's own page for its picture and current price (only when asked).
#[tauri::command]
async fn shop_read(db: State<'_, Db>, key: String) -> Result<shop::ShopEntry, String> {
    let k = key.clone();
    let read = tauri::async_runtime::spawn_blocking(move || shop::read_item(&k))
        .await
        .map_err(|e| e.to_string())??;
    with_db(&db, |c| {
        // A check asked for by hand is recorded like the background ones.
        if let Some(item) = shop::items().iter().find(|i| i.key == key) {
            let before = smartcheck::current_price(c, &key);
            let row = smartcheck::outcome(&key, &item.retailer, &read, before, "manual", &format!("{}'s product page", item.retailer));
            smartcheck::record(c, &row)?;
        }
        shop::record(c, &key, &read)?;
        shop::get(c, &key)
    })
}

/// The product on a page the user chose in the Shop window, ready to check (with duplicates found).
#[tauri::command]
fn capture_candidate(
    db: State<'_, Db>,
    captured: capture::Captured,
) -> Result<candidates::Candidate, String> {
    with_db(&db, |c| {
        let list = retailers::list(c)?;
        let cand = capture::to_candidate(&list, &captured);
        // A built-in product's own page opened in the Shop window checks its price (B&Q and
        // Wickes refuse programs, so this is how their prices are kept current).
        smartcheck_from_page(c, &cand.input);
        Ok(candidates::check(c, vec![cand])?.remove(0))
    })
}

#[tauri::command]
fn get_product(db: State<'_, Db>, id: i64) -> Result<catalogue::Product, String> {
    with_db(&db, |c| catalogue::get_product(c, id))
}

#[tauri::command]
fn catalogue_compat(db: State<'_, Db>, product_id: i64) -> Result<products::Compatibility, String> {
    with_db(&db, |c| Ok(products::from_catalogue(&catalogue::get_product(c, product_id)?)))
}

#[tauri::command]
fn catalogue_compat_all(
    db: State<'_, Db>,
) -> Result<Vec<(i64, String, String)>, String> {
    with_db(&db, |c| {
        let all = catalogue::list_products(c, &catalogue::ProductQuery::default())?;
        Ok(all
            .iter()
            .map(|p| {
                let k = products::from_catalogue(p);
                (p.id, k.status, k.message)
            })
            .collect())
    })
}

#[tauri::command]
fn retailer_links(db: State<'_, Db>) -> Result<Vec<retailers::CategoryLink>, String> {
    with_db(&db, retailers::links)
}

#[tauri::command]
fn save_retailer_link(
    db: State<'_, Db>,
    retailer: String,
    room: String,
    category: String,
    url: String,
) -> Result<retailers::CategoryLink, String> {
    with_db(&db, |c| retailers::save_link(c, &retailer, &room, &category, &url))
}

#[tauri::command]
fn set_retailer_pictures(db: State<'_, Db>, name: String, on: bool) -> Result<(), String> {
    with_db(&db, |c| retailers::set_show_pictures(c, &name, on))
}

/// The extra choices a product offers (e.g. a shower tray's enclosure), with reasons.
#[tauri::command]
fn product_options(config: products::ProductConfig) -> options::ProductOptions {
    options::for_config(&config)
}

/// Sets how finely models are drawn (1 = Standard, 2 = High) from the quality setting.
#[tauri::command]
fn set_detail(level: u8) {
    products::set_detail(level);
}

#[tauri::command]
fn product_defaults() -> Vec<products::ProductConfig> {
    products::defaults()
}

#[tauri::command]
fn product_preview(config: products::ProductConfig, context: Option<bool>) -> Result<design::SceneView, String> {
    if context.unwrap_or(false) {
        design::product_preview_in_context(&config)
    } else {
        design::product_preview(&config)
    }
}

#[tauri::command]
fn opening_types() -> Vec<serde_json::Value> {
    design::opening_defaults()
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let dir = data_dir(app.handle());
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            let conn = db::open(&dir.join(DB_FILE));
            if let (Err(e), Ok(out)) = (&conn, std::env::var("H3D_SMOKE_OUT")) {
                let _ = std::fs::write(
                    out,
                    serde_json::json!({ "frontendLoaded": false, "error": e }).to_string(),
                );
            }
            app.manage(Db(Mutex::new(conn)));
            // Give the window the app's own icon explicitly (title bar and taskbar), rather than
            // relying on Windows finding it in the program file.
            if let (Some(icon), Some(w)) = (app.default_window_icon().cloned(), app.get_webview_window("main")) {
                let _ = w.set_icon(icon);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            perf_info,
            smartcheck_status,
            smartcheck_history,
            smartcheck_overdue,
            smartcheck_last_run,
            trade_import_text,
            trade_import_file,
            trade_price_set,
            trade_preview_text,
            trade_prices_list,
            trade_price_remove,
            trade_accounts,
            trade_use_account,
            howdens_open_window,
            tap_choices,
            appliance_choices,
            shower_choices,
            texture_set,
            texture_remove,
            texture_list,
            smartcheck_manual,
            kitchen_finishing,
            smartcheck_run_status,
            backups_list,
            backup_restore,
            smartcheck_changes,
            smartcheck_mark_reviewed,
            smartcheck_support,
            smartcheck_check_now,
            glass_choices,
            kitchen_finishing_add,
            smartfit_joins,
            smartfit_finishes,
            business_get,
            business_save,
            app_info,
            app_ready,
            list_customers,
            save_customer,
            delete_customer,
            detach_customer_projects,
            list_projects,
            create_project,
            open_project,
            rename_project,
            delete_project,
            reassign_project,
            save_project_as_customer,
            catalogue_facets,
            list_products,
            save_product,
            delete_product,
            pick_photo,
            product_image,
            open_url,
            pick_import_file,
            import_preview,
            import_candidates,
            extract_urls,
            extract_pages,
            check_candidates,
            commit_candidates,
            save_master_template,
            save_import_report,
            save_render,
            taxonomy,
            list_retailers,
            save_retailer,
            delete_retailer,
            confirm_products,
            price_history,
            recheck_list,
            catalogue_duplicates,
            get_basket,
            add_to_basket,
            set_basket_quantity,
            remove_basket_item,
            refresh_basket_price,
            clear_basket,
            basket_count,
            basket_ensure_quantity,
            set_basket_supplied,
            basket_add_material,
            basket_add_manual,
            set_basket_price,
            design_get,
            design_materials,
            design_preview,
            design_apply,
            design_undo,
            design_try,
            design_door,
            design_redo,
            opening_types,
            product_defaults,
            product_preview,
            set_detail,
            product_options,
            shop_list,
            shop_get,
            product_library,
            shop_add,
            shop_read,
            capture_candidate,
            get_product,
            catalogue_compat,
            catalogue_compat_all,
            retailer_links,
            save_retailer_link,
            set_retailer_pictures,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Handyman 3D Designer");
}
