use crate::adapter::PlatformAdapter;
use async_trait::async_trait;
use chrono::Utc;
use shared_types::{
    ActionKind, ActionRequest, ActionResult, AnimationState, Bounds, DeviceInfo, ElementState,
    LiveFrame, NodeSource, OcResult, Platform, UiNode, UiTreeSnapshot,
};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

/// Explicit mock adapter strictly for CI tests, local development without devices,
/// and clearly labeled demo mode. Never used silently as production data.
pub struct MockPlatformAdapter {
    platform: Platform,
    session_id: String,
    url_or_activity: Mutex<String>,
    snapshot_seq: AtomicU64,
    signed_in: Mutex<bool>,
}

impl MockPlatformAdapter {
    pub fn new(session_id: String, platform: Platform, initial_target: Option<String>) -> Self {
        let default_target = match platform {
            Platform::Web => "https://demo.opencritiq.local/login".to_string(),
            Platform::Android => "com.opencritiq.demo/.MainActivity".to_string(),
        };
        Self {
            platform,
            session_id,
            url_or_activity: Mutex::new(initial_target.unwrap_or(default_target)),
            snapshot_seq: AtomicU64::new(1),
            signed_in: Mutex::new(false),
        }
    }

    fn base_node(
        &self,
        id: &str,
        role: &str,
        name: &str,
        parent: Option<&str>,
        children: Vec<&str>,
        bounds: Bounds,
        clickable: bool,
    ) -> UiNode {
        UiNode {
            id: id.into(),
            platform: self.platform,
            node_type: role.into(),
            role: role.into(),
            name: name.into(),
            text: name.into(),
            parent_id: parent.map(Into::into),
            children: children.into_iter().map(Into::into).collect(),
            bounds,
            state: ElementState {
                visible: true,
                enabled: true,
                clickable,
                focusable: clickable || role == "textbox",
                ..Default::default()
            },
            locator: Some(match self.platform {
                Platform::Web => format!("[data-testid='{}']", id),
                Platform::Android => format!("com.opencritiq.demo:id/{}", id),
            }),
            native_class: Some(match self.platform {
                Platform::Web => role.into(),
                Platform::Android => format!("android.widget.{}", role),
            }),
            description: Some(name.into()),
            input_type: if id.contains("password") {
                Some("password".into())
            } else if id.contains("email") {
                Some("email".into())
            } else {
                None
            },
            value: if id.contains("password") {
                Some("secret-demo-password".into())
            } else {
                None
            },
            redacted: false,
            source: match self.platform {
                Platform::Web => NodeSource::DomAccessibility,
                Platform::Android => NodeSource::AndroidAccessibility,
            },
            confidence: 1.0,
            styles: BTreeMap::new(),
            attributes: BTreeMap::new(),
            version: 1,
            custom_rendered: false,
        }
    }
}

#[async_trait]
impl PlatformAdapter for MockPlatformAdapter {
    async fn navigate(&self, url: &str) -> OcResult<()> {
        *self.url_or_activity.lock().unwrap() = url.to_string();
        Ok(())
    }

    async fn get_ui_tree(&self) -> OcResult<UiTreeSnapshot> {
        let seq = self.snapshot_seq.fetch_add(1, Ordering::Relaxed);
        let signed_in = *self.signed_in.lock().unwrap();
        let target = self.url_or_activity.lock().unwrap().clone();

        let (vw, vh) = match self.platform {
            Platform::Web => (1280.0, 720.0),
            Platform::Android => (1080.0, 2400.0),
        };

        let nodes = vec![
            self.base_node(
                "root_001",
                "main",
                "Mock Application Root",
                None,
                vec!["form_001"],
                Bounds {
                    x: 0.0,
                    y: 0.0,
                    width: vw,
                    height: vh,
                },
                false,
            ),
            self.base_node(
                "form_001",
                "form",
                if signed_in {
                    "Dashboard Panel"
                } else {
                    "Sign In Form"
                },
                Some("root_001"),
                vec!["email_001", "password_001", "signin_btn_001"],
                Bounds {
                    x: 80.0,
                    y: 120.0,
                    width: 420.0,
                    height: 340.0,
                },
                false,
            ),
            self.base_node(
                "email_001",
                "textbox",
                "Email",
                Some("form_001"),
                vec![],
                Bounds {
                    x: 110.0,
                    y: 170.0,
                    width: 360.0,
                    height: 44.0,
                },
                true,
            ),
            self.base_node(
                "password_001",
                "textbox",
                "Password",
                Some("form_001"),
                vec![],
                Bounds {
                    x: 110.0,
                    y: 234.0,
                    width: 360.0,
                    height: 44.0,
                },
                true,
            ),
            self.base_node(
                "signin_btn_001",
                "button",
                if signed_in { "Signed In" } else { "Sign In" },
                Some("form_001"),
                vec![],
                Bounds {
                    x: 110.0,
                    y: 310.0,
                    width: 160.0,
                    height: 48.0,
                },
                true,
            ),
        ];

        Ok(UiTreeSnapshot {
            session_id: self.session_id.clone(),
            platform: self.platform,
            root_id: Some("root_001".into()),
            nodes,
            viewport_width: vw,
            viewport_height: vh,
            url_or_activity: Some(target),
            loading: false,
            accessibility_warning: None,
            captured_at: Utc::now().to_rfc3339(),
            snapshot_id: seq,
        })
    }

    async fn get_live_frame(&self) -> OcResult<LiveFrame> {
        Ok(LiveFrame {
            session_id: self.session_id.clone(),
            platform: self.platform,
            mime_type: "image/png".into(),
            // 1x1 transparent PNG placeholder strictly for mock/CI adapter
            data_base64: "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII=".into(),
            width: 1,
            height: 1,
            captured_at: Utc::now().to_rfc3339(),
        })
    }

    async fn execute_action(
        &self,
        req: &ActionRequest,
        _target_bounds: Option<Bounds>,
    ) -> OcResult<ActionResult> {
        let mut changed = false;
        if matches!(req.action, ActionKind::Click | ActionKind::Tap)
            && req.element_id.as_deref() == Some("signin_btn_001")
        {
            *self.signed_in.lock().unwrap() = true;
            changed = true;
        }
        Ok(ActionResult {
            success: true,
            action: format!("{:?}", req.action).to_lowercase(),
            element_id: req.element_id.clone(),
            message: format!("[MOCK] Executed {:?}", req.action),
            state_changed: changed,
            elapsed_ms: 12,
            changed_node_ids: if changed {
                vec!["signin_btn_001".into()]
            } else {
                vec![]
            },
            verification_note: Some("Verified against mock state".into()),
        })
    }

    async fn highlight_element(&self, _element_id: &str, _bounds: Bounds) -> OcResult<()> {
        Ok(())
    }

    async fn get_animation_state(&self) -> OcResult<AnimationState> {
        Ok(AnimationState {
            session_id: self.session_id.clone(),
            active_count: 0,
            animations: vec![],
            captured_at: Utc::now().to_rfc3339(),
        })
    }

    async fn get_device_info(&self) -> OcResult<Option<DeviceInfo>> {
        if self.platform == Platform::Android {
            Ok(Some(DeviceInfo {
                serial: "mock-emulator-5554".into(),
                state: "device".into(),
                model: Some("Mock Pixel".into()),
                manufacturer: Some("OpenCritiq CI".into()),
                android_version: Some("14".into()),
                sdk_level: Some(34),
                screen_width: Some(1080),
                screen_height: Some(2400),
                is_emulator: true,
                current_package: Some("com.opencritiq.demo".into()),
                current_activity: Some(".MainActivity".into()),
            }))
        } else {
            Ok(None)
        }
    }

    async fn launch_app(&self, package: &str) -> OcResult<()> {
        *self.url_or_activity.lock().unwrap() = package.to_string();
        Ok(())
    }

    async fn close(&self) -> OcResult<()> {
        Ok(())
    }
}
