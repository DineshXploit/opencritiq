use shared_types::{DependencyStatus, OcResult, OpenCritiqError};
use std::path::PathBuf;
use std::process::Stdio;
use tokio::process::{Child, Command};
use uuid::Uuid;

pub fn find_chromium(explicit: Option<&str>) -> Option<PathBuf> {
    if let Some(p) = explicit {
        let pb = PathBuf::from(p);
        if pb.exists() {
            return Some(pb);
        }
    }
    let candidates = [
        "chromium",
        "chromium-browser",
        "google-chrome",
        "google-chrome-stable",
        "/usr/bin/chromium",
        "/usr/bin/google-chrome",
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
        r"C:\Program Files\Google\Chrome\Application\chrome.exe",
        r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
    ];
    for c in candidates {
        let pb = PathBuf::from(c);
        if pb.is_absolute() && pb.exists() {
            return Some(pb);
        }
        if let Ok(output) = std::process::Command::new("which").arg(c).output() {
            if output.status.success() {
                let s = String::from_utf8_lossy(&output.stdout).trim().to_string();
                if !s.is_empty() {
                    return Some(PathBuf::from(s));
                }
            }
        }
    }
    None
}

pub fn check_chromium_status(explicit: Option<&str>) -> DependencyStatus {
    match find_chromium(explicit) {
        Some(path) => {
            let version = std::process::Command::new(&path)
                .arg("--version")
                .output()
                .ok()
                .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());
            DependencyStatus {
                name: "Chromium / Chrome".into(),
                installed: true,
                version,
                path: Some(path.display().to_string()),
                guidance: None,
            }
        }
        None => DependencyStatus {
            name: "Chromium / Chrome".into(),
            installed: false,
            version: None,
            path: None,
            guidance: Some(
                "Install Chromium or Google Chrome, or set chromiumPath in Settings.".into(),
            ),
        },
    }
}

pub struct LaunchedBrowser {
    pub child: Child,
    pub debug_port: u16,
    pub user_data_dir: PathBuf,
}

impl LaunchedBrowser {
    pub async fn launch(
        explicit_path: Option<&str>,
        debug_port: u16,
        headless: bool,
        initial_url: Option<&str>,
    ) -> OcResult<Self> {
        let bin = find_chromium(explicit_path).ok_or_else(|| {
            OpenCritiqError::DependencyMissing("Chromium/Chrome executable not found".into())
        })?;
        let user_data_dir =
            std::env::temp_dir().join(format!("opencritiq-chrome-{}", Uuid::new_v4().simple()));
        std::fs::create_dir_all(&user_data_dir).map_err(|e| {
            OpenCritiqError::Internal(format!("Failed to create profile dir: {}", e))
        })?;

        let mut cmd = Command::new(bin);
        cmd.arg(format!("--remote-debugging-port={}", debug_port))
            .arg(format!("--user-data-dir={}", user_data_dir.display()))
            .arg("--no-first-run")
            .arg("--no-default-browser-check")
            .arg("--disable-background-networking")
            .arg("--disable-sync")
            .arg("--disable-dev-shm-usage")
            .arg("--disable-renderer-backgrounding")
            .arg("--disable-background-timer-throttling")
            .arg("--window-size=1280,800")
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if headless {
            cmd.arg("--headless=new");
        }
        cmd.arg(initial_url.unwrap_or("about:blank"));

        let child = cmd
            .spawn()
            .map_err(|e| OpenCritiqError::Adapter(format!("Failed to spawn Chromium: {}", e)))?;

        Ok(Self {
            child,
            debug_port,
            user_data_dir,
        })
    }

    pub async fn discover_page_ws_url(&self) -> OcResult<String> {
        discover_page_ws_url(self.debug_port).await
    }

    pub async fn shutdown(mut self) {
        let _ = self.child.kill().await;
        let _ = std::fs::remove_dir_all(&self.user_data_dir);
    }
}

/// Polls a local Chromium debug port until a page target exposes its CDP WebSocket URL.
pub async fn discover_page_ws_url(debug_port: u16) -> OcResult<String> {
    let url = format!("http://127.0.0.1:{}/json/list", debug_port);
    let client = reqwest::Client::new();
    for _ in 0..30 {
        if let Ok(resp) = client.get(&url).send().await {
            if let Ok(targets) = resp.json::<Vec<serde_json::Value>>().await {
                if let Some(ws) = targets
                    .iter()
                    .find(|t| t.get("type").and_then(|v| v.as_str()) == Some("page"))
                    .and_then(|t| t.get("webSocketDebuggerUrl").and_then(|v| v.as_str()))
                {
                    return Ok(ws.to_string());
                }
            }
        }
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    }
    Err(OpenCritiqError::Timeout(
        "Timed out waiting for Chromium CDP endpoint".into(),
    ))
}

/// Binds to 127.0.0.1:0 to reserve a free local TCP port for isolated Chromium sessions.
pub fn allocate_ephemeral_port() -> OcResult<u16> {
    let listener = std::net::TcpListener::bind("127.0.0.1:0")
        .map_err(|e| OpenCritiqError::Internal(format!("Failed to allocate CDP port: {}", e)))?;
    let port = listener
        .local_addr()
        .map_err(|e| OpenCritiqError::Internal(format!("Failed to read CDP port: {}", e)))?
        .port();
    Ok(port)
}
