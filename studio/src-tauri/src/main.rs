//! Desktop shell. The service runs in this process and the window reaches it through
//! Tauri IPC: no port is opened. Engine work runs in the bundled `geomeshy` program.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::Arc;

use geomeshy_service::{find_engine, Fault, Service};
use serde_json::Value;
use tauri::ipc::Response;
use tauri::State;
use tauri_plugin_dialog::DialogExt;

type Shared = Arc<Service>;

fn stopped(e: impl std::fmt::Display) -> Value {
    Fault { code: "error", message: e.to_string() }.json()
}

/// Requests may wait for events, so they never run on the window's thread.
#[tauri::command]
async fn rpc(service: State<'_, Shared>, method: String, params: Value) -> Result<Value, Value> {
    let s = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || s.call(&method, &params))
        .await
        .map_err(stopped)?
        .map_err(|f| f.json())
}

#[tauri::command]
async fn blob(service: State<'_, Shared>, project: String, kind: String, id: String) -> Result<Response, Value> {
    let s = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || s.blob(&project, &kind, &id))
        .await
        .map_err(stopped)?
        .map(Response::new)
        .map_err(|f| f.json())
}

#[tauri::command]
async fn pick_folder(app: tauri::AppHandle) -> Result<Option<String>, Value> {
    let picked = tauri::async_runtime::spawn_blocking(move || app.dialog().file().blocking_pick_folder())
        .await
        .map_err(stopped)?;
    Ok(picked.map(|p| p.to_string()))
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Arc::new(Service::new(find_engine(), None)))
        .invoke_handler(tauri::generate_handler![rpc, blob, pick_folder])
        .run(tauri::generate_context!())
        .expect("the window could not be created");
}
