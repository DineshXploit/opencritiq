use async_trait::async_trait;
use shared_types::{
    A11yReport, ActionRequest, ActionResult, AnimationState, Bounds, ConsoleLogEntry, DeviceInfo,
    LiveFrame, NetworkFailureEntry, OcResult, OpenCritiqError, PerfMetrics, UiTreeSnapshot,
};

#[async_trait]
pub trait PlatformAdapter: Send + Sync {
    async fn navigate(&self, url: &str) -> OcResult<()>;
    async fn get_ui_tree(&self) -> OcResult<UiTreeSnapshot>;
    async fn get_live_frame(&self) -> OcResult<LiveFrame>;
    async fn execute_action(
        &self,
        req: &ActionRequest,
        target_bounds: Option<Bounds>,
    ) -> OcResult<ActionResult>;
    async fn highlight_element(&self, element_id: &str, bounds: Bounds) -> OcResult<()>;
    async fn get_animation_state(&self) -> OcResult<AnimationState>;
    async fn get_device_info(&self) -> OcResult<Option<DeviceInfo>>;
    async fn launch_app(&self, package: &str) -> OcResult<()>;
    async fn close(&self) -> OcResult<()>;

    // Phase 1 deeper diagnostics (optional per platform, default unsupported/empty).
    async fn evaluate_js(&self, _expression: &str) -> OcResult<serde_json::Value> {
        Err(OpenCritiqError::Validation(
            "evaluate_js is only supported on Web sessions".into(),
        ))
    }
    async fn get_console_logs(&self) -> OcResult<Vec<ConsoleLogEntry>> {
        Ok(vec![])
    }
    async fn get_network_failures(&self) -> OcResult<Vec<NetworkFailureEntry>> {
        Ok(vec![])
    }
    async fn get_perf_metrics(&self) -> OcResult<PerfMetrics> {
        Err(OpenCritiqError::Validation(
            "get_perf_metrics is only supported on Web sessions".into(),
        ))
    }
    async fn run_a11y_audit(&self) -> OcResult<A11yReport> {
        Err(OpenCritiqError::Validation(
            "run_a11y_audit is only supported on Web sessions".into(),
        ))
    }
    async fn start_screencast(&self) -> OcResult<()> {
        Err(OpenCritiqError::Validation(
            "start_screencast is only supported on Web sessions".into(),
        ))
    }
    async fn stop_screencast(&self) -> OcResult<()> {
        Ok(())
    }
}
