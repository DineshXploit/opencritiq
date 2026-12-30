use shared_types::DependencyStatus;
use std::process::Command;

fn check_binary(name: &str, bin: &str, version_args: &[&str], guidance: &str) -> DependencyStatus {
    match Command::new(bin).args(version_args).output() {
        Ok(out) if out.status.success() => {
            let ver = String::from_utf8_lossy(&out.stdout)
                .lines()
                .next()
                .unwrap_or("")
                .trim()
                .to_string();
            let path = Command::new("which")
                .arg(bin)
                .output()
                .ok()
                .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
                .filter(|s| !s.is_empty());
            DependencyStatus {
                name: name.into(),
                installed: true,
                version: if ver.is_empty() { None } else { Some(ver) },
                path,
                guidance: None,
            }
        }
        _ => DependencyStatus {
            name: name.into(),
            installed: false,
            version: None,
            path: None,
            guidance: Some(guidance.into()),
        },
    }
}

pub fn run_android_diagnostics(
    adb_path: Option<&str>,
    scrcpy_path: Option<&str>,
) -> Vec<DependencyStatus> {
    vec![
        check_binary(
            "Android Debug Bridge (ADB)",
            adb_path.unwrap_or("adb"),
            &["version"],
            "Install Android SDK Platform-Tools and ensure 'adb' is on PATH.",
        ),
        check_binary(
            "scrcpy",
            scrcpy_path.unwrap_or("scrcpy"),
            &["--version"],
            "Install scrcpy for low-latency live Android screen mirroring.",
        ),
        check_binary(
            "Appium",
            "appium",
            &["--version"],
            "Optional: Install Appium + UiAutomator2 driver for extended native automation.",
        ),
    ]
}
