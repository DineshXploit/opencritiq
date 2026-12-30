pub mod adapter;
pub mod adb;
pub mod appium;
pub mod diagnostics;
pub mod hierarchy;
pub mod scrcpy;

pub use adapter::AndroidAdapter;
pub use adb::AdbClient;
pub use appium::AppiumClient;
pub use diagnostics::run_android_diagnostics;
pub use hierarchy::{parse_android_bounds, parse_uiautomator_xml};
pub use scrcpy::ScrcpySession;
