use regex::Regex;
use shared_types::UiNode;
use std::sync::OnceLock;

const REDACTED_MARKER: &str = "[REDACTED]";

fn sensitive_key_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)(password|passwd|secret|token|api[_-]?key|auth|bearer|cookie|session[_-]?id|cvv|pin|ssn|credit[_-]?card|card[_-]?number)")
            .expect("valid regex")
    })
}

fn secret_value_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)(bearer\s+[a-z0-9\-_\.=]+|sk-[a-z0-9]{16,}|ghp_[a-z0-9]{20,}|eyJ[a-zA-Z0-9_-]{10,}\.[a-zA-Z0-9_-]{10,})")
            .expect("valid regex")
    })
}

pub fn is_sensitive_field(input_type: Option<&str>, name: &str, locator: Option<&str>) -> bool {
    if let Some(it) = input_type {
        if it.eq_ignore_ascii_case("password") {
            return true;
        }
    }
    let re = sensitive_key_re();
    if re.is_match(name) {
        return true;
    }
    if let Some(loc) = locator {
        if re.is_match(loc) {
            return true;
        }
    }
    false
}

pub fn redact_text(input: &str) -> (String, bool) {
    let re = secret_value_re();
    if re.is_match(input) {
        (re.replace_all(input, REDACTED_MARKER).into_owned(), true)
    } else {
        (input.to_string(), false)
    }
}

pub fn sanitize_node(node: &mut UiNode) {
    let sensitive = is_sensitive_field(
        node.input_type.as_deref(),
        &node.name,
        node.locator.as_deref(),
    ) || node
        .attributes
        .get("password")
        .map(|v| v == "true")
        .unwrap_or(false);

    if sensitive && node.value.is_some() {
        node.value = Some(REDACTED_MARKER.to_string());
        node.redacted = true;
    } else if let Some(ref val) = node.value {
        let (clean, changed) = redact_text(val);
        if changed {
            node.value = Some(clean);
            node.redacted = true;
        }
    }

    let keys_to_redact: Vec<String> = node
        .attributes
        .iter()
        .filter(|(k, v)| sensitive_key_re().is_match(k) || secret_value_re().is_match(v))
        .map(|(k, _)| k.clone())
        .collect();

    for key in keys_to_redact {
        node.attributes.insert(key, REDACTED_MARKER.to_string());
        node.redacted = true;
    }
}
