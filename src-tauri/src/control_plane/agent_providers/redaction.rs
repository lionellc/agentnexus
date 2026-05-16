use serde_json::{Map, Value};

const MASK: &str = "••••••••";
const SENSITIVE_KEYS: &[&str] = &[
    "api_key",
    "apikey",
    "token",
    "secret",
    "password",
    "authorization",
    "cookie",
    "client_secret",
    "access_key",
    "session",
];

pub(super) fn secret_hint(secret: &str) -> String {
    let trimmed = secret.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let suffix: String = trimmed
        .chars()
        .rev()
        .take(4)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    format!("••••{suffix}")
}

pub(super) fn redact_json(value: &Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut redacted = Map::new();
            for (key, value) in map {
                if is_sensitive_key(key) {
                    redacted.insert(key.clone(), Value::String(MASK.to_string()));
                } else {
                    redacted.insert(key.clone(), redact_json(value));
                }
            }
            Value::Object(redacted)
        }
        Value::Array(items) => Value::Array(items.iter().map(redact_json).collect()),
        Value::String(text) => Value::String(redact_text(text)),
        _ => value.clone(),
    }
}

pub(super) fn redact_text(text: &str) -> String {
    let mut output = text.to_string();
    for marker in [
        "Bearer ",
        "bearer ",
        "OPENAI_API_KEY=",
        "ANTHROPIC_API_KEY=",
    ] {
        output = redact_after_marker(&output, marker);
    }
    redact_url_query_tokens(&output)
}

fn redact_after_marker(text: &str, marker: &str) -> String {
    let mut output = String::new();
    let mut rest = text;
    while let Some(index) = rest.find(marker) {
        let (before, after_before) = rest.split_at(index);
        output.push_str(before);
        output.push_str(marker);
        let secret_start = marker.len();
        let after_marker = &after_before[secret_start..];
        let secret_end = after_marker
            .find(|ch: char| ch.is_whitespace() || ch == '"' || ch == '\'' || ch == '&')
            .unwrap_or(after_marker.len());
        output.push_str(MASK);
        rest = &after_marker[secret_end..];
    }
    output.push_str(rest);
    output
}

fn redact_url_query_tokens(text: &str) -> String {
    let mut output = text.to_string();
    for key in SENSITIVE_KEYS {
        for prefix in [format!("{key}="), format!("{}=", key.to_ascii_uppercase())] {
            output = redact_query_value(&output, &prefix);
        }
    }
    output
}

fn redact_query_value(text: &str, prefix: &str) -> String {
    let mut output = String::new();
    let mut rest = text;
    while let Some(index) = rest.find(prefix) {
        let (before, after_before) = rest.split_at(index);
        output.push_str(before);
        output.push_str(prefix);
        let after_prefix = &after_before[prefix.len()..];
        let value_end = after_prefix
            .find(|ch: char| ch == '&' || ch.is_whitespace() || ch == '"' || ch == '\'')
            .unwrap_or(after_prefix.len());
        output.push_str(MASK);
        rest = &after_prefix[value_end..];
    }
    output.push_str(rest);
    output
}

fn is_sensitive_key(key: &str) -> bool {
    let normalized = key.to_ascii_lowercase().replace('-', "_");
    SENSITIVE_KEYS
        .iter()
        .any(|needle| normalized.contains(needle))
}
