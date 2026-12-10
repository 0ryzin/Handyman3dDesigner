//! Handyman 3D Designer desktop host (Tauri 2).

mod catalogue;
mod db;
mod engine;

use rusqlite::Connection;
use serde::Serialize;
use std::sync::Mutex;
use tauri::{Manager, State};

/// Label shown in the app and used for release naming.
const BUILD_LABEL: &str = "Development build 1";

struct Db(Mutex<Connection>);

fn lock<'a>(db: &'a State<'_, Db>) -> Result<std::sync::MutexGuard<'a, Connection>, String> {
    db.0.lock()
        .map_err(|_| "The database is busy, please try again.".to_string())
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
    db::list_customers(&*lock(&db)?, &query)
}

#[tauri::command]
fn save_customer(db: State<'_, Db>, customer: db::CustomerInput) -> Result<db::Customer, String> {
    db::save_customer(&*lock(&db)?, &customer)
}

#[tauri::command]
fn delete_customer(db: State<'_, Db>, id: i64) -> Result<(), String> {
    db::delete_customer(&*lock(&db)?, id)
}

#[tauri::command]
fn list_projects(
    db: State<'_, Db>,
    query: String,
    sort: String,
) -> Result<Vec<db::Project>, String> {
    db::list_projects(&*lock(&db)?, &query, &sort)
}

#[tauri::command]
fn create_project(
    db: State<'_, Db>,
    customer_id: i64,
    name: String,
    room_type: String,
) -> Result<db::Project, String> {
    db::create_project(&*lock(&db)?, customer_id, &name, &room_type)
}

#[tauri::command]
fn open_project(db: State<'_, Db>, id: i64) -> Result<db::Project, String> {
    db::open_project(&*lock(&db)?, id)
}

#[tauri::command]
fn rename_project(db: State<'_, Db>, id: i64, name: String) -> Result<db::Project, String> {
    db::rename_project(&*lock(&db)?, id, &name)
}

#[tauri::command]
fn delete_project(db: State<'_, Db>, id: i64) -> Result<(), String> {
    db::delete_project(&*lock(&db)?, id)
}

#[tauri::command]
fn catalogue_facets(db: State<'_, Db>) -> Result<Vec<catalogue::Facet>, String> {
    catalogue::facets(&*lock(&db)?)
}

#[tauri::command]
fn list_products(
    db: State<'_, Db>,
    retailer: String,
    category: Option<String>,
    query: String,
) -> Result<Vec<catalogue::Product>, String> {
    catalogue::list_products(&*lock(&db)?, &retailer, category.as_deref(), &query)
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
    let c = lock(&db)?;
    let products = catalogue::facets(&c)?.iter().map(|f| f.count).sum::<i64>();
    let engine = engine::self_check();
    let report = serde_json::json!({
        "frontendLoaded": true,
        "version": env!("CARGO_PKG_VERSION"),
        "buildLabel": BUILD_LABEL,
        "productCount": products,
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
        .setup(|app| {
            let dir = data_dir(app.handle());
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            let conn = db::open(&dir.join("handyman3d.sqlite")).map_err(|e| e.to_string())?;
            catalogue::seed_if_empty(&conn)?;
            app.manage(Db(Mutex::new(conn)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            app_info,
            app_ready,
            list_customers,
            save_customer,
            delete_customer,
            list_projects,
            create_project,
            open_project,
            rename_project,
            delete_project,
            catalogue_facets,
            list_products,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Handyman 3D Designer");
}
