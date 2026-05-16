use super::*;
use crate::control_plane::agent_presets::all_builtin_agent_presets;

pub(super) fn capability_matrix() -> Vec<AgentProviderCapability> {
    all_builtin_agent_presets()
        .iter()
        .map(|preset| {
            let (test_protocol, model_fetch, verification_level, reason) = match preset.id {
                "codex" => (PROTOCOL_OPENAI, "supported", "readback_required", None),
                "claude" => (PROTOCOL_ANTHROPIC, "unsupported", "readback_required", None),
                "opencode" | "openclaw" => (
                    PROTOCOL_OPENAI,
                    "supported_if_openai_compatible",
                    "readback_required",
                    None,
                ),
                _ => (
                    "unsupported",
                    "unsupported",
                    "readback_required",
                    Some("当前测试协议不能确认该 Agent 的原生供应商配置格式".to_string()),
                ),
            };
            AgentProviderCapability {
                agent_preset_id: preset.id.to_string(),
                home_suffix: preset.home_suffix.to_string(),
                rule_file: preset.rule_file.to_string(),
                provider_management: true,
                test_protocol: test_protocol.to_string(),
                model_fetch: model_fetch.to_string(),
                delivery_level: DELIVERY_AUTO_WRITE_SUPPORTED.to_string(),
                verification_level: verification_level.to_string(),
                unsupported_reason: reason,
            }
        })
        .collect()
}

pub(super) fn capability_for(agent_preset_id: &str) -> Option<AgentProviderCapability> {
    capability_matrix()
        .into_iter()
        .find(|item| item.agent_preset_id == agent_preset_id)
}
