use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tauri::State;
use uuid::Uuid;

use crate::{db::AppState, error::AppError, utils::now_rfc3339};

mod api;
mod capabilities;
mod delivery;
mod delivery_config;
mod model_fetch;
mod persistence;
mod redaction;
mod secrets;
mod seeds;
mod testing;

pub use api::{
    agent_provider_capability_matrix, agent_provider_delete, agent_provider_delivery_apply,
    agent_provider_delivery_generate_manual_artifact, agent_provider_delivery_preview,
    agent_provider_delivery_verify, agent_provider_duplicate, agent_provider_fetch_models,
    agent_provider_get, agent_provider_list, agent_provider_reorder, agent_provider_set_default,
    agent_provider_test, agent_provider_upsert,
};

pub(crate) fn seed_default_official_providers(conn: &Connection) -> Result<(), AppError> {
    persistence::seed_default_official_providers(conn)
}

const PROTOCOL_OPENAI: &str = "openai";
const PROTOCOL_ANTHROPIC: &str = "anthropic";
const PROTOCOL_BEDROCK: &str = "bedrock";

const STATUS_IDLE: &str = "idle";
const STATUS_UNSUPPORTED: &str = "unsupported";

const DELIVERY_NOT_CONFIGURED: &str = "not_configured";
const DELIVERY_AUTO_WRITE_SUPPORTED: &str = "auto_write_supported";
const DELIVERY_MANUAL_ARTIFACT_GENERATED: &str = "manual_artifact_generated";
const DELIVERY_VERIFIED_APPLIED: &str = "verified_applied";
const DELIVERY_DRIFT_DETECTED: &str = "drift_detected";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AgentProviderCapability {
    agent_preset_id: String,
    home_suffix: String,
    rule_file: String,
    provider_management: bool,
    test_protocol: String,
    model_fetch: String,
    delivery_level: String,
    verification_level: String,
    unsupported_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AgentProviderRecord {
    id: String,
    agent_preset_id: String,
    name: String,
    website_url: String,
    notes: String,
    protocol: String,
    base_url: String,
    is_full_url: bool,
    model: String,
    api_key: Option<String>,
    secret_ref: Option<String>,
    secret_hint: String,
    has_secret: bool,
    sort_order: i64,
    is_default: bool,
    is_system: bool,
    last_test_run_id: Option<String>,
    last_test_status: String,
    last_test_at: Option<String>,
    last_test_latency_ms: Option<i64>,
    last_test_error_summary: Option<String>,
    config_delivery_status: String,
    config_delivery_updated_at: Option<String>,
    created_at: String,
    updated_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentProviderListInput {
    agent_preset_id: Option<String>,
    query: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentProviderGetInput {
    id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentProviderUpsertInput {
    id: Option<String>,
    agent_preset_id: String,
    name: String,
    website_url: Option<String>,
    notes: Option<String>,
    protocol: String,
    base_url: String,
    is_full_url: Option<bool>,
    model: String,
    api_key: Option<String>,
    sort_order: Option<i64>,
    is_default: Option<bool>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentProviderDeleteInput {
    id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentProviderDuplicateInput {
    id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentProviderReorderInput {
    agent_preset_id: String,
    ordered_ids: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentProviderSetDefaultInput {
    id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentProviderTestInput {
    id: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentProviderFetchModelsInput {
    id: Option<String>,
    protocol: String,
    base_url: String,
    api_key: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentProviderDeliveryInput {
    provider_id: String,
    agent_preset_id: String,
}

#[cfg(test)]
mod tests;
