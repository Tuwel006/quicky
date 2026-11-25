use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use std::{path::PathBuf, process::Command, sync::Mutex, time::{SystemTime, UNIX_EPOCH}};
use tauri::{Manager, State};
use uuid::Uuid;

struct AppDb(Mutex<Connection>);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Provider {
    id: String,
    name: String,
    kind: String,
    installed: bool,
    executable: Option<String>,
    detail: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Session {
    id: String,
    provider_id: String,
    title: String,
    working_directory: Option<String>,
    external_session_id: Option<String>,
    created_at: i64,
    last_used_at: i64,
}

fn now_epoch() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs() as i64
}

fn database_path(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join("universal-ai.sqlite3"))
}

fn init_db(conn: &Connection) -> Result<(), String> {
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA foreign_keys = ON;
         CREATE TABLE IF NOT EXISTS providers (
           id TEXT PRIMARY KEY,
           name TEXT NOT NULL,
           kind TEXT NOT NULL,
           enabled INTEGER NOT NULL DEFAULT 1
         );
         CREATE TABLE IF NOT EXISTS sessions (
           id TEXT PRIMARY KEY,
           provider_id TEXT NOT NULL,
           title TEXT NOT NULL,
           working_directory TEXT,
           external_session_id TEXT,
           created_at INTEGER NOT NULL,
           last_used_at INTEGER NOT NULL
         );
         CREATE INDEX IF NOT EXISTS idx_sessions_provider ON sessions(provider_id);
         CREATE TABLE IF NOT EXISTS preferences (
           key TEXT PRIMARY KEY,
           value TEXT NOT NULL
         );"
    ).map_err(|e| e.to_string())?;

    let defaults = [
        ("claude-code", "Claude Code", "local"),
        ("codex", "OpenAI Codex", "local"),
        ("copilot", "GitHub Copilot", "local"),
        ("chatgpt-web", "ChatGPT", "browser"),
        ("claude-web", "Claude.ai", "browser"),
        ("gemini-web", "Gemini", "browser"),
    ];
    for (id, name, kind) in defaults {
        conn.execute(
            "INSERT OR IGNORE INTO providers (id, name, kind) VALUES (?1, ?2, ?3)",
            params![id, name, kind],
        ).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn executable_exists(command: &str) -> bool {
    let finder = if cfg!(windows) { "where" } else { "which" };
    Command::new(finder)
        .arg(command)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

#[tauri::command]
fn list_providers() -> Vec<Provider> {
    let definitions = [
        ("claude-code", "Claude Code", "local", Some("claude")),
        ("codex", "OpenAI Codex", "local", Some("codex")),
        ("copilot", "GitHub Copilot", "local", Some("copilot")),
        ("chatgpt-web", "ChatGPT", "browser", None),
        ("claude-web", "Claude.ai", "browser", None),
        ("gemini-web", "Gemini", "browser", None),
    ];
    definitions.iter().map(|(id, name, kind, executable)| {
        let installed = executable.map(executable_exists).unwrap_or(false);
        let detail = if *kind == "local" {
            if installed { "CLI executable found; authentication is not verified".to_string() }
            else { "CLI executable not found on PATH".to_string() }
        } else {
            "Browser integration is not connected in this build".to_string()
        };
        Provider {
            id: (*id).to_string(),
            name: (*name).to_string(),
            kind: (*kind).to_string(),
            installed,
            executable: executable.map(str::to_string),
            detail,
        }
    }).collect()
}

#[tauri::command]
fn list_sessions(provider_id: String, db: State<'_, AppDb>) -> Result<Vec<Session>, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn.prepare(
        "SELECT id, provider_id, title, working_directory, external_session_id, created_at, last_used_at
         FROM sessions WHERE provider_id = ?1 ORDER BY last_used_at DESC"
    ).map_err(|e| e.to_string())?;
    let rows = stmt.query_map(params![provider_id], |row| {
        Ok(Session {
            id: row.get(0)?,
            provider_id: row.get(1)?,
            title: row.get(2)?,
            working_directory: row.get(3)?,
            external_session_id: row.get(4)?,
            created_at: row.get(5)?,
            last_used_at: row.get(6)?,
        })
    }).map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

#[tauri::command]
fn create_session(provider_id: String, title: String, db: State<'_, AppDb>) -> Result<Session, String> {
    if title.trim().is_empty() { return Err("Session title cannot be empty".into()); }
    let id = Uuid::new_v4().to_string();
    let timestamp = now_epoch();
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO sessions (id, provider_id, title, created_at, last_used_at) VALUES (?1, ?2, ?3, ?4, ?4)",
        params![id, provider_id, title.trim(), timestamp],
    ).map_err(|e| e.to_string())?;
    Ok(Session {
        id, provider_id, title: title.trim().to_string(),
        working_directory: None, external_session_id: None,
        created_at: timestamp, last_used_at: timestamp
    })
}

#[tauri::command]
fn set_preference(key: String, value: String, db: State<'_, AppDb>) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT INTO preferences (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value],
    ).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn get_preference(key: String, db: State<'_, AppDb>) -> Result<Option<String>, String> {
    let conn = db.0.lock().map_err(|e| e.to_string())?;
    conn.query_row("SELECT value FROM preferences WHERE key = ?1", params![key], |row| row.get(0))
        .optional().map_err(|e| e.to_string())
}

#[tauri::command]
fn app_data_location(app: tauri::AppHandle) -> Result<String, String> {
    database_path(&app).map(|p| p.display().to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let path = database_path(&app.handle()).map_err(std::io::Error::other)?;
            let conn = Connection::open(path)?;
            init_db(&conn).map_err(std::io::Error::other)?;
            app.manage(AppDb(Mutex::new(conn)));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_providers, list_sessions, create_session,
            set_preference, get_preference, app_data_location
        ])
        .run(tauri::generate_context!())
        .expect("error while running Universal AI Overlay");
}
