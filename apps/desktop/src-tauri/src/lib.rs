//! Handyman 3D Designer desktop host (Tauri 2).

mod catalogue;
mod db;
mod engine;

use rusqlite::Connection;
use serde::Serialize;
use std::sync::Mutex;
use tauri::{Manager, State};

/// Label shown in the app and used for release naming.
const BUILD_LABEL: &str = "Development build 2";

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
    retailer: String,
    category: Option<String>,
    query: String,
) -> Result<Vec<catalogue::Product>, String> {
    with_db(&db, |c| {
        catalogue::list_products(c, &retailer, category.as_deref(), &query)
    })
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
        let p = catalogue::facets(c)?.iter().map(|f| f.count).sum::<i64>();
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
        .setup(|app| {
            let dir = data_dir(app.handle());
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            let conn = db::open(&dir.join(DB_FILE)).and_then(|c| {
                catalogue::seed_if_empty(&c)?;
                Ok(c)
            });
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
        ])
        .run(tauri::generate_context!())
        .expect("error while running Handyman 3D Designer");
}
