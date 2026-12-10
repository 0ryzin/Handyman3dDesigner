//! Handyman 3D Designer desktop host (Tauri 2).

mod basket;
mod catalogue;
mod db;
mod engine;
mod images;
mod import;
mod util;

use rusqlite::Connection;
use serde::Serialize;
use std::sync::Mutex;
use tauri::{Manager, State};

/// Label shown in the app and used for release naming.
const BUILD_LABEL: &str = "Development build 3";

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

#[tauri::command]
fn import_run(
    app: tauri::AppHandle,
    db: State<'_, Db>,
    path: String,
    options: import::ImportOptions,
    dry_run: bool,
) -> Result<import::Report, String> {
    with_db(&db, |c| {
        import::run_import(
            c,
            std::path::Path::new(&path),
            &options,
            &images::images_dir(&data_dir(&app)),
            dry_run,
        )
    })
}

/// Saves an empty spreadsheet template where the owner chooses. Returns the saved path.
#[tauri::command]
async fn save_import_template(app: tauri::AppHandle) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    let picked = app
        .dialog()
        .file()
        .set_title("Save the product spreadsheet template")
        .set_file_name("Handyman3D product template.csv")
        .add_filter("CSV spreadsheet", &["csv"])
        .blocking_save_file();
    let Some(file) = picked else { return Ok(None) };
    let path = file.into_path().map_err(|e| e.to_string())?;
    import::write_template(&path)?;
    Ok(Some(path.display().to_string()))
}

#[tauri::command]
async fn save_import_report(
    app: tauri::AppHandle,
    report: import::Report,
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
    import::write_error_report(&path, &report)?;
    Ok(Some(path.display().to_string()))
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
    });
    std::fs::write(&out, report.to_string()).map_err(|e| e.to_string())?;
    app.exit(0);
    Ok(())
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
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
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
            import_run,
            save_import_template,
            save_import_report,
            get_basket,
            add_to_basket,
            set_basket_quantity,
            remove_basket_item,
            refresh_basket_price,
            clear_basket,
            basket_count,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Handyman 3D Designer");
}
