use android_engine::{run_android_diagnostics, AdbClient, AndroidAdapter};
use opencritiq_core::{AppConfig, InspectionReport, SessionManager};
use shared_types::{
    ActionRequest, ActionResult, AgentEvent, AnimationState, ConnectSessionRequest,
    DependencyStatus, DeviceInfo, LiveFrame, NodeQuery, Platform, SessionInfo, UiNode,
    UiTreeSnapshot,
};
use std::sync::Arc;
use tauri::State;
use web_engine::{allocate_ephemeral_port, check_chromium_status, WebAdapter};

pub struct AppState {
    pub manager: SessionManager,
    pub config: AppConfig,
}

#[tauri::command]
pub async fn list_sessions(state: State<'_, AppState>) -> Result<Vec<SessionInfo>, String> {
    Ok(state.manager.list_sessions().await)
}

#[tauri::command]
pub async fn connect_session(
    state: State<'_, AppState>,
    req: ConnectSessionRequest,
) -> Result<SessionInfo, String> {
    if req.use_mock.unwrap_or(false) {
        return Ok(state.manager.connect_mock(&req).await);
    }
    match req.platform {
        Platform::Web => {
            let sid = SessionManager::new_session_id();
            let adapter = if let Some(ref ws) = req.endpoint {
                WebAdapter::attach_existing(sid.clone(), ws)
                    .await
                    .map_err(|e| e.to_string())?
            } else {
                let port = allocate_ephemeral_port().map_err(|e| e.to_string())?;
                WebAdapter::launch_new(
                    sid.clone(),
                    state.config.chromium_path.as_deref(),
                    port,
                    req.headless.unwrap_or(false),
                    req.target.as_deref(),
                )
                .await
                .map_err(|e| e.to_string())?
            };
            Ok(state
                .manager
                .register_session_with_id(sid, &req, Arc::new(adapter), false)
                .await)
        }
        Platform::Android => {
            let serial = req
                .endpoint
                .clone()
                .ok_or("Android device serial is required")?;
            let sid = SessionManager::new_session_id();
            let adapter = AndroidAdapter::new(sid.clone(), serial, state.config.adb_path.clone());
            Ok(state
                .manager
                .register_session_with_id(sid, &req, Arc::new(adapter), false)
                .await)
        }
    }
}

#[tauri::command]
pub async fn close_session(state: State<'_, AppState>, session_id: String) -> Result<(), String> {
    state
        .manager
        .close_session(&session_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn navigate_to_url(
    state: State<'_, AppState>,
    session_id: String,
    url: String,
) -> Result<(), String> {
    state
        .manager
        .navigate(&session_id, &url)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_ui_tree(
    state: State<'_, AppState>,
    session_id: String,
) -> Result<UiTreeSnapshot, String> {
    state
        .manager
        .get_ui_tree(&session_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_live_frame(
    state: State<'_, AppState>,
    session_id: String,
) -> Result<LiveFrame, String> {
    state
        .manager
        .get_live_frame(&session_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn find_elements(
    state: State<'_, AppState>,
    session_id: String,
    query: NodeQuery,
) -> Result<Vec<UiNode>, String> {
    state
        .manager
        .find_elements(&session_id, &query)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn highlight_element(
    state: State<'_, AppState>,
    session_id: String,
    element_id: String,
) -> Result<(), String> {
    state
        .manager
        .highlight_element(&session_id, &element_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn perform_action(
    state: State<'_, AppState>,
    req: ActionRequest,
) -> Result<ActionResult, String> {
    state
        .manager
        .perform_action(&req)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_animation_state(
    state: State<'_, AppState>,
    session_id: String,
) -> Result<AnimationState, String> {
    state
        .manager
        .get_animation_state(&session_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn get_recent_events(
    state: State<'_, AppState>,
    session_id: Option<String>,
    limit: Option<usize>,
) -> Result<Vec<AgentEvent>, String> {
    Ok(state
        .manager
        .events()
        .recent(session_id.as_deref(), limit.unwrap_or(100)))
}

#[tauri::command]
pub async fn get_diagnostics(state: State<'_, AppState>) -> Result<Vec<DependencyStatus>, String> {
    let mut deps = vec![check_chromium_status(state.config.chromium_path.as_deref())];
    deps.extend(run_android_diagnostics(
        state.config.adb_path.as_deref(),
        state.config.scrcpy_path.as_deref(),
    ));
    Ok(deps)
}

#[tauri::command]
pub async fn list_android_devices(state: State<'_, AppState>) -> Result<Vec<DeviceInfo>, String> {
    let adb = AdbClient::new(state.config.adb_path.clone());
    adb.list_devices().await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn export_report(
    state: State<'_, AppState>,
    session_id: String,
) -> Result<InspectionReport, String> {
    state
        .manager
        .export_report(&session_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_config(state: State<'_, AppState>) -> AppConfig {
    state.config.clone()
}
