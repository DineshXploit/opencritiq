use chrono::Utc;
use inspector::sanitize_node;
use quick_xml::events::Event;
use quick_xml::Reader;
use regex::Regex;
use shared_types::{
    Bounds, ElementState, NodeSource, OcResult, OpenCritiqError, Platform, UiNode, UiTreeSnapshot,
};
use std::collections::BTreeMap;
use std::sync::OnceLock;

fn bounds_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\[(\d+),(\d+)\]\[(\d+),(\d+)\]").expect("valid regex"))
}

pub fn parse_android_bounds(raw: &str) -> Bounds {
    if let Some(caps) = bounds_re().captures(raw) {
        let x1 = caps[1].parse::<f64>().unwrap_or(0.0);
        let y1 = caps[2].parse::<f64>().unwrap_or(0.0);
        let x2 = caps[3].parse::<f64>().unwrap_or(0.0);
        let y2 = caps[4].parse::<f64>().unwrap_or(0.0);
        return Bounds {
            x: x1,
            y: y1,
            width: (x2 - x1).max(0.0),
            height: (y2 - y1).max(0.0),
        };
    }
    Bounds {
        x: 0.0,
        y: 0.0,
        width: 0.0,
        height: 0.0,
    }
}

pub fn parse_uiautomator_xml(
    xml: &str,
    session_id: &str,
    snapshot_id: u64,
    viewport_width: f64,
    viewport_height: f64,
) -> OcResult<UiTreeSnapshot> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut nodes: Vec<UiNode> = Vec::new();
    let mut stack: Vec<usize> = Vec::new();
    let mut buf = Vec::new();
    let mut seq = 1usize;
    let mut custom_rendered_detected = false;

    loop {
        let (event, is_empty) = match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => (Some(e), false),
            Ok(Event::Empty(e)) => (Some(e), true),
            Ok(Event::End(ref e)) => {
                if e.name().as_ref() == b"node" {
                    stack.pop();
                }
                buf.clear();
                continue;
            }
            Ok(Event::Eof) => break,
            Err(e) => {
                return Err(OpenCritiqError::Adapter(format!(
                    "Failed to parse Android UI hierarchy XML: {}",
                    e
                )));
            }
            _ => {
                buf.clear();
                continue;
            }
        };

        if let Some(e) = event {
            if e.name().as_ref() == b"node" {
                let mut attrs: BTreeMap<String, String> = BTreeMap::new();
                for a in e.attributes().flatten() {
                    let k = String::from_utf8_lossy(a.key.as_ref()).into_owned();
                    let v = a
                        .unescape_value()
                        .map(|c| c.into_owned())
                        .unwrap_or_else(|_| String::from_utf8_lossy(&a.value).into_owned());
                    attrs.insert(k, v);
                }

                let id = format!("and_{:04}", seq);
                seq += 1;

                let class_name = attrs
                    .get("class")
                    .cloned()
                    .unwrap_or_else(|| "android.view.View".into());
                let text = attrs.get("text").cloned().unwrap_or_default();
                let content_desc = attrs.get("content-desc").cloned().unwrap_or_default();
                let resource_id = attrs.get("resource-id").cloned().filter(|s| !s.is_empty());
                let bounds = attrs
                    .get("bounds")
                    .map(|b| parse_android_bounds(b))
                    .unwrap_or(Bounds {
                        x: 0.0,
                        y: 0.0,
                        width: 0.0,
                        height: 0.0,
                    });
                let is_custom = class_name.contains("SurfaceView")
                    || class_name.contains("GLSurfaceView")
                    || class_name.contains("WebView")
                    || class_name.contains("TextureView");
                if is_custom {
                    custom_rendered_detected = true;
                }

                let role = infer_android_role(&class_name);
                let parent_id = stack.last().map(|&idx| nodes[idx].id.clone());
                let name = if !content_desc.is_empty() {
                    content_desc.clone()
                } else if !text.is_empty() {
                    text.clone()
                } else {
                    resource_id.clone().unwrap_or_else(|| role.clone())
                };

                let mut node = UiNode {
                    id: id.clone(),
                    platform: Platform::Android,
                    node_type: role.clone(),
                    role,
                    name,
                    text: text.clone(),
                    parent_id,
                    children: Vec::new(),
                    bounds,
                    state: ElementState {
                        visible: bounds.is_valid(),
                        enabled: attrs.get("enabled").map(|v| v == "true").unwrap_or(true),
                        clickable: attrs.get("clickable").map(|v| v == "true").unwrap_or(false),
                        focusable: attrs.get("focusable").map(|v| v == "true").unwrap_or(false),
                        focused: attrs.get("focused").map(|v| v == "true").unwrap_or(false),
                        scrollable: attrs
                            .get("scrollable")
                            .map(|v| v == "true")
                            .unwrap_or(false),
                        selected: attrs.get("selected").map(|v| v == "true").unwrap_or(false),
                        checked: attrs.get("checked").map(|v| v == "true").unwrap_or(false),
                        obscured: false,
                    },
                    locator: resource_id,
                    native_class: Some(class_name),
                    description: if content_desc.is_empty() {
                        None
                    } else {
                        Some(content_desc)
                    },
                    input_type: if attrs.get("password").map(|v| v == "true").unwrap_or(false) {
                        Some("password".into())
                    } else {
                        None
                    },
                    value: if text.is_empty() { None } else { Some(text) },
                    redacted: false,
                    source: NodeSource::AndroidAccessibility,
                    confidence: 1.0,
                    styles: BTreeMap::new(),
                    attributes: attrs,
                    version: 1,
                    custom_rendered: is_custom,
                };
                sanitize_node(&mut node);

                let node_idx = nodes.len();
                if let Some(&parent_idx) = stack.last() {
                    nodes[parent_idx].children.push(id);
                }
                nodes.push(node);
                if !is_empty {
                    stack.push(node_idx);
                }
            }
        }
        buf.clear();
    }

    Ok(UiTreeSnapshot {
        session_id: session_id.to_string(),
        platform: Platform::Android,
        root_id: nodes.first().map(|n| n.id.clone()),
        nodes,
        viewport_width,
        viewport_height,
        url_or_activity: None,
        loading: false,
        accessibility_warning: if custom_rendered_detected {
            Some("Detected SurfaceView/GLSurfaceView/WebView; native accessibility hierarchy may be incomplete.".into())
        } else {
            None
        },
        captured_at: Utc::now().to_rfc3339(),
        snapshot_id,
    })
}

fn infer_android_role(class_name: &str) -> String {
    let short = class_name.rsplit('.').next().unwrap_or(class_name);
    match short {
        "Button" | "ImageButton" => "button",
        "TextView" => "text",
        "EditText" => "textbox",
        "CheckBox" => "checkbox",
        "Switch" => "switch",
        "ImageView" => "image",
        "RecyclerView" | "ListView" | "ScrollView" => "list",
        "WebView" => "webview",
        "SurfaceView" | "GLSurfaceView" | "TextureView" => "canvas",
        other => return other.to_lowercase(),
    }
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_nested_and_spaced_self_closing_xml() {
        let xml = r#"<hierarchy rotation="0">
            <node index="0" text="" resource-id="com.app:id/root" class="android.widget.FrameLayout" bounds="[0,0][1080,2400]" enabled="true" clickable="false">
                <node index="0" text="secret123" resource-id="com.app:id/password" class="android.widget.EditText" password="true" bounds="[80,400][1000,520]" enabled="true" clickable="true" />
                <node index="1" text="Log &amp; Sign In" resource-id="com.app:id/login" class="android.widget.Button" bounds="[80,600][1000,720]" enabled="true" clickable="true" />
            </node>
        </hierarchy>"#;
        let snap = parse_uiautomator_xml(xml, "s1", 1, 1080.0, 2400.0).unwrap();
        assert_eq!(snap.nodes.len(), 3);
        assert_eq!(snap.nodes[0].children.len(), 2);
        let pwd = snap
            .nodes
            .iter()
            .find(|n| n.locator.as_deref() == Some("com.app:id/password"))
            .unwrap();
        assert_eq!(pwd.value.as_deref(), Some("[REDACTED]"));
        assert!(pwd.redacted);
        let btn = snap.nodes.iter().find(|n| n.role == "button").unwrap();
        assert_eq!(btn.text, "Log & Sign In");
        assert_eq!(btn.parent_id.as_deref(), Some("and_0001"));
    }
}
