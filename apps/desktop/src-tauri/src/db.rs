//! Local SQLite storage for customers and projects.

use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// Room types a project can start with. The room model itself is not limited to these.
pub const ROOM_TYPES: [&str; 5] = ["kitchen", "bathroom", "bedroom", "utility", "other"];

pub fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn open(path: &Path) -> rusqlite::Result<Connection> {
    let c = Connection::open(path)?;
    init(&c)?;
    Ok(c)
}

pub fn init(c: &Connection) -> rusqlite::Result<()> {
    c.execute_batch(
        "PRAGMA foreign_keys = ON;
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
         PRAGMA user_version = 1;",
    )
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
    pub customer_id: i64,
    pub customer_name: String,
    pub name: String,
    pub room_type: String,
    pub created_at: i64,
    pub updated_at: i64,
    pub last_opened_at: Option<i64>,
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
    let mut st = c.prepare(&sql).map_err(|e| e.to_string())?;
    let rows = st
        .query_map(params![like(query)], customer_row)
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())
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
                .map_err(|e| e.to_string())?;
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
            .map_err(|e| e.to_string())?;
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
        .map_err(|e| e.to_string())?;
    if n > 0 {
        return Err(format!(
            "This customer still has {n} project{}. Delete or move those first.",
            if n == 1 { "" } else { "s" }
        ));
    }
    c.execute("DELETE FROM customers WHERE id=?1", params![id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

fn project_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<Project> {
    Ok(Project {
        id: r.get(0)?,
        customer_id: r.get(1)?,
        customer_name: r.get(2)?,
        name: r.get(3)?,
        room_type: r.get(4)?,
        created_at: r.get(5)?,
        updated_at: r.get(6)?,
        last_opened_at: r.get(7)?,
    })
}

const PROJECT_SELECT: &str = "SELECT p.id, p.customer_id, c.name, p.name, p.room_type, p.created_at, p.updated_at, p.last_opened_at
     FROM projects p JOIN customers c ON c.id = p.customer_id";

pub fn list_projects(c: &Connection, query: &str, sort: &str) -> Result<Vec<Project>, String> {
    let order = match sort {
        "name" => "p.name COLLATE NOCASE",
        "customer" => "c.name COLLATE NOCASE, p.name COLLATE NOCASE",
        _ => "COALESCE(p.last_opened_at, p.updated_at) DESC, p.id DESC",
    };
    let sql = format!(
        "{PROJECT_SELECT} WHERE p.name LIKE ?1 OR c.name LIKE ?1 OR p.room_type LIKE ?1 ORDER BY {order}"
    );
    let mut st = c.prepare(&sql).map_err(|e| e.to_string())?;
    let rows = st
        .query_map(params![like(query)], project_row)
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())
}

pub fn get_project(c: &Connection, id: i64) -> Result<Project, String> {
    let sql = format!("{PROJECT_SELECT} WHERE p.id = ?1");
    c.query_row(&sql, params![id], project_row)
        .map_err(|_| "That project could not be found.".to_string())
}

pub fn create_project(
    c: &Connection,
    customer_id: i64,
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
    get_customer(c, customer_id)?;
    let t = now();
    c.execute(
        "INSERT INTO projects (customer_id, name, room_type, created_at, updated_at, last_opened_at) VALUES (?1,?2,?3,?4,?4,?4)",
        params![customer_id, name, room_type, t],
    )
    .map_err(|e| e.to_string())?;
    get_project(c, c.last_insert_rowid())
}

pub fn open_project(c: &Connection, id: i64) -> Result<Project, String> {
    c.execute(
        "UPDATE projects SET last_opened_at=?1 WHERE id=?2",
        params![now(), id],
    )
    .map_err(|e| e.to_string())?;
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
    .map_err(|e| e.to_string())?;
    get_project(c, id)
}

pub fn delete_project(c: &Connection, id: i64) -> Result<(), String> {
    c.execute("DELETE FROM projects WHERE id=?1", params![id])
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mem() -> Connection {
        let c = Connection::open_in_memory().expect("open");
        init(&c).expect("init");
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
        let p1 = create_project(&c, a.id, "Kitchen refit", "kitchen").expect("p1");
        create_project(&c, b.id, "Bathroom", "bathroom").expect("p2");
        assert_eq!(p1.customer_name, "Alice");
        assert_eq!(list_projects(&c, "", "name").expect("l").len(), 2);
        assert_eq!(list_projects(&c, "alice", "recent").expect("l").len(), 1);
        assert_eq!(list_projects(&c, "bathroom", "recent").expect("l").len(), 1);
        assert!(create_project(&c, a.id, "x", "garage").is_err());
        assert!(create_project(&c, 999, "x", "kitchen").is_err());
        assert!(create_project(&c, a.id, " ", "kitchen").is_err());
    }

    #[test]
    fn customer_with_projects_cannot_be_deleted() {
        let c = mem();
        let a = save_customer(&c, &cust("Alice")).expect("a");
        let p = create_project(&c, a.id, "Job", "other").expect("p");
        assert!(delete_customer(&c, a.id).is_err());
        assert_eq!(get_customer(&c, a.id).expect("c").project_count, 1);
        delete_project(&c, p.id).expect("del");
        delete_customer(&c, a.id).expect("del customer");
    }

    #[test]
    fn data_survives_reopen() {
        let dir = std::env::temp_dir().join(format!("h3d-test-{}-{}", std::process::id(), now()));
        std::fs::create_dir_all(&dir).expect("dir");
        let path = dir.join("t.sqlite");
        {
            let c = open(&path).expect("open");
            let a = save_customer(&c, &cust("Persisted")).expect("a");
            create_project(&c, a.id, "Saved job", "bedroom").expect("p");
        }
        let c = open(&path).expect("reopen");
        let ps = list_projects(&c, "", "recent").expect("list");
        assert_eq!(ps.len(), 1);
        assert_eq!(ps[0].name, "Saved job");
        assert_eq!(ps[0].customer_name, "Persisted");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
