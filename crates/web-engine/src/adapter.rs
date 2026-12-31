use crate::cdp::CdpClient;
use crate::inspector::{capture_animations, capture_ui_snapshot, inject_highlight_overlay};
use crate::interaction::execute_web_action;
use crate::launcher::LaunchedBrowser;
use async_trait::async_trait;
use chrono::Utc;
use opencritiq_core::PlatformAdapter;
use serde_json::json;
use shared_types::{
    ActionRequest, ActionResult, AnimationState, Bounds, DeviceInfo, LiveFrame, OcResult,
    OpenCritiqError, Platform, UiTreeSnapshot,
};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use tokio::sync::Mutex;

pub struct WebAdapter {
    session_id: String,
    cdp: CdpClient,
    browser: Arc<Mutex<Option<LaunchedBrowser>>>,
    snapshot_seq: AtomicU64,
}

impl WebAdapter {
    pub async fn launch_new(
        session_id: String,
        chromium_path: Option<&str>,
        debug_port: u16,
        headless: bool,
        initial_url: Option<&str>,
    ) -> OcResult<Self> {
        let browser =
            LaunchedBrowser::launch(chromium_path, debug_port, headless, initial_url).await?;
        let ws_url = browser.discover_page_ws_url().await?;
        let cdp = CdpClient::connect_with_port(&ws_url, debug_port).await?;
        cdp.enable_core_domains().await?;
        Ok(Self {
            session_id,
            cdp,
            browser: Arc::new(Mutex::new(Some(browser))),
            snapshot_seq: AtomicU64::new(1),
        })
    }

    pub async fn attach_existing(session_id: String, ws_url: &str) -> OcResult<Self> {
        let cdp = CdpClient::connect(ws_url).await?;
        cdp.enable_core_domains().await?;
        Ok(Self {
            session_id,
            cdp,
            browser: Arc::new(Mutex::new(None)),
            snapshot_seq: AtomicU64::new(1),
        })
    }
}

#[async_trait]
impl PlatformAdapter for WebAdapter {
    async fn navigate(&self, url: &str) -> OcResult<()> {
        if self
            .cdp
            .send_with_timeout("Page.navigate", json!({ "url": url }), 10)
            .await
            .is_err()
        {
            let encoded_url = serde_json::to_string(url).unwrap_or_else(|_| "\"\"".to_string());
            let js = format!("location.href = {}; true", encoded_url);
            self.cdp
                .send(
                    "Runtime.evaluate",
                    json!({ "expression": js, "returnByValue": true }),
                )
                .await?;
        }
        Ok(())
    }

    async fn get_ui_tree(&self) -> OcResult<UiTreeSnapshot> {
        let seq = self.snapshot_seq.fetch_add(1, Ordering::Relaxed);
        capture_ui_snapshot(&self.cdp, &self.session_id, seq).await
    }

    async fn get_live_frame(&self) -> OcResult<LiveFrame> {
        if let Some((data_base64, width, height)) = self.cdp.latest_screencast_frame().await {
            return Ok(LiveFrame {
                session_id: self.session_id.clone(),
                platform: Platform::Web,
                mime_type: "image/jpeg".into(),
                data_base64,
                width,
                height,
                captured_at: Utc::now().to_rfc3339(),
            });
        }
        let res = self
            .cdp
            .send("Page.captureScreenshot", json!({ "format": "png" }))
            .await?;
        let data = res
            .get("data")
            .and_then(|v| v.as_str())
            .ok_or_else(|| OpenCritiqError::Adapter("Missing screenshot data from CDP".into()))?;
        let dims = self
            .cdp
            .send(
                "Runtime.evaluate",
                json!({ "expression": "({ w: window.innerWidth, h: window.innerHeight })", "returnByValue": true }),
            )
            .await
            .ok();
        let width = dims
            .as_ref()
            .and_then(|d| d.pointer("/result/value/w"))
            .and_then(|v| v.as_u64())
            .unwrap_or(1280) as u32;
        let height = dims
            .as_ref()
            .and_then(|d| d.pointer("/result/value/h"))
            .and_then(|v| v.as_u64())
            .unwrap_or(720) as u32;
        Ok(LiveFrame {
            session_id: self.session_id.clone(),
            platform: Platform::Web,
            mime_type: "image/png".into(),
            data_base64: data.to_string(),
            width,
            height,
            captured_at: Utc::now().to_rfc3339(),
        })
    }

    async fn execute_action(
        &self,
        req: &ActionRequest,
        target_bounds: Option<Bounds>,
    ) -> OcResult<ActionResult> {
        execute_web_action(&self.cdp, req, target_bounds).await
    }

    async fn highlight_element(&self, element_id: &str, bounds: Bounds) -> OcResult<()> {
        inject_highlight_overlay(&self.cdp, bounds, element_id).await
    }

    async fn get_animation_state(&self) -> OcResult<AnimationState> {
        capture_animations(&self.cdp, &self.session_id).await
    }

    async fn get_device_info(&self) -> OcResult<Option<DeviceInfo>> {
        Ok(None)
    }

    async fn launch_app(&self, _package: &str) -> OcResult<()> {
        Err(OpenCritiqError::Validation(
            "launch_app is only supported on Android sessions".into(),
        ))
    }

    async fn close(&self) -> OcResult<()> {
        if let Some(browser) = self.browser.lock().await.take() {
            browser.shutdown().await;
        }
        Ok(())
    }

    async fn evaluate_js(&self, expression: &str) -> OcResult<serde_json::Value> {
        crate::diagnostics::evaluate_js(&self.cdp, expression).await
    }

    async fn get_console_logs(&self) -> OcResult<Vec<shared_types::ConsoleLogEntry>> {
        Ok(self.cdp.console_logs().await)
    }

    async fn get_network_failures(&self) -> OcResult<Vec<shared_types::NetworkFailureEntry>> {
        Ok(self.cdp.network_failures().await)
    }

    async fn get_perf_metrics(&self) -> OcResult<shared_types::PerfMetrics> {
        crate::diagnostics::get_perf_metrics(&self.cdp).await
    }

    async fn run_a11y_audit(&self) -> OcResult<shared_types::A11yReport> {
        crate::diagnostics::run_a11y_audit(&self.cdp).await
    }

    async fn start_screencast(&self) -> OcResult<()> {
        self.cdp.start_screencast().await
    }

    async fn stop_screencast(&self) -> OcResult<()> {
        self.cdp.stop_screencast().await
    }
}
