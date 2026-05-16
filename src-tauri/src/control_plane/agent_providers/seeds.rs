use super::*;

pub(super) struct OfficialProviderSeed {
    pub id: &'static str,
    pub agent_preset_id: &'static str,
    pub name: &'static str,
    pub website_url: &'static str,
    pub notes: &'static str,
    pub protocol: &'static str,
    pub base_url: &'static str,
    pub model: &'static str,
}

pub(super) fn default_official_provider_seeds() -> Vec<OfficialProviderSeed> {
    vec![
        official_seed(
            "codex",
            "OpenAI Official",
            "https://chatgpt.com/codex",
            PROTOCOL_OPENAI,
            "https://api.openai.com/v1",
            "gpt-5.5",
        ),
        official_seed(
            "claude",
            "Anthropic Official",
            "https://claude.ai/code",
            PROTOCOL_ANTHROPIC,
            "https://api.anthropic.com",
            "claude-sonnet-4-5",
        ),
        official_seed(
            "gemini",
            "Google Gemini Official",
            "https://gemini.google.com",
            PROTOCOL_OPENAI,
            "https://generativelanguage.googleapis.com/v1beta",
            "gemini-3-pro-preview",
        ),
        official_seed(
            "copilot",
            "OpenAI Official",
            "https://platform.openai.com",
            PROTOCOL_OPENAI,
            "https://api.openai.com/v1",
            "gpt-5.5",
        ),
        official_seed(
            "cursor",
            "OpenAI Official",
            "https://platform.openai.com",
            PROTOCOL_OPENAI,
            "https://api.openai.com/v1",
            "gpt-5.5",
        ),
        official_seed(
            "windsurf",
            "OpenAI Official",
            "https://platform.openai.com",
            PROTOCOL_OPENAI,
            "https://api.openai.com/v1",
            "gpt-5.5",
        ),
        official_seed(
            "kiro",
            "OpenAI Official",
            "https://platform.openai.com",
            PROTOCOL_OPENAI,
            "https://api.openai.com/v1",
            "gpt-5.5",
        ),
        official_seed(
            "trae",
            "OpenAI Official",
            "https://platform.openai.com",
            PROTOCOL_OPENAI,
            "https://api.openai.com/v1",
            "gpt-5.5",
        ),
        official_seed(
            "opencode",
            "OpenAI Official",
            "https://platform.openai.com",
            PROTOCOL_OPENAI,
            "https://api.openai.com/v1",
            "gpt-5.5",
        ),
        official_seed(
            "roo",
            "OpenAI Official",
            "https://platform.openai.com",
            PROTOCOL_OPENAI,
            "https://api.openai.com/v1",
            "gpt-5.5",
        ),
        official_seed(
            "amp",
            "OpenAI Official",
            "https://platform.openai.com",
            PROTOCOL_OPENAI,
            "https://api.openai.com/v1",
            "gpt-5.5",
        ),
        official_seed(
            "openclaw",
            "OpenAI Official",
            "https://platform.openai.com",
            PROTOCOL_OPENAI,
            "https://api.openai.com/v1",
            "gpt-5.5",
        ),
        official_seed(
            "qoder",
            "OpenAI Official",
            "https://platform.openai.com",
            PROTOCOL_OPENAI,
            "https://api.openai.com/v1",
            "gpt-5.5",
        ),
        official_seed(
            "codebuddy",
            "OpenAI Official",
            "https://platform.openai.com",
            PROTOCOL_OPENAI,
            "https://api.openai.com/v1",
            "gpt-5.5",
        ),
    ]
}

fn official_seed(
    agent_preset_id: &'static str,
    name: &'static str,
    website_url: &'static str,
    protocol: &'static str,
    base_url: &'static str,
    model: &'static str,
) -> OfficialProviderSeed {
    OfficialProviderSeed {
        id: Box::leak(format!("system-official-{agent_preset_id}").into_boxed_str()),
        agent_preset_id,
        name,
        website_url,
        notes: "AgentNexus 内置官方默认供应商",
        protocol,
        base_url,
        model,
    }
}
