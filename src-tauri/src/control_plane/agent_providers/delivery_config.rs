use std::{collections::BTreeMap, fs, path::Path};

use serde_json::{json, Map, Value};

use super::*;

pub(super) fn write_provider_config(
    root_dir: &Path,
    target_path: &Path,
    provider: &AgentProviderRecord,
    secret: &str,
) -> Result<(), AppError> {
    match provider.agent_preset_id.as_str() {
        "codex" => write_codex_config(root_dir, provider, secret),
        "claude" => write_claude_config(root_dir, provider, secret),
        "gemini" => write_gemini_config(root_dir, provider, secret),
        "opencode" => write_opencode_config(root_dir, provider, secret),
        "openclaw" => write_openclaw_config(root_dir, provider, secret),
        _ => write_managed_provider_config(target_path, provider, secret),
    }
}

fn write_codex_config(
    root_dir: &Path,
    provider: &AgentProviderRecord,
    secret: &str,
) -> Result<(), AppError> {
    let auth_path = root_dir.join("auth.json");
    let mut auth = read_json_object(&auth_path)?;
    auth.insert("auth_mode".to_string(), json!("apikey"));
    auth.insert("OPENAI_API_KEY".to_string(), json!(secret));
    write_json_with_backup(&auth_path, Value::Object(auth))?;

    let config_path = root_dir.join("config.toml");
    let existing_config = if config_path.exists() {
        fs::read_to_string(&config_path)?
    } else {
        String::new()
    };
    let config = merge_codex_config(&existing_config, provider);
    write_text_with_backup(&config_path, &config)
}

fn merge_codex_config(existing: &str, provider: &AgentProviderRecord) -> String {
    let mut lines = existing.lines().map(str::to_string).collect::<Vec<_>>();
    upsert_top_level_toml_assignment(&mut lines, "model", &toml_string(&provider.model));
    upsert_top_level_toml_assignment(&mut lines, "model_provider", "\"agentnexus\"");
    ensure_blank_before_first_section(&mut lines);

    let section = "model_providers.agentnexus";
    upsert_toml_section_assignment(&mut lines, section, "name", &toml_string(&provider.name));
    upsert_toml_section_assignment(
        &mut lines,
        section,
        "base_url",
        &toml_string(&provider.base_url),
    );
    upsert_toml_section_assignment(&mut lines, section, "wire_api", "\"responses\"");
    remove_toml_section_assignment(&mut lines, section, "env_key");

    finalize_toml_lines(lines)
}

fn upsert_top_level_toml_assignment(lines: &mut Vec<String>, key: &str, value: &str) {
    let top_level_end = first_toml_section_index(lines);
    if let Some(index) =
        (0..top_level_end).find(|&index| toml_assignment_key(&lines[index]) == Some(key))
    {
        lines[index] = format!("{key} = {value}");
        return;
    }

    let mut insert_index = top_level_end;
    while insert_index > 0 && lines[insert_index - 1].trim().is_empty() {
        insert_index -= 1;
    }
    lines.insert(insert_index, format!("{key} = {value}"));
}

fn upsert_toml_section_assignment(lines: &mut Vec<String>, section: &str, key: &str, value: &str) {
    let (body_start, body_end) = match find_toml_section_range(lines, section) {
        Some(range) => range,
        None => {
            if lines.last().is_some_and(|line| !line.trim().is_empty()) {
                lines.push(String::new());
            }
            lines.push(format!("[{section}]"));
            lines.push(format!("{key} = {value}"));
            return;
        }
    };

    if let Some(index) =
        (body_start..body_end).find(|&index| toml_assignment_key(&lines[index]) == Some(key))
    {
        lines[index] = format!("{key} = {value}");
        return;
    }

    let mut insert_index = body_end;
    while insert_index > body_start && lines[insert_index - 1].trim().is_empty() {
        insert_index -= 1;
    }
    lines.insert(insert_index, format!("{key} = {value}"));
}

fn remove_toml_section_assignment(lines: &mut Vec<String>, section: &str, key: &str) {
    let Some((body_start, mut body_end)) = find_toml_section_range(lines, section) else {
        return;
    };

    let mut index = body_start;
    while index < body_end {
        if toml_assignment_key(&lines[index]) == Some(key) {
            lines.remove(index);
            body_end -= 1;
        } else {
            index += 1;
        }
    }
}

fn first_toml_section_index(lines: &[String]) -> usize {
    lines
        .iter()
        .position(|line| line.trim_start().starts_with('['))
        .unwrap_or(lines.len())
}

fn find_toml_section_range(lines: &[String], section: &str) -> Option<(usize, usize)> {
    let mut body_start = None;
    for (index, line) in lines.iter().enumerate() {
        if body_start.is_some() && is_toml_section_header(line) {
            return Some((body_start.expect("body start"), index));
        }

        let Some(name) = toml_section_name(line) else {
            continue;
        };

        if name == section {
            body_start = Some(index + 1);
        }
    }

    body_start.map(|start| (start, lines.len()))
}

fn is_toml_section_header(line: &str) -> bool {
    line.trim_start().starts_with('[')
}

fn toml_section_name(line: &str) -> Option<&str> {
    let trimmed = line.trim();
    if !trimmed.starts_with('[') || trimmed.starts_with("[[") {
        return None;
    }
    let end = trimmed.find(']')?;
    Some(trimmed[1..end].trim())
}

fn toml_assignment_key(line: &str) -> Option<&str> {
    let trimmed = line.trim_start();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return None;
    }
    trimmed.split_once('=').map(|(key, _)| key.trim())
}

fn ensure_blank_before_first_section(lines: &mut Vec<String>) {
    let section_index = first_toml_section_index(lines);
    if section_index == 0 || section_index >= lines.len() {
        return;
    }
    if !lines[section_index - 1].trim().is_empty() {
        lines.insert(section_index, String::new());
    }
}

fn finalize_toml_lines(lines: Vec<String>) -> String {
    let mut text = lines.join("\n");
    if !text.ends_with('\n') {
        text.push('\n');
    }
    text
}

fn write_claude_config(
    root_dir: &Path,
    provider: &AgentProviderRecord,
    secret: &str,
) -> Result<(), AppError> {
    let path = root_dir.join("settings.json");
    let mut settings = read_json_object(&path)?;
    let env = settings
        .entry("env".to_string())
        .or_insert_with(|| Value::Object(Map::new()));
    if !env.is_object() {
        *env = Value::Object(Map::new());
    }
    let env_map = env.as_object_mut().expect("env object");
    env_map.insert("ANTHROPIC_API_KEY".to_string(), json!(secret));
    env_map.insert("ANTHROPIC_BASE_URL".to_string(), json!(provider.base_url));
    env_map.insert("ANTHROPIC_MODEL".to_string(), json!(provider.model));
    write_json_with_backup(&path, Value::Object(settings))
}

fn write_gemini_config(
    root_dir: &Path,
    provider: &AgentProviderRecord,
    secret: &str,
) -> Result<(), AppError> {
    let path = root_dir.join(".env");
    let mut env = read_env_map(&path)?;
    env.insert("GEMINI_API_KEY".to_string(), secret.to_string());
    env.insert(
        "GOOGLE_GEMINI_BASE_URL".to_string(),
        provider.base_url.clone(),
    );
    env.insert("GEMINI_MODEL".to_string(), provider.model.clone());
    let text = env
        .into_iter()
        .map(|(key, value)| format!("{key}={}", shell_env_value(&value)))
        .collect::<Vec<_>>()
        .join("\n")
        + "\n";
    write_text_with_backup(&path, &text)
}

fn write_opencode_config(
    root_dir: &Path,
    provider: &AgentProviderRecord,
    secret: &str,
) -> Result<(), AppError> {
    let path = root_dir.join("opencode.json");
    let mut config = read_json_object(&path)?;
    let provider_map = object_entry(&mut config, "provider");
    let mut models = Map::new();
    models.insert(provider.model.clone(), Value::Object(Map::new()));
    provider_map.insert(
        "agentnexus".to_string(),
        json!({
            "npm": "@ai-sdk/openai-compatible",
            "options": {
                "baseURL": provider.base_url,
                "apiKey": secret
            },
            "models": models
        }),
    );
    config.insert(
        "model".to_string(),
        json!(format!("agentnexus/{}", provider.model)),
    );
    write_json_with_backup(&path, Value::Object(config))
}

fn write_openclaw_config(
    root_dir: &Path,
    provider: &AgentProviderRecord,
    secret: &str,
) -> Result<(), AppError> {
    let path = root_dir.join("openclaw.json");
    let mut config = read_json_object(&path)?;
    let models = object_entry(&mut config, "models");
    models.insert("mode".to_string(), json!("merge"));
    let providers = object_entry(models, "providers");
    providers.insert(
        "agentnexus".to_string(),
        json!({
            "type": "openai",
            "name": provider.name,
            "baseUrl": provider.base_url,
            "apiKey": secret,
            "models": [provider.model]
        }),
    );
    write_json_with_backup(&path, Value::Object(config))
}

fn write_managed_provider_config(
    path: &Path,
    provider: &AgentProviderRecord,
    secret: &str,
) -> Result<(), AppError> {
    let value = json!({
        "managedBy": "AgentNexus",
        "agentPresetId": provider.agent_preset_id,
        "providerId": provider.id,
        "providerName": provider.name,
        "protocol": provider.protocol,
        "baseUrl": provider.base_url,
        "isFullUrl": provider.is_full_url,
        "model": provider.model,
        "apiKey": secret,
        "updatedAt": now_rfc3339(),
    });
    write_json_with_backup(path, value)
}

fn read_json_object(path: &Path) -> Result<Map<String, Value>, AppError> {
    if !path.exists() {
        return Ok(Map::new());
    }
    let text = fs::read_to_string(path)?;
    if text.trim().is_empty() {
        return Ok(Map::new());
    }
    match serde_json::from_str::<Value>(&text) {
        Ok(Value::Object(map)) => Ok(map),
        Ok(_) => Err(AppError::invalid_argument(format!(
            "{} 不是 JSON object，不能安全合并",
            path.to_string_lossy()
        ))),
        Err(err) => Err(AppError::invalid_argument(format!(
            "{} JSON 解析失败: {err}",
            path.to_string_lossy()
        ))),
    }
}

fn object_entry<'a>(map: &'a mut Map<String, Value>, key: &str) -> &'a mut Map<String, Value> {
    let value = map
        .entry(key.to_string())
        .or_insert_with(|| Value::Object(Map::new()));
    if !value.is_object() {
        *value = Value::Object(Map::new());
    }
    value.as_object_mut().expect("object entry")
}

fn read_env_map(path: &Path) -> Result<BTreeMap<String, String>, AppError> {
    let mut env = BTreeMap::new();
    if !path.exists() {
        return Ok(env);
    }
    let text = fs::read_to_string(path)?;
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((key, value)) = trimmed.split_once('=') else {
            continue;
        };
        env.insert(
            key.trim().to_string(),
            trim_env_value(value.trim()).to_string(),
        );
    }
    Ok(env)
}

fn trim_env_value(value: &str) -> &str {
    value
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .or_else(|| {
            value
                .strip_prefix('\'')
                .and_then(|value| value.strip_suffix('\''))
        })
        .unwrap_or(value)
}

fn shell_env_value(value: &str) -> String {
    if value
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '.' | ':' | '/'))
    {
        return value.to_string();
    }
    format!("\"{}\"", value.replace('\\', "\\\\").replace('"', "\\\""))
}

fn write_json_with_backup(path: &Path, value: Value) -> Result<(), AppError> {
    let text = serde_json::to_string_pretty(&value)
        .map_err(|err| AppError::internal(format!("JSON 序列化失败: {err}")))?;
    write_text_with_backup(path, &(text + "\n"))
}

fn write_text_with_backup(path: &Path, text: &str) -> Result<(), AppError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    backup_existing(path)?;
    fs::write(path, text)?;
    Ok(())
}

fn backup_existing(path: &Path) -> Result<(), AppError> {
    if !path.exists() {
        return Ok(());
    }
    let backup_path = path.with_extension(format!("agentnexus.bak.{}", now_rfc3339_for_filename()));
    fs::copy(path, backup_path)?;
    Ok(())
}

fn now_rfc3339_for_filename() -> String {
    now_rfc3339()
        .replace(':', "-")
        .replace('.', "-")
        .replace('+', "-")
}

fn toml_string(value: &str) -> String {
    format!(
        "\"{}\"",
        value
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
    )
}
