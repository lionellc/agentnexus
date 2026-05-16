use std::{fs, path::Path};

use super::*;
use crate::{
    control_plane::agent_presets::all_builtin_agent_presets, domain::models::APP_SCOPE_ID,
};
use rusqlite::Connection;

fn setup_conn() -> Connection {
    let conn = Connection::open_in_memory().expect("open db");
    conn.execute_batch(
        r#"
        CREATE TABLE migration_meta(key TEXT PRIMARY KEY, value TEXT NOT NULL, updated_at TEXT NOT NULL);
        CREATE TABLE agent_connections (
            workspace_id TEXT NOT NULL,
            agent_type TEXT NOT NULL,
            root_dir TEXT NOT NULL DEFAULT '',
            rule_file TEXT NOT NULL DEFAULT '',
            enabled INTEGER NOT NULL DEFAULT 1,
            detection_status TEXT NOT NULL DEFAULT 'unknown',
            detected_at TEXT,
            root_dir_source TEXT NOT NULL DEFAULT 'default',
            rule_file_source TEXT NOT NULL DEFAULT 'default',
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            PRIMARY KEY(workspace_id, agent_type)
        );
        CREATE TABLE agent_provider_secret_refs (
            id TEXT PRIMARY KEY,
            secret_value TEXT NOT NULL,
            secret_hint TEXT NOT NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        CREATE TABLE agent_providers (
            id TEXT PRIMARY KEY,
            agent_preset_id TEXT NOT NULL,
            name TEXT NOT NULL,
            website_url TEXT NOT NULL DEFAULT '',
            notes TEXT NOT NULL DEFAULT '',
            protocol TEXT NOT NULL,
            base_url TEXT NOT NULL,
            is_full_url INTEGER NOT NULL DEFAULT 0,
            model TEXT NOT NULL,
            secret_ref TEXT,
            secret_hint TEXT NOT NULL DEFAULT '',
            sort_order INTEGER NOT NULL DEFAULT 0,
            is_default INTEGER NOT NULL DEFAULT 0,
            is_system INTEGER NOT NULL DEFAULT 0,
            last_test_run_id TEXT,
            last_test_status TEXT NOT NULL DEFAULT 'idle',
            last_test_at TEXT,
            last_test_latency_ms INTEGER,
            last_test_error_summary TEXT,
            config_delivery_status TEXT NOT NULL DEFAULT 'not_configured',
            config_delivery_updated_at TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
        "#,
    )
    .expect("schema");
    conn
}

#[test]
fn capability_matrix_contains_all_builtin_presets() {
    let matrix = capabilities::capability_matrix();
    assert_eq!(matrix.len(), 14);
    assert!(matrix.iter().any(|item| item.agent_preset_id == "codex"));
    assert!(matrix
        .iter()
        .any(|item| item.agent_preset_id == "codebuddy"));
    assert!(matrix.iter().all(|item| item.provider_management));
}

#[test]
fn capability_matrix_claims_auto_write_for_all_builtin_agents() {
    let matrix = capabilities::capability_matrix();
    assert!(matrix
        .iter()
        .all(|item| item.delivery_level == DELIVERY_AUTO_WRITE_SUPPORTED));
    assert_eq!(
        capabilities::capability_for("codex")
            .expect("codex capability")
            .delivery_level,
        DELIVERY_AUTO_WRITE_SUPPORTED
    );
}

#[test]
fn redacts_nested_secret_fields_and_auth_text() {
    let value = json!({
        "name": "demo",
        "auth": {
            "OPENAI_API_KEY": "sk-secret",
            "headers": { "authorization": "Bearer sk-secret" }
        },
        "items": [{ "client_secret": "abc" }],
        "url": "https://example.com?token=abc&x=1"
    });

    let redacted = redaction::redact_json(&value).to_string();
    assert!(!redacted.contains("sk-secret"));
    assert!(!redacted.contains("abc&x"));
    assert!(redacted.contains("••••••••"));
}

#[test]
fn provider_crud_stores_reference_in_provider_row() {
    let conn = setup_conn();
    let provider = persistence::upsert_provider(
        &conn,
        &AgentProviderUpsertInput {
            id: None,
            agent_preset_id: "codex".to_string(),
            name: "default".to_string(),
            website_url: None,
            notes: None,
            protocol: PROTOCOL_OPENAI.to_string(),
            base_url: "https://api.example.com".to_string(),
            is_full_url: Some(false),
            model: "gpt-5.5".to_string(),
            api_key: Some("sk-secret-value".to_string()),
            sort_order: None,
            is_default: Some(true),
        },
    )
    .expect("upsert");

    assert!(provider.has_secret);
    assert_ne!(provider.secret_ref.as_deref(), Some("sk-secret-value"));
    let provider_dump: String = conn
        .query_row(
            "SELECT COALESCE(secret_ref, '') || secret_hint FROM agent_providers WHERE id = ?1",
            rusqlite::params![provider.id],
            |row| row.get(0),
        )
        .expect("provider row");
    assert!(!provider_dump.contains("sk-secret-value"));
    let secret_value: String = conn
        .query_row(
            "SELECT secret_value FROM agent_provider_secret_refs WHERE id = ?1",
            rusqlite::params![provider.secret_ref.expect("secret ref")],
            |row| row.get(0),
        )
        .expect("secret row");
    assert_eq!(secret_value, "sk-secret-value");
}

#[test]
fn default_provider_is_scoped_to_agent() {
    let conn = setup_conn();
    let first = provider_input("codex", "one", Some(true));
    let first = persistence::upsert_provider(&conn, &first).expect("first");
    let second = provider_input("codex", "two", Some(true));
    let second = persistence::upsert_provider(&conn, &second).expect("second");
    let claude = provider_input("claude", "claude", Some(true));
    let claude = persistence::upsert_provider(&conn, &claude).expect("claude");

    assert!(
        !persistence::get_provider(&conn, &first.id)
            .unwrap()
            .is_default
    );
    assert!(
        persistence::get_provider(&conn, &second.id)
            .unwrap()
            .is_default
    );
    assert!(
        persistence::get_provider(&conn, &claude.id)
            .unwrap()
            .is_default
    );
}

#[test]
fn seeded_official_provider_is_system_and_cannot_be_deleted() {
    let conn = setup_conn();

    persistence::seed_default_official_providers(&conn).expect("seed official providers");

    let provider =
        persistence::get_provider(&conn, "system-official-codex").expect("official provider");
    assert!(provider.is_system);
    assert!(persistence::delete_provider(&conn, &provider.id).is_err());
}

#[test]
fn delivery_preview_and_manual_artifact_are_masked() {
    let conn = setup_conn();
    insert_agent_connection(&conn, "codex", tempfile::tempdir().unwrap().path());
    let provider =
        persistence::upsert_provider(&conn, &provider_input("codex", "default", Some(false)))
            .expect("provider");
    let input = AgentProviderDeliveryInput {
        provider_id: provider.id.clone(),
        agent_preset_id: "codex".to_string(),
    };

    let preview = api::delivery_preview_for_test(&conn, &input).expect("preview");
    let preview_dump = preview.to_string();
    assert!(!preview_dump.contains("secret-default"));
    assert!(!preview_dump.contains("agent-provider-secret:"));
    assert!(preview_dump.contains("••••"));

    let artifact = api::manual_artifact_for_test(&conn, &input).expect("artifact");
    let artifact_dump = artifact.to_string();
    assert!(!artifact_dump.contains("secret-default"));
    assert!(!artifact_dump.contains("agent-provider-secret:"));
    assert!(artifact_dump.contains("api_key"));
}

#[test]
fn delivery_apply_writes_config_for_all_builtin_agents() {
    let conn = setup_conn();
    let temp = tempfile::tempdir().expect("tempdir");

    for preset in all_builtin_agent_presets() {
        let root_dir = temp.path().join(preset.id);
        insert_agent_connection(&conn, preset.id, &root_dir);
        let provider = persistence::upsert_provider(
            &conn,
            &provider_input(preset.id, &format!("provider-{}", preset.id), Some(false)),
        )
        .expect("provider");
        let input = AgentProviderDeliveryInput {
            provider_id: provider.id.clone(),
            agent_preset_id: preset.id.to_string(),
        };

        let result = api::delivery_apply_for_test(&conn, &input).expect("apply");
        assert_eq!(result["status"], DELIVERY_VERIFIED_APPLIED);
        assert!(
            persistence::get_provider(&conn, &provider.id)
                .expect("updated provider")
                .is_default
        );

        assert!(
            expected_target_path(&root_dir, preset.id).exists(),
            "{} target should exist",
            preset.id
        );
    }
}

#[test]
fn codex_delivery_preserves_existing_config_toml_entries() {
    let conn = setup_conn();
    let temp = tempfile::tempdir().expect("tempdir");
    let root_dir = temp.path().join("codex");
    fs::create_dir_all(&root_dir).expect("create codex root");
    insert_agent_connection(&conn, "codex", &root_dir);
    fs::write(
        root_dir.join("auth.json"),
        r#"{
  "OTHER_TOKEN": "keep",
  "OPENAI_API_KEY": "old"
}
"#,
    )
    .expect("seed auth");
    fs::write(
        root_dir.join("config.toml"),
        r#"model = "old-model"
model_provider = "old-provider"
model_reasoning_effort = "high"
disable_response_storage = true

[profiles.dev]
model = "profile-model"

[mcp_servers.legacy]
command = "echo"

[model_providers.openai]
name = "OpenAI"
base_url = "https://api.openai.com/v1"

[model_providers.agentnexus]
name = "old"
base_url = "https://old.example.com"
env_key = "OPENAI_API_KEY"
custom_flag = true
"#,
    )
    .expect("seed config");
    let provider =
        persistence::upsert_provider(&conn, &provider_input("codex", "default", Some(false)))
            .expect("provider");
    let input = AgentProviderDeliveryInput {
        provider_id: provider.id.clone(),
        agent_preset_id: "codex".to_string(),
    };

    api::delivery_apply_for_test(&conn, &input).expect("apply");

    let auth = fs::read_to_string(root_dir.join("auth.json")).expect("read auth");
    assert!(auth.contains("OTHER_TOKEN"));
    assert!(auth.contains("secret-default"));

    let config = fs::read_to_string(root_dir.join("config.toml")).expect("read config");
    assert!(config.contains("model = \"model\""));
    assert!(config.contains("model_provider = \"agentnexus\""));
    assert!(config.contains("base_url = \"https://api.example.com\""));
    assert!(config.contains("model_reasoning_effort = \"high\""));
    assert!(config.contains("disable_response_storage = true"));
    assert!(config.contains("[profiles.dev]"));
    assert!(config.contains("model = \"profile-model\""));
    assert!(config.contains("[mcp_servers.legacy]"));
    assert!(config.contains("[model_providers.openai]"));
    assert!(config.contains("custom_flag = true"));
    assert!(!config.contains("https://old.example.com"));
    assert!(!config.contains("env_key = \"OPENAI_API_KEY\""));
}

fn insert_agent_connection(conn: &Connection, agent_type: &str, root_dir: &Path) {
    conn.execute(
        "INSERT INTO agent_connections(
            workspace_id, agent_type, root_dir, rule_file, enabled,
            created_at, updated_at
         ) VALUES (?1, ?2, ?3, 'AGENTS.md', 1, ?4, ?4)",
        rusqlite::params![
            APP_SCOPE_ID,
            agent_type,
            root_dir.to_string_lossy().to_string(),
            now_rfc3339(),
        ],
    )
    .expect("insert agent connection");
}

fn expected_target_path(root_dir: &Path, agent_type: &str) -> std::path::PathBuf {
    match agent_type {
        "codex" => root_dir.join("config.toml"),
        "claude" => root_dir.join("settings.json"),
        "gemini" => root_dir.join(".env"),
        "opencode" => root_dir.join("opencode.json"),
        "openclaw" => root_dir.join("openclaw.json"),
        _ => root_dir.join("agentnexus-provider.json"),
    }
}

fn provider_input(
    agent_preset_id: &str,
    name: &str,
    is_default: Option<bool>,
) -> AgentProviderUpsertInput {
    AgentProviderUpsertInput {
        id: None,
        agent_preset_id: agent_preset_id.to_string(),
        name: name.to_string(),
        website_url: None,
        notes: None,
        protocol: if agent_preset_id == "claude" {
            PROTOCOL_ANTHROPIC.to_string()
        } else {
            PROTOCOL_OPENAI.to_string()
        },
        base_url: "https://api.example.com".to_string(),
        is_full_url: Some(false),
        model: "model".to_string(),
        api_key: Some(format!("secret-{name}")),
        sort_order: None,
        is_default,
    }
}
