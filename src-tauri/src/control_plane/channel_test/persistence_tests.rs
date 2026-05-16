use super::*;
use serde_json::Value;

#[test]
fn persist_run_round_trips_provider_metadata() {
    let conn = tests::setup_conn();
    let record = ChannelApiTestRunRecord {
        id: "run-provider-1".to_string(),
        workspace_id: "workspace-1".to_string(),
        started_at: "2026-05-02T00:00:00Z".to_string(),
        completed_at: "2026-05-02T00:00:01Z".to_string(),
        protocol: PROTOCOL_OPENAI.to_string(),
        model: "gpt".to_string(),
        base_url_display: "https://api.example.com".to_string(),
        category: CATEGORY_SMALL.to_string(),
        case_id: "small-basic".to_string(),
        run_mode: RUN_MODE_STANDARD.to_string(),
        stream: false,
        status: STATUS_SUCCESS.to_string(),
        error_reason: None,
        http_status: Some(200),
        total_duration_ms: 12,
        first_token_ms: Some(4),
        first_metric_kind: FIRST_RESPONSE.to_string(),
        input_size: 1,
        input_size_source: SIZE_CHARS.to_string(),
        output_size: 1,
        output_size_source: SIZE_CHARS.to_string(),
        response_text: Some("ok".to_string()),
        response_json_excerpt: None,
        raw_error_excerpt: None,
        usage_json: None,
        conversation_json: None,
        provider_id: Some("provider-1".to_string()),
        agent_preset_id: Some("codex".to_string()),
        checks: Vec::new(),
        rounds: Vec::new(),
    };

    persistence::persist_run(&conn, &record).expect("persist");
    let result = query::query_runs(&conn, "workspace-1", 1, 10).expect("query");
    let item = result
        .get("items")
        .and_then(Value::as_array)
        .and_then(|items| items.first())
        .expect("first run");
    assert_eq!(
        item.get("providerId").and_then(Value::as_str),
        Some("provider-1")
    );
    assert_eq!(
        item.get("agentPresetId").and_then(Value::as_str),
        Some("codex")
    );
}
