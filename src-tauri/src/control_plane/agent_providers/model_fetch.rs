use reqwest::blocking::Client;
use serde_json::Value;
use std::time::Duration;

use super::*;

pub(super) fn fetch_models(
    state: AppState,
    input: AgentProviderFetchModelsInput,
) -> Result<Value, AppError> {
    if input.protocol.trim() != PROTOCOL_OPENAI {
        return Ok(json!({
            "status": "unsupported",
            "models": [],
            "message": "当前协议不支持自动拉取模型列表",
        }));
    }
    let api_key = resolve_api_key(&state, &input)?;
    let endpoint = models_endpoint(&input.base_url);
    let client = Client::builder()
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|err| AppError::internal(err.to_string()))?;
    let response = client
        .get(&endpoint)
        .bearer_auth(api_key)
        .send()
        .map_err(|err| {
            AppError::invalid_argument(format!(
                "模型列表拉取失败: {}",
                redaction::redact_text(&err.to_string())
            ))
        })?;
    let status = response.status().as_u16();
    let body = response.text().unwrap_or_default();
    if !(200..300).contains(&status) {
        return Ok(json!({
            "status": "failed",
            "models": [],
            "httpStatus": status,
            "message": redaction::redact_text(&body),
        }));
    }
    let parsed: Value = serde_json::from_str(&body)
        .map_err(|err| AppError::invalid_argument(format!("模型列表响应不是合法 JSON: {err}")))?;
    let models = parsed
        .get("data")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.get("id").and_then(Value::as_str))
                .map(ToString::to_string)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let status = if models.is_empty() {
        "empty"
    } else {
        "success"
    };
    Ok(json!({
        "status": status,
        "models": models,
        "endpoint": redaction::redact_text(&endpoint),
    }))
}

fn resolve_api_key(
    state: &AppState,
    input: &AgentProviderFetchModelsInput,
) -> Result<String, AppError> {
    if let Some(api_key) = input
        .api_key
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        return Ok(api_key.to_string());
    }
    let Some(id) = input.id.as_deref() else {
        return Err(AppError::invalid_argument("API Key 不能为空"));
    };
    let conn = state.open()?;
    let provider = persistence::get_provider(&conn, id)?;
    let Some(secret_ref) = provider.secret_ref.as_deref() else {
        return Err(AppError::invalid_argument("Provider 缺少 API Key"));
    };
    secrets::get_secret(&conn, secret_ref)
}

fn models_endpoint(base_url: &str) -> String {
    let trimmed = base_url.trim().trim_end_matches('/');
    if trimmed.ends_with("/models") {
        return trimmed.to_string();
    }
    if trimmed.ends_with("/v1") {
        return format!("{trimmed}/models");
    }
    format!("{trimmed}/v1/models")
}

#[cfg(test)]
mod model_fetch_tests {
    use super::models_endpoint;

    #[test]
    fn builds_openai_models_endpoint() {
        assert_eq!(
            models_endpoint("https://api.example.com"),
            "https://api.example.com/v1/models"
        );
        assert_eq!(
            models_endpoint("https://api.example.com/v1"),
            "https://api.example.com/v1/models"
        );
        assert_eq!(
            models_endpoint("https://api.example.com/v1/models"),
            "https://api.example.com/v1/models"
        );
    }
}
