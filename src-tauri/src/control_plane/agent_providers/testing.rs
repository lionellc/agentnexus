use super::*;
use crate::control_plane::channel_test::ChannelApiTestRunInput;

pub(super) fn run_provider_test(
    state: AppState,
    input: AgentProviderTestInput,
) -> Result<Value, AppError> {
    let conn = state.open()?;
    let provider = persistence::get_provider(&conn, &input.id)?;
    if provider.protocol == "unsupported" {
        let updated = persistence::update_test_summary(
            &conn,
            &provider.id,
            STATUS_UNSUPPORTED,
            None,
            None,
            Some("当前 Agent/provider 不支持自动测试"),
        )?;
        return Ok(json!({ "provider": updated, "run": Value::Null }));
    }
    let Some(secret_ref) = provider.secret_ref.as_deref() else {
        return Err(AppError::invalid_argument("Provider 缺少 API Key"));
    };
    let api_key = secrets::get_secret(&conn, secret_ref)?;
    drop(conn);

    let run_input = ChannelApiTestRunInput {
        protocol: provider.protocol.clone(),
        model: provider.model.clone(),
        base_url: provider.base_url.clone(),
        api_key,
        stream: true,
        region: None,
        max_tokens: Some(256),
        timeout_ms: Some(60_000),
        category: "small".to_string(),
        case_id: "small-basic".to_string(),
        run_mode: Some("standard".to_string()),
        messages: Some(vec![
            crate::control_plane::channel_test::ChannelApiTestMessageInput {
                role: "user".to_string(),
                content: "用一句中文回答：provider 连通性测试。".to_string(),
            },
        ]),
        rounds: None,
        provider_id: Some(provider.id.clone()),
        agent_preset_id: Some(provider.agent_preset_id.clone()),
    };
    let run_value =
        crate::control_plane::channel_test::run_provider_test_input(state.clone(), run_input)?;
    let status = run_value
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or("failed");
    let provider_status = if status == "success" {
        "success"
    } else {
        "failed"
    };
    let run_id = run_value.get("id").and_then(Value::as_str);
    let latency = run_value.get("totalDurationMs").and_then(Value::as_i64);
    let error = run_value.get("errorReason").and_then(Value::as_str);
    let conn = state.open()?;
    let updated = persistence::update_test_summary(
        &conn,
        &provider.id,
        provider_status,
        run_id,
        latency,
        error,
    )?;
    Ok(json!({ "provider": updated, "run": run_value }))
}
