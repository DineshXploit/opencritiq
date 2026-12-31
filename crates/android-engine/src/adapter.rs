use crate::adb::AdbClient;
use crate::hierarchy::parse_uiautomator_xml;
use async_trait::async_trait;
use base64::Engine;
use chrono::Utc;
use opencritiq_core::PlatformAdapter;
use shared_types::{
    ActionKind, ActionRequest, ActionResult, AnimationState, Bounds, DeviceInfo, LiveFrame,
    OcResult, OpenCritiqError, Platform, UiTreeSnapshot,
};
use std::sync::atomic::{AtomicU64, Ordering};

pub struct AndroidAdapter {
    session_id: String,
    serial: String,
    adb: AdbClient,
    snapshot_seq: AtomicU64,
}

impl AndroidAdapter {
    pub fn new(session_id: String, serial: String, adb_path: Option<String>) -> Self {
        Self {
            session_id,
            serial,
            adb: AdbClient::new(adb_path),
            snapshot_seq: AtomicU64::new(1),
        }
    }
}

#[async_trait]
impl PlatformAdapter for AndroidAdapter {
    async fn navigate(&self, _url: &str) -> OcResult<()> {
        Err(OpenCritiqError::Validation(
            "Use launch_android_app for Android sessions".into(),
        ))
    }

    async fn get_ui_tree(&self) -> OcResult<UiTreeSnapshot> {
        let seq = self.snapshot_seq.fetch_add(1, Ordering::Relaxed);
        let info = self.adb.get_device_info(&self.serial).await.ok();
        let vw = info.as_ref().and_then(|i| i.screen_width).unwrap_or(1080) as f64;
        let vh = info.as_ref().and_then(|i| i.screen_height).unwrap_or(2400) as f64;
        let xml = self.adb.dump_ui_xml(&self.serial).await?;
        parse_uiautomator_xml(&xml, &self.session_id, seq, vw, vh)
    }

    async fn get_live_frame(&self) -> OcResult<LiveFrame> {
        let png = self.adb.screencap_png(&self.serial).await?;
        let data_base64 = base64::engine::general_purpose::STANDARD.encode(&png);
        Ok(LiveFrame {
            session_id: self.session_id.clone(),
            platform: Platform::Android,
            mime_type: "image/png".into(),
            data_base64,
            width: 1080,
            height: 2400,
            captured_at: Utc::now().to_rfc3339(),
        })
    }

    async fn execute_action(
        &self,
        req: &ActionRequest,
        target_bounds: Option<Bounds>,
    ) -> OcResult<ActionResult> {
        let (x, y) = match (req.x, req.y, target_bounds) {
            (Some(rx), Some(ry), _) => (rx, ry),
            (_, _, Some(b)) => b.center(),
            _ => (0.0, 0.0),
        };
        match req.action {
            ActionKind::Tap | ActionKind::Click => {
                self.adb.tap(&self.serial, x, y).await?;
                Ok(ok_res(req, format!("Tapped ({:.0}, {:.0})", x, y)))
            }
            ActionKind::DoubleTap | ActionKind::DoubleClick => {
                self.adb.tap(&self.serial, x, y).await?;
                tokio::time::sleep(std::time::Duration::from_millis(80)).await;
                self.adb.tap(&self.serial, x, y).await?;
                Ok(ok_res(req, format!("Double-tapped ({:.0}, {:.0})", x, y)))
            }
            ActionKind::LongPress => {
                let dur = req.duration_ms.unwrap_or(700);
                self.adb.swipe(&self.serial, x, y, x, y, dur).await?;
                Ok(ok_res(
                    req,
                    format!("Long-pressed ({:.0}, {:.0}) for {}ms", x, y, dur),
                ))
            }
            ActionKind::Swipe | ActionKind::Scroll => {
                let ex = req.end_x.unwrap_or(x + req.delta_x.unwrap_or(0.0));
                let ey = req.end_y.unwrap_or(y - req.delta_y.unwrap_or(400.0));
                let dur = req.duration_ms.unwrap_or(300);
                self.adb.swipe(&self.serial, x, y, ex, ey, dur).await?;
                Ok(ok_res(req, format!("Swiped to ({:.0}, {:.0})", ex, ey)))
            }
            ActionKind::TypeText => {
                if target_bounds.is_some() {
                    self.adb.tap(&self.serial, x, y).await?;
                }
                let text = req.text.as_deref().unwrap_or("");
                self.adb.input_text(&self.serial, text).await?;
                Ok(ok_res(req, format!("Typed {} chars", text.len())))
            }
            ActionKind::Back => {
                self.adb.keyevent(&self.serial, "4").await?;
                Ok(ok_res(req, "Pressed Android Back"))
            }
            ActionKind::PressKey => {
                let code = req.key.as_deref().unwrap_or("66");
                self.adb.keyevent(&self.serial, code).await?;
                Ok(ok_res(req, format!("Sent keyevent {}", code)))
            }
            ActionKind::LaunchApp => {
                let pkg = req.url_or_package.as_deref().unwrap_or("");
                self.adb.launch_package(&self.serial, pkg).await?;
                Ok(ok_res(req, format!("Launched {}", pkg)))
            }
            other => Err(OpenCritiqError::Validation(format!(
                "Action {:?} not supported on Android",
                other
            ))),
        }
    }

    async fn highlight_element(&self, _element_id: &str, _bounds: Bounds) -> OcResult<()> {
        // Highlighting is rendered directly as an overlay inside the OpenCritiq viewport.
        Ok(())
    }

    async fn get_animation_state(&self) -> OcResult<AnimationState> {
        // Handled via snapshot transition observation in SessionManager.
        Ok(AnimationState {
            session_id: self.session_id.clone(),
            active_count: 0,
            animations: vec![],
            captured_at: Utc::now().to_rfc3339(),
        })
    }

    async fn get_device_info(&self) -> OcResult<Option<DeviceInfo>> {
        self.adb.get_device_info(&self.serial).await.map(Some)
    }

    async fn launch_app(&self, package: &str) -> OcResult<()> {
        self.adb.launch_package(&self.serial, package).await
    }

    async fn close(&self) -> OcResult<()> {
        Ok(())
    }
}

fn ok_res(req: &ActionRequest, msg: impl Into<String>) -> ActionResult {
    ActionResult {
        success: true,
        action: format!("{:?}", req.action).to_lowercase(),
        element_id: req.element_id.clone(),
        message: msg.into(),
        state_changed: false,
        elapsed_ms: 0,
        changed_node_ids: vec![],
        verification_note: Some("Executed via ADB".into()),
    }
}
