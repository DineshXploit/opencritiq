#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;

use commands::AppState;
use event_stream::EventBus;
use mcp_server::run_http_server;
use opencritiq_core::{AppConfig, SessionManager};

fn main() {
    tracing_subscriber::fmt::init();
    let config = AppConfig::load();
    let events = EventBus::default();
    let manager = SessionManager::new(events);

    if config.mcp_http_enabled {
        let m = manager.clone();
        let c = config.clone();
        let port = config.mcp_http_port;
        tauri::async_runtime::spawn(async move {
            if let Err(e) = run_http_server(m, c, port).await {
                tracing::error!("MCP HTTP server failed: {}", e);
            }
        });
    }

    tauri::Builder::default()
        .manage(AppState { manager, config })
        .invoke_handler(tauri::generate_handler![
            commands::list_sessions,
            commands::connect_session,
            commands::close_session,
            commands::navigate_to_url,
            commands::get_ui_tree,
            commands::get_live_frame,
            commands::find_elements,
            commands::highlight_element,
            commands::perform_action,
            commands::get_animation_state,
            commands::get_recent_events,
            commands::get_diagnostics,
            commands::list_android_devices,
            commands::export_report,
            commands::get_config,
        ])
        .run(tauri::generate_context!())
        .expect("error while running OpenCritiq desktop application");
}
