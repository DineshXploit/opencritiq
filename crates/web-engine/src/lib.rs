pub mod adapter;
pub mod cdp;
pub mod inspector;
pub mod interaction;
pub mod launcher;

pub use adapter::WebAdapter;
pub use cdp::CdpClient;
pub use launcher::{
    allocate_ephemeral_port, check_chromium_status, find_chromium, LaunchedBrowser,
};
