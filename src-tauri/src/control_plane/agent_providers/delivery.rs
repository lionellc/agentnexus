use std::{fs, path::PathBuf};

use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};

use super::*;
use crate::{control_plane::agent_presets::default_agent_root_dir, domain::models::APP_SCOPE_ID};

pub(super) struct DeliveryTargetPreview {
    pub target_summary: String,
    pub diff: Value,
}

pub(super) struct DeliveryApplyOutcome {
    pub target_summary: String,
    pub target_path: String,
    pub mode: String,
}

struct DeliveryTarget {
    root_dir: PathBuf,
    target_path: PathBuf,
    mode: &'static str,
}

pub(super) fn preview_target(
    conn: &Connection,
    provider: &AgentProviderRecord,
) -> Result<DeliveryTargetPreview, AppError> {
    let target = resolve_target(conn, provider)?;
    Ok(DeliveryTargetPreview {
        target_summary: target_summary(&target),
        diff: json!({
            "provider": provider.name,
            "base_url": provider.base_url,
            "model": provider.model,
            "api_key": provider.secret_hint,
            "secret_ref": if provider.has_secret { "configured" } else { "missing" },
            "target_path": target.target_path.to_string_lossy(),
            "mode": target.mode,
        }),
    })
}

pub(super) fn apply_provider(
    conn: &Connection,
    provider: &AgentProviderRecord,
) -> Result<DeliveryApplyOutcome, AppError> {
    let secret_ref = provider
        .secret_ref
        .as_deref()
        .ok_or_else(|| AppError::invalid_argument("Provider 缺少 API Key，请重新保存"))?;
    let secret = secrets::get_secret(conn, secret_ref)?;
    let target = resolve_target(conn, provider)?;
    fs::create_dir_all(&target.root_dir)?;

    delivery_config::write_provider_config(
        &target.root_dir,
        &target.target_path,
        provider,
        &secret,
    )?;

    verify_provider_target(&target, provider, &secret)?;
    Ok(DeliveryApplyOutcome {
        target_summary: target_summary(&target),
        target_path: target.target_path.to_string_lossy().to_string(),
        mode: target.mode.to_string(),
    })
}

pub(super) fn verify_provider(
    conn: &Connection,
    provider: &AgentProviderRecord,
) -> Result<bool, AppError> {
    let Some(secret_ref) = provider.secret_ref.as_deref() else {
        return Ok(false);
    };
    let secret = secrets::get_secret(conn, secret_ref)?;
    let target = resolve_target(conn, provider)?;
    Ok(verify_provider_target(&target, provider, &secret).is_ok())
}

fn resolve_target(
    conn: &Connection,
    provider: &AgentProviderRecord,
) -> Result<DeliveryTarget, AppError> {
    let root_dir = resolve_root_dir(conn, &provider.agent_preset_id)?;
    let (target_path, mode) = match provider.agent_preset_id.as_str() {
        "codex" => (root_dir.join("config.toml"), "native_codex"),
        "claude" => (root_dir.join("settings.json"), "native_claude"),
        "gemini" => (root_dir.join(".env"), "native_gemini"),
        "opencode" => (root_dir.join("opencode.json"), "native_opencode"),
        "openclaw" => (root_dir.join("openclaw.json"), "native_openclaw"),
        _ => (
            root_dir.join("agentnexus-provider.json"),
            "managed_agentnexus",
        ),
    };
    Ok(DeliveryTarget {
        root_dir,
        target_path,
        mode,
    })
}

fn resolve_root_dir(conn: &Connection, agent_preset_id: &str) -> Result<PathBuf, AppError> {
    let configured: Option<String> = conn
        .query_row(
            "SELECT root_dir FROM agent_connections
             WHERE workspace_id = ?1 AND agent_type = ?2 AND enabled = 1 AND TRIM(root_dir) != ''
             ORDER BY updated_at DESC
             LIMIT 1",
            params![APP_SCOPE_ID, agent_preset_id],
            |row| row.get(0),
        )
        .optional()?;
    let root_dir = configured.unwrap_or_else(|| default_agent_root_dir(agent_preset_id));
    if root_dir.trim().is_empty() {
        return Err(AppError::invalid_argument("Agent 根目录未配置"));
    }
    Ok(PathBuf::from(root_dir))
}

fn verify_provider_target(
    target: &DeliveryTarget,
    provider: &AgentProviderRecord,
    secret: &str,
) -> Result<(), AppError> {
    if provider.agent_preset_id == "codex" {
        let config_content = fs::read_to_string(&target.target_path)?;
        let auth_content = fs::read_to_string(target.root_dir.join("auth.json"))?;
        if !config_content.contains(&provider.base_url)
            || !config_content.contains(&provider.model)
            || !auth_content.contains(secret)
        {
            return Err(AppError::internal("配置写入后回读不一致"));
        }
        return Ok(());
    }

    let content = fs::read_to_string(&target.target_path)?;
    if !content.contains(&provider.base_url)
        || !content.contains(&provider.model)
        || !content.contains(secret)
    {
        return Err(AppError::internal("配置写入后回读不一致"));
    }
    Ok(())
}

fn target_summary(target: &DeliveryTarget) -> String {
    format!("{} ({})", target.target_path.to_string_lossy(), target.mode)
}
