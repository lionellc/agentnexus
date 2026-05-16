use super::*;

#[tauri::command]
pub fn agent_provider_capability_matrix() -> Result<Value, AppError> {
    Ok(json!(capabilities::capability_matrix()))
}

#[tauri::command]
pub fn agent_provider_list(
    state: State<'_, AppState>,
    input: AgentProviderListInput,
) -> Result<Value, AppError> {
    let conn = state.open()?;
    Ok(json!(persistence::list_providers(&conn, &input)?))
}

#[tauri::command]
pub fn agent_provider_get(
    state: State<'_, AppState>,
    input: AgentProviderGetInput,
) -> Result<Value, AppError> {
    let conn = state.open()?;
    Ok(json!(get_provider_for_edit(&conn, &input.id)?))
}

fn get_provider_for_edit(conn: &Connection, id: &str) -> Result<AgentProviderRecord, AppError> {
    let mut provider = persistence::get_provider(conn, id)?;
    provider.api_key = provider
        .secret_ref
        .as_deref()
        .map(|secret_ref| secrets::get_secret(conn, secret_ref))
        .transpose()?;
    Ok(provider)
}

#[tauri::command]
pub fn agent_provider_upsert(
    state: State<'_, AppState>,
    input: AgentProviderUpsertInput,
) -> Result<Value, AppError> {
    let conn = state.open()?;
    Ok(json!(persistence::upsert_provider(&conn, &input)?))
}

#[tauri::command]
pub fn agent_provider_delete(
    state: State<'_, AppState>,
    input: AgentProviderDeleteInput,
) -> Result<Value, AppError> {
    let conn = state.open()?;
    persistence::delete_provider(&conn, &input.id)
}

#[tauri::command]
pub fn agent_provider_duplicate(
    state: State<'_, AppState>,
    input: AgentProviderDuplicateInput,
) -> Result<Value, AppError> {
    let conn = state.open()?;
    Ok(json!(persistence::duplicate_provider(&conn, &input.id)?))
}

#[tauri::command]
pub fn agent_provider_reorder(
    state: State<'_, AppState>,
    input: AgentProviderReorderInput,
) -> Result<Value, AppError> {
    let conn = state.open()?;
    Ok(json!(persistence::reorder_providers(&conn, &input)?))
}

#[tauri::command]
pub fn agent_provider_set_default(
    state: State<'_, AppState>,
    input: AgentProviderSetDefaultInput,
) -> Result<Value, AppError> {
    let conn = state.open()?;
    Ok(json!(persistence::set_default(&conn, &input.id)?))
}

#[tauri::command]
pub async fn agent_provider_test(
    state: State<'_, AppState>,
    input: AgentProviderTestInput,
) -> Result<Value, AppError> {
    let app_state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || testing::run_provider_test(app_state, input))
        .await
        .map_err(|err| AppError::internal(format!("Provider 测试任务异常退出: {err}")))?
}

#[tauri::command]
pub async fn agent_provider_fetch_models(
    state: State<'_, AppState>,
    input: AgentProviderFetchModelsInput,
) -> Result<Value, AppError> {
    let app_state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || model_fetch::fetch_models(app_state, input))
        .await
        .map_err(|err| AppError::internal(format!("模型拉取任务异常退出: {err}")))?
}

#[tauri::command]
pub fn agent_provider_delivery_preview(
    state: State<'_, AppState>,
    input: AgentProviderDeliveryInput,
) -> Result<Value, AppError> {
    let conn = state.open()?;
    delivery_preview(&conn, &input)
}

#[tauri::command]
pub fn agent_provider_delivery_apply(
    state: State<'_, AppState>,
    input: AgentProviderDeliveryInput,
) -> Result<Value, AppError> {
    let conn = state.open()?;
    delivery_apply(&conn, &input)
}

#[tauri::command]
pub fn agent_provider_delivery_generate_manual_artifact(
    state: State<'_, AppState>,
    input: AgentProviderDeliveryInput,
) -> Result<Value, AppError> {
    let conn = state.open()?;
    let result = manual_artifact(&conn, &input)?;
    persistence::update_delivery_status(
        &conn,
        &input.provider_id,
        DELIVERY_MANUAL_ARTIFACT_GENERATED,
        None,
    )?;
    Ok(result)
}

#[tauri::command]
pub fn agent_provider_delivery_verify(
    state: State<'_, AppState>,
    input: AgentProviderDeliveryInput,
) -> Result<Value, AppError> {
    let conn = state.open()?;
    let provider = persistence::get_provider(&conn, &input.provider_id)?;
    if provider.agent_preset_id != input.agent_preset_id {
        return Err(AppError::invalid_argument("Provider 与 Agent 不匹配"));
    }
    if delivery::verify_provider(&conn, &provider)? {
        persistence::update_delivery_status(&conn, &provider.id, DELIVERY_VERIFIED_APPLIED, None)
    } else {
        persistence::update_delivery_status(
            &conn,
            &provider.id,
            DELIVERY_DRIFT_DETECTED,
            Some("目标配置与当前 Provider 不一致"),
        )
    }
}

fn delivery_preview(
    conn: &Connection,
    input: &AgentProviderDeliveryInput,
) -> Result<Value, AppError> {
    let provider = persistence::get_provider(conn, &input.provider_id)?;
    if provider.agent_preset_id != input.agent_preset_id {
        return Err(AppError::invalid_argument("Provider 与 Agent 不匹配"));
    }
    let Some(capability) = capabilities::capability_for(&input.agent_preset_id) else {
        return Err(AppError::invalid_argument("未知 Agent preset"));
    };
    let target = delivery::preview_target(conn, &provider)?;
    let preview = json!({
        "providerId": provider.id,
        "agentPresetId": input.agent_preset_id,
        "capabilityLevel": capability.delivery_level,
        "verificationLevel": capability.verification_level,
        "targetSummary": target.target_summary,
        "diff": redaction::redact_json(&target.diff),
        "unsupportedReason": capability.unsupported_reason,
    });
    Ok(preview)
}

fn delivery_apply(
    conn: &Connection,
    input: &AgentProviderDeliveryInput,
) -> Result<Value, AppError> {
    let provider = persistence::get_provider(conn, &input.provider_id)?;
    if provider.agent_preset_id != input.agent_preset_id {
        return Err(AppError::invalid_argument("Provider 与 Agent 不匹配"));
    }
    if capabilities::capability_for(&input.agent_preset_id).is_none() {
        return Err(AppError::invalid_argument("未知 Agent preset"));
    }
    let outcome = delivery::apply_provider(conn, &provider)?;
    persistence::set_default(conn, &provider.id)?;
    persistence::update_delivery_status(conn, &provider.id, DELIVERY_VERIFIED_APPLIED, None)?;
    let provider = persistence::get_provider(conn, &provider.id)?;
    Ok(json!({
        "provider": provider,
        "status": DELIVERY_VERIFIED_APPLIED,
        "errorSummary": null,
        "targetSummary": outcome.target_summary,
        "targetPath": outcome.target_path,
        "mode": outcome.mode,
    }))
}

fn manual_artifact(
    conn: &Connection,
    input: &AgentProviderDeliveryInput,
) -> Result<Value, AppError> {
    let preview = delivery_preview(conn, input)?;
    let provider = persistence::get_provider(conn, &input.provider_id)?;
    Ok(json!({
        "status": DELIVERY_MANUAL_ARTIFACT_GENERATED,
        "preview": preview,
        "artifact": {
            "target": format!("{} 本地配置或外部设置入口", input.agent_preset_id),
            "fields": [
                { "key": "base_url", "value": provider.base_url },
                { "key": "model", "value": provider.model },
                { "key": "api_key", "value": provider.secret_hint }
            ],
            "steps": [
                "打开目标 Agent 的供应商或模型配置入口",
                "按字段写入 Base URL、模型名和 API Key",
                "回到 AgentNexus 执行验证"
            ],
            "verification": "AgentNexus 只能在读取目标配置并匹配关键字段后标记 verified_applied"
        }
    }))
}

#[cfg(test)]
pub(super) fn delivery_preview_for_test(
    conn: &Connection,
    input: &AgentProviderDeliveryInput,
) -> Result<Value, AppError> {
    delivery_preview(conn, input)
}

#[cfg(test)]
pub(super) fn manual_artifact_for_test(
    conn: &Connection,
    input: &AgentProviderDeliveryInput,
) -> Result<Value, AppError> {
    manual_artifact(conn, input)
}

#[cfg(test)]
pub(super) fn delivery_apply_for_test(
    conn: &Connection,
    input: &AgentProviderDeliveryInput,
) -> Result<Value, AppError> {
    delivery_apply(conn, input)
}
