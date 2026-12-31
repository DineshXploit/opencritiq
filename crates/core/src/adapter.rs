use async_trait::async_trait;
use shared_types::{
    ActionRequest, ActionResult, AnimationState, Bounds, DeviceInfo, LiveFrame, OcResult,
    UiTreeSnapshot,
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
}
