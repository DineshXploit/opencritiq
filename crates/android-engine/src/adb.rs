use shared_types::{DeviceInfo, OcResult, OpenCritiqError};
use tokio::process::Command;

#[derive(Clone)]
pub struct AdbClient {
    bin: String,
}

impl Default for AdbClient {
    fn default() -> Self {
        Self::new(None)
    }
}

fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

fn validate_serial(serial: &str) -> OcResult<()> {
    if serial.is_empty()
        || !serial
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | ':' | '-' | '_'))
    {
        return Err(OpenCritiqError::Validation(format!(
            "Invalid ADB device serial: {}",
            serial
        )));
    }
    Ok(())
}

impl AdbClient {
    pub fn new(custom_path: Option<String>) -> Self {
        Self {
            bin: custom_path.unwrap_or_else(|| "adb".into()),
        }
    }

    async fn run(&self, args: &[&str]) -> OcResult<Vec<u8>> {
        let out = Command::new(&self.bin)
            .args(args)
            .output()
            .await
            .map_err(|e| {
                OpenCritiqError::DependencyMissing(format!(
                    "Failed to execute '{}': {}. Is ADB installed?",
                    self.bin, e
                ))
            })?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            return Err(OpenCritiqError::Adapter(format!(
                "adb {:?} failed: {}",
                args,
                stderr.trim()
            )));
        }
        Ok(out.stdout)
    }

    pub async fn list_devices(&self) -> OcResult<Vec<DeviceInfo>> {
        let stdout = self.run(&["devices", "-l"]).await?;
        let text = String::from_utf8_lossy(&stdout);
        let mut devices = Vec::new();
        let mut in_list = false;
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('*') {
                continue;
            }
            if line.starts_with("List of devices") {
                in_list = true;
                continue;
            }
            if !in_list {
                continue;
            }
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() < 2 {
                continue;
            }
            let serial = parts[0].to_string();
            let state = parts[1].to_string();
            let model = parts
                .iter()
                .find_map(|p| p.strip_prefix("model:"))
                .map(|s| s.replace('_', " "));
            let is_emulator = serial.starts_with("emulator-");
            devices.push(DeviceInfo {
                serial,
                state,
                model,
                manufacturer: None,
                android_version: None,
                sdk_level: None,
                screen_width: None,
                screen_height: None,
                is_emulator,
                current_package: None,
                current_activity: None,
            });
        }
        Ok(devices)
    }

    pub async fn get_device_info(&self, serial: &str) -> OcResult<DeviceInfo> {
        validate_serial(serial)?;
        let model = self
            .shell_trim(serial, &["getprop", "ro.product.model"])
            .await
            .ok();
        let manufacturer = self
            .shell_trim(serial, &["getprop", "ro.product.manufacturer"])
            .await
            .ok();
        let android_version = self
            .shell_trim(serial, &["getprop", "ro.build.version.release"])
            .await
            .ok();
        let sdk_level = self
            .shell_trim(serial, &["getprop", "ro.build.version.sdk"])
            .await
            .ok()
            .and_then(|s| s.parse::<u32>().ok());
        let (screen_width, screen_height) = self
            .shell_trim(serial, &["wm", "size"])
            .await
            .ok()
            .and_then(|s| parse_wm_size(&s))
            .unwrap_or((1080, 2400));

        Ok(DeviceInfo {
            serial: serial.into(),
            state: "device".into(),
            model,
            manufacturer,
            android_version,
            sdk_level,
            screen_width: Some(screen_width),
            screen_height: Some(screen_height),
            is_emulator: serial.starts_with("emulator-"),
            current_package: None,
            current_activity: None,
        })
    }

    pub async fn shell_trim(&self, serial: &str, shell_args: &[&str]) -> OcResult<String> {
        validate_serial(serial)?;
        let mut args = vec!["-s", serial, "shell"];
        args.extend_from_slice(shell_args);
        let out = self.run(&args).await?;
        Ok(String::from_utf8_lossy(&out).trim().to_string())
    }

    pub async fn dump_ui_xml(&self, serial: &str) -> OcResult<String> {
        validate_serial(serial)?;
        let _ = self
            .shell_trim(
                serial,
                &["uiautomator", "dump", "/sdcard/opencritiq_ui.xml"],
            )
            .await?;
        let out = self
            .run(&["-s", serial, "shell", "cat", "/sdcard/opencritiq_ui.xml"])
            .await?;
        Ok(String::from_utf8_lossy(&out).into_owned())
    }

    pub async fn screencap_png(&self, serial: &str) -> OcResult<Vec<u8>> {
        validate_serial(serial)?;
        self.run(&["-s", serial, "exec-out", "screencap", "-p"])
            .await
    }

    pub async fn tap(&self, serial: &str, x: f64, y: f64) -> OcResult<()> {
        let xs = format!("{}", x.round() as i64);
        let ys = format!("{}", y.round() as i64);
        let _ = self.shell_trim(serial, &["input", "tap", &xs, &ys]).await?;
        Ok(())
    }

    pub async fn swipe(
        &self,
        serial: &str,
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        duration_ms: u64,
    ) -> OcResult<()> {
        let sx1 = format!("{}", x1.round() as i64);
        let sy1 = format!("{}", y1.round() as i64);
        let sx2 = format!("{}", x2.round() as i64);
        let sy2 = format!("{}", y2.round() as i64);
        let sdur = format!("{}", duration_ms);
        let _ = self
            .shell_trim(serial, &["input", "swipe", &sx1, &sy1, &sx2, &sy2, &sdur])
            .await?;
        Ok(())
    }

    pub async fn input_text(&self, serial: &str, text: &str) -> OcResult<()> {
        // Strictly single-quote so remote /system/bin/sh cannot interpret metacharacters.
        let encoded = text.replace(' ', "%s");
        let quoted = shell_quote(&encoded);
        let _ = self.shell_trim(serial, &["input", "text", &quoted]).await?;
        Ok(())
    }

    pub async fn keyevent(&self, serial: &str, keycode: &str) -> OcResult<()> {
        if keycode.is_empty()
            || !keycode
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_')
        {
            return Err(OpenCritiqError::Validation(format!(
                "Invalid Android keycode: {}",
                keycode
            )));
        }
        let _ = self
            .shell_trim(serial, &["input", "keyevent", keycode])
            .await?;
        Ok(())
    }

    pub async fn launch_package(&self, serial: &str, package: &str) -> OcResult<()> {
        let valid = !package.is_empty()
            && package.len() <= 255
            && package.contains('.')
            && !package.starts_with('.')
            && !package.ends_with('.')
            && package
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_');
        if !valid {
            return Err(OpenCritiqError::Validation(format!(
                "Invalid Android package name: {}",
                package
            )));
        }
        let _ = self
            .shell_trim(
                serial,
                &[
                    "monkey",
                    "-p",
                    package,
                    "-c",
                    "android.intent.category.LAUNCHER",
                    "1",
                ],
            )
            .await?;
        Ok(())
    }
}

fn parse_wm_size(output: &str) -> Option<(u32, u32)> {
    let part = output.split(':').last()?.trim();
    let mut dims = part.split('x');
    let w = dims.next()?.trim().parse::<u32>().ok()?;
    let h = dims.next()?.trim().parse::<u32>().ok()?;
    Some((w, h))
}
