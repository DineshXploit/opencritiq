use shared_types::{OcResult, OpenCritiqError};
use std::process::Stdio;
use tokio::process::{Child, Command};

pub struct ScrcpySession {
    child: Child,
}

impl ScrcpySession {
    pub fn start(scrcpy_path: Option<&str>, serial: &str) -> OcResult<Self> {
        let bin = scrcpy_path.unwrap_or("scrcpy");
        let child = Command::new(bin)
            .args(["-s", serial, "--no-audio", "--max-size", "1080"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| {
                OpenCritiqError::DependencyMissing(format!(
                    "Failed to start scrcpy ({}): {}",
                    bin, e
                ))
            })?;
        Ok(Self { child })
    }

    pub async fn stop(mut self) {
        let _ = self.child.kill().await;
    }
}
