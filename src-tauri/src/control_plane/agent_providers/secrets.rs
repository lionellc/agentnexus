use rusqlite::{params, Connection, OptionalExtension};

use super::*;

pub(super) fn put_secret(
    conn: &Connection,
    existing_ref: Option<&str>,
    secret: &str,
) -> Result<(String, String), AppError> {
    let trimmed = secret.trim();
    if trimmed.is_empty() {
        return Err(AppError::invalid_argument("API Key 不能为空"));
    }
    let id = existing_ref
        .filter(|value| !value.trim().is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| format!("agent-provider-secret:{}", Uuid::new_v4()));
    let now = now_rfc3339();
    let hint = redaction::secret_hint(trimmed);
    conn.execute(
        "INSERT INTO agent_provider_secret_refs(id, secret_value, secret_hint, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(id) DO UPDATE SET
            secret_value = excluded.secret_value,
            secret_hint = excluded.secret_hint,
            updated_at = excluded.updated_at",
        params![id, trimmed, hint, now, now],
    )?;
    Ok((id, hint))
}

pub(super) fn get_secret(conn: &Connection, secret_ref: &str) -> Result<String, AppError> {
    conn.query_row(
        "SELECT secret_value FROM agent_provider_secret_refs WHERE id = ?1",
        params![secret_ref],
        |row| row.get(0),
    )
    .optional()?
    .ok_or_else(|| AppError::invalid_argument("密钥引用不存在，请重新保存 provider"))
}

pub(super) fn delete_secret(conn: &Connection, secret_ref: Option<&str>) -> Result<(), AppError> {
    if let Some(secret_ref) = secret_ref {
        conn.execute(
            "DELETE FROM agent_provider_secret_refs WHERE id = ?1",
            params![secret_ref],
        )?;
    }
    Ok(())
}
