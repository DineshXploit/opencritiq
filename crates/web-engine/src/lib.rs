pub mod adapter;
pub mod cdp;
pub mod diagnostics;
pub mod inspector;
pub mod interaction;
pub mod launcher;

pub use adapter::WebAdapter;
pub use cdp::CdpClient;
pub use diagnostics::compare_screenshots_base64;
pub use launcher::{
    allocate_ephemeral_port, check_chromium_status, find_chromium, LaunchedBrowser,
};
