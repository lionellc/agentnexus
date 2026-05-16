use rusqlite::{params, Connection, OptionalExtension};

use super::*;
use crate::control_plane::agent_presets::is_builtin_agent_preset;

const DEFAULT_OFFICIAL_SORT_ORDER: i64 = -1000;

pub(super) fn list_providers(
    conn: &Connection,
    input: &AgentProviderListInput,
) -> Result<Vec<AgentProviderRecord>, AppError> {
    let mut providers = Vec::new();
    let agent_filter = input
        .agent_preset_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let query_filter = input
        .query
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.to_ascii_lowercase());

    let mut stmt = conn.prepare(
        "SELECT
            id, agent_preset_id, name, website_url, notes, protocol, base_url, is_full_url,
            model, secret_ref, secret_hint, sort_order, is_default, is_system, last_test_run_id,
            last_test_status, last_test_at, last_test_latency_ms, last_test_error_summary,
            config_delivery_status, config_delivery_updated_at, created_at, updated_at
         FROM agent_providers
         ORDER BY agent_preset_id ASC, sort_order ASC, updated_at DESC, id ASC",
    )?;
    let rows = stmt.query_map([], map_provider_row)?;
    for row in rows {
        let provider = row?;
        if let Some(agent_filter) = agent_filter {
            if provider.agent_preset_id != agent_filter {
                continue;
            }
        }
        if let Some(query_filter) = &query_filter {
            let haystack = format!(
                "{} {} {} {}",
                provider.name, provider.base_url, provider.model, provider.notes
            )
            .to_ascii_lowercase();
            if !haystack.contains(query_filter) {
                continue;
            }
        }
        providers.push(provider);
    }
    Ok(providers)
}

pub(super) fn get_provider(conn: &Connection, id: &str) -> Result<AgentProviderRecord, AppError> {
    conn.query_row(
        "SELECT
            id, agent_preset_id, name, website_url, notes, protocol, base_url, is_full_url,
            model, secret_ref, secret_hint, sort_order, is_default, is_system, last_test_run_id,
            last_test_status, last_test_at, last_test_latency_ms, last_test_error_summary,
            config_delivery_status, config_delivery_updated_at, created_at, updated_at
         FROM agent_providers
         WHERE id = ?1",
        params![id],
        map_provider_row,
    )
    .optional()?
    .ok_or_else(|| AppError::invalid_argument("Provider 不存在"))
}

pub(super) fn upsert_provider(
    conn: &Connection,
    input: &AgentProviderUpsertInput,
) -> Result<AgentProviderRecord, AppError> {
    validate_provider_input(input)?;
    let id = input
        .id
        .clone()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| Uuid::new_v4().to_string());
    let existing = get_provider(conn, &id).ok();
    if existing.as_ref().is_some_and(|item| item.is_system)
        && input.agent_preset_id.trim() != existing.as_ref().expect("existing").agent_preset_id
    {
        return Err(AppError::invalid_argument("官方默认供应商不能更换 Agent"));
    }
    let api_key = input.api_key.as_deref().map(str::trim).unwrap_or("");
    let (secret_ref, secret_hint) = if !api_key.is_empty() {
        let existing_ref = existing
            .as_ref()
            .and_then(|item| item.secret_ref.as_deref());
        let (secret_ref, hint) = secrets::put_secret(conn, existing_ref, api_key)?;
        (Some(secret_ref), hint)
    } else if let Some(existing) = &existing {
        (existing.secret_ref.clone(), existing.secret_hint.clone())
    } else {
        return Err(AppError::invalid_argument("API Key 不能为空"));
    };
    let now = now_rfc3339();
    let created_at = existing
        .as_ref()
        .map(|item| item.created_at.clone())
        .unwrap_or_else(|| now.clone());
    let sort_order = input
        .sort_order
        .or_else(|| existing.as_ref().map(|item| item.sort_order))
        .unwrap_or_else(|| next_sort_order(conn, &input.agent_preset_id).unwrap_or(0));
    let is_default = input
        .is_default
        .or_else(|| existing.as_ref().map(|item| item.is_default))
        .unwrap_or(false);
    if is_default {
        clear_default(conn, &input.agent_preset_id, Some(&id))?;
    }

    conn.execute(
        "INSERT INTO agent_providers(
            id, agent_preset_id, name, website_url, notes, protocol, base_url, is_full_url,
            model, secret_ref, secret_hint, sort_order, is_default, is_system, last_test_status,
            config_delivery_status, created_at, updated_at
         ) VALUES (
            ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18
         )
         ON CONFLICT(id) DO UPDATE SET
            agent_preset_id = excluded.agent_preset_id,
            name = excluded.name,
            website_url = excluded.website_url,
            notes = excluded.notes,
            protocol = excluded.protocol,
            base_url = excluded.base_url,
            is_full_url = excluded.is_full_url,
            model = excluded.model,
            secret_ref = excluded.secret_ref,
            secret_hint = excluded.secret_hint,
            sort_order = excluded.sort_order,
            is_default = excluded.is_default,
            updated_at = excluded.updated_at",
        params![
            id,
            input.agent_preset_id.trim(),
            input.name.trim(),
            input.website_url.as_deref().unwrap_or("").trim(),
            input.notes.as_deref().unwrap_or("").trim(),
            input.protocol.trim(),
            input.base_url.trim(),
            if input.is_full_url.unwrap_or(false) {
                1
            } else {
                0
            },
            input.model.trim(),
            secret_ref,
            secret_hint,
            sort_order,
            if is_default { 1 } else { 0 },
            existing
                .as_ref()
                .map(|item| if item.is_system { 1 } else { 0 })
                .unwrap_or(0),
            existing
                .as_ref()
                .map(|item| item.last_test_status.as_str())
                .unwrap_or(STATUS_IDLE),
            existing
                .as_ref()
                .map(|item| item.config_delivery_status.as_str())
                .unwrap_or(DELIVERY_NOT_CONFIGURED),
            created_at,
            now,
        ],
    )?;
    get_provider(conn, &id)
}

pub(super) fn delete_provider(conn: &Connection, id: &str) -> Result<Value, AppError> {
    let provider = get_provider(conn, id)?;
    if provider.is_system {
        return Err(AppError::invalid_argument("官方默认供应商不可删除"));
    }
    conn.execute("DELETE FROM agent_providers WHERE id = ?1", params![id])?;
    secrets::delete_secret(conn, provider.secret_ref.as_deref())?;
    Ok(json!({ "id": id, "deleted": true }))
}

pub(super) fn duplicate_provider(
    conn: &Connection,
    id: &str,
) -> Result<AgentProviderRecord, AppError> {
    let source = get_provider(conn, id)?;
    let now = now_rfc3339();
    let new_id = Uuid::new_v4().to_string();
    conn.execute(
        "INSERT INTO agent_providers(
            id, agent_preset_id, name, website_url, notes, protocol, base_url, is_full_url,
            model, secret_ref, secret_hint, sort_order, is_default, is_system, last_test_status,
            config_delivery_status, created_at, updated_at
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, NULL, '', ?10, 0, 0, ?11, ?12, ?13, ?14)",
        params![
            new_id,
            source.agent_preset_id,
            format!("{} Copy", source.name),
            source.website_url,
            source.notes,
            source.protocol,
            source.base_url,
            if source.is_full_url { 1 } else { 0 },
            source.model,
            next_sort_order(conn, &source.agent_preset_id)?,
            STATUS_IDLE,
            DELIVERY_NOT_CONFIGURED,
            now,
            now,
        ],
    )?;
    get_provider(conn, &new_id)
}

pub(super) fn seed_default_official_providers(conn: &Connection) -> Result<(), AppError> {
    for seed in seeds::default_official_provider_seeds() {
        conn.execute(
            "INSERT INTO agent_providers(
                id, agent_preset_id, name, website_url, notes, protocol, base_url, is_full_url,
                model, secret_ref, secret_hint, sort_order, is_default, is_system,
                last_test_status, config_delivery_status, created_at, updated_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 0, ?8, NULL, '', ?9, 0, 1, ?10, ?11, ?12, ?12)
            ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                website_url = excluded.website_url,
                notes = excluded.notes,
                protocol = excluded.protocol,
                base_url = excluded.base_url,
                model = excluded.model,
                sort_order = excluded.sort_order,
                is_system = 1,
                updated_at = excluded.updated_at",
            params![
                seed.id,
                seed.agent_preset_id,
                seed.name,
                seed.website_url,
                seed.notes,
                seed.protocol,
                seed.base_url,
                seed.model,
                DEFAULT_OFFICIAL_SORT_ORDER,
                STATUS_IDLE,
                DELIVERY_NOT_CONFIGURED,
                now_rfc3339(),
            ],
        )?;
    }
    Ok(())
}

pub(super) fn reorder_providers(
    conn: &Connection,
    input: &AgentProviderReorderInput,
) -> Result<Vec<AgentProviderRecord>, AppError> {
    if !is_builtin_agent_preset(&input.agent_preset_id) {
        return Err(AppError::invalid_argument("未知 Agent preset"));
    }
    for (index, id) in input.ordered_ids.iter().enumerate() {
        conn.execute(
            "UPDATE agent_providers SET sort_order = ?1, updated_at = ?2 WHERE id = ?3 AND agent_preset_id = ?4",
            params![index as i64, now_rfc3339(), id, input.agent_preset_id],
        )?;
    }
    list_providers(
        conn,
        &AgentProviderListInput {
            agent_preset_id: Some(input.agent_preset_id.clone()),
            query: None,
        },
    )
}

pub(super) fn set_default(conn: &Connection, id: &str) -> Result<AgentProviderRecord, AppError> {
    let provider = get_provider(conn, id)?;
    clear_default(conn, &provider.agent_preset_id, Some(id))?;
    conn.execute(
        "UPDATE agent_providers SET is_default = 1, updated_at = ?1 WHERE id = ?2",
        params![now_rfc3339(), id],
    )?;
    get_provider(conn, id)
}

pub(super) fn update_test_summary(
    conn: &Connection,
    id: &str,
    status: &str,
    run_id: Option<&str>,
    latency_ms: Option<i64>,
    error_summary: Option<&str>,
) -> Result<AgentProviderRecord, AppError> {
    conn.execute(
        "UPDATE agent_providers SET
            last_test_status = ?1,
            last_test_run_id = ?2,
            last_test_at = ?3,
            last_test_latency_ms = ?4,
            last_test_error_summary = ?5,
            updated_at = ?6
         WHERE id = ?7",
        params![
            status,
            run_id,
            now_rfc3339(),
            latency_ms,
            error_summary.map(redaction::redact_text),
            now_rfc3339(),
            id,
        ],
    )?;
    get_provider(conn, id)
}

pub(super) fn update_delivery_status(
    conn: &Connection,
    id: &str,
    status: &str,
    error_summary: Option<&str>,
) -> Result<Value, AppError> {
    conn.execute(
        "UPDATE agent_providers SET
            config_delivery_status = ?1,
            config_delivery_updated_at = ?2,
            updated_at = ?3
         WHERE id = ?4",
        params![status, now_rfc3339(), now_rfc3339(), id],
    )?;
    let provider = get_provider(conn, id)?;
    Ok(json!({
        "provider": provider,
        "status": status,
        "errorSummary": error_summary.map(redaction::redact_text),
    }))
}

fn clear_default(
    conn: &Connection,
    agent_preset_id: &str,
    except_id: Option<&str>,
) -> Result<(), AppError> {
    if let Some(except_id) = except_id {
        conn.execute(
            "UPDATE agent_providers SET is_default = 0 WHERE agent_preset_id = ?1 AND id != ?2",
            params![agent_preset_id, except_id],
        )?;
    } else {
        conn.execute(
            "UPDATE agent_providers SET is_default = 0 WHERE agent_preset_id = ?1",
            params![agent_preset_id],
        )?;
    }
    Ok(())
}

fn next_sort_order(conn: &Connection, agent_preset_id: &str) -> Result<i64, AppError> {
    let max_order: Option<i64> = conn
        .query_row(
            "SELECT MAX(sort_order) FROM agent_providers WHERE agent_preset_id = ?1 AND is_system = 0",
            params![agent_preset_id],
            |row| row.get(0),
        )
        .optional()?
        .flatten();
    Ok(max_order.unwrap_or(-1) + 1)
}

fn validate_provider_input(input: &AgentProviderUpsertInput) -> Result<(), AppError> {
    if !is_builtin_agent_preset(&input.agent_preset_id) {
        return Err(AppError::invalid_argument("未知 Agent preset"));
    }
    if input.name.trim().is_empty() {
        return Err(AppError::invalid_argument("供应商名称不能为空"));
    }
    if !matches!(
        input.protocol.trim(),
        PROTOCOL_OPENAI | PROTOCOL_ANTHROPIC | PROTOCOL_BEDROCK | "unsupported"
    ) {
        return Err(AppError::invalid_argument("不支持的测试协议"));
    }
    if input.base_url.trim().is_empty() {
        return Err(AppError::invalid_argument("API 请求地址不能为空"));
    }
    if !input.base_url.trim().starts_with("https://")
        && !input.base_url.trim().starts_with("http://")
    {
        return Err(AppError::invalid_argument("API 请求地址必须是 http(s) URL"));
    }
    if input.model.trim().is_empty() {
        return Err(AppError::invalid_argument("模型名称不能为空"));
    }
    Ok(())
}

fn map_provider_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<AgentProviderRecord> {
    let secret_ref: Option<String> = row.get(9)?;
    Ok(AgentProviderRecord {
        id: row.get(0)?,
        agent_preset_id: row.get(1)?,
        name: row.get(2)?,
        website_url: row.get(3)?,
        notes: row.get(4)?,
        protocol: row.get(5)?,
        base_url: row.get(6)?,
        is_full_url: row.get::<_, i64>(7)? == 1,
        model: row.get(8)?,
        api_key: None,
        has_secret: secret_ref.is_some(),
        secret_ref,
        secret_hint: row.get(10)?,
        sort_order: row.get(11)?,
        is_default: row.get::<_, i64>(12)? == 1,
        is_system: row.get::<_, i64>(13)? == 1,
        last_test_run_id: row.get(14)?,
        last_test_status: row.get(15)?,
        last_test_at: row.get(16)?,
        last_test_latency_ms: row.get(17)?,
        last_test_error_summary: row.get(18)?,
        config_delivery_status: row.get(19)?,
        config_delivery_updated_at: row.get(20)?,
        created_at: row.get(21)?,
        updated_at: row.get(22)?,
    })
}
