use rusqlite::{params, Connection};

use crate::{error::AppError, utils::now_rfc3339};

pub(super) fn run_agent_provider_tables_migration_once(conn: &Connection) -> Result<(), AppError> {
    let exists: i64 = conn.query_row(
        "SELECT COUNT(1) FROM migration_meta WHERE key = 'migrate_agent_provider_tables_v1'",
        [],
        |row| row.get(0),
    )?;
    if exists == 0 {
        conn.execute_batch(
            r#"
            CREATE TABLE IF NOT EXISTS agent_provider_secret_refs (
                id TEXT PRIMARY KEY,
                secret_value TEXT NOT NULL,
                secret_hint TEXT NOT NULL,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            );

            CREATE TABLE IF NOT EXISTS agent_providers (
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
                updated_at TEXT NOT NULL,
                FOREIGN KEY(secret_ref) REFERENCES agent_provider_secret_refs(id) ON DELETE SET NULL
            );

            CREATE INDEX IF NOT EXISTS idx_agent_providers_agent_sort
                ON agent_providers(agent_preset_id, sort_order, updated_at DESC);
            CREATE INDEX IF NOT EXISTS idx_agent_providers_default
                ON agent_providers(agent_preset_id, is_default);

            CREATE TABLE IF NOT EXISTS agent_provider_config_deliveries (
                id TEXT PRIMARY KEY,
                provider_id TEXT NOT NULL,
                agent_preset_id TEXT NOT NULL,
                capability_level TEXT NOT NULL,
                status TEXT NOT NULL,
                target_summary TEXT NOT NULL DEFAULT '',
                preview_hash TEXT NOT NULL DEFAULT '',
                backup_ref TEXT,
                manual_artifact_ref TEXT,
                verification_summary TEXT,
                error_summary TEXT,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                FOREIGN KEY(provider_id) REFERENCES agent_providers(id) ON DELETE CASCADE
            );
            "#,
        )?;
    }

    let has_is_system: i64 = conn.query_row(
        "SELECT COUNT(1) FROM pragma_table_info('agent_providers') WHERE name = 'is_system'",
        [],
        |row| row.get(0),
    )?;
    if has_is_system == 0 {
        conn.execute(
            "ALTER TABLE agent_providers ADD COLUMN is_system INTEGER NOT NULL DEFAULT 0",
            [],
        )?;
    }

    if exists == 0 {
        conn.execute(
            "INSERT INTO migration_meta(key, value, updated_at) VALUES (?1, ?2, ?3)",
            params!["migrate_agent_provider_tables_v1", "done", now_rfc3339()],
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_is_system_column_when_v1_migration_already_ran() {
        let conn = Connection::open_in_memory().expect("open db");
        conn.execute_batch(
            r#"
            CREATE TABLE migration_meta(
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL,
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
            INSERT INTO migration_meta(key, value, updated_at)
            VALUES ('migrate_agent_provider_tables_v1', 'done', '2026-05-04T00:00:00Z');
            "#,
        )
        .expect("old schema");

        run_agent_provider_tables_migration_once(&conn).expect("migration");

        let has_is_system: i64 = conn
            .query_row(
                "SELECT COUNT(1) FROM pragma_table_info('agent_providers') WHERE name = 'is_system'",
                [],
                |row| row.get(0),
            )
            .expect("pragma");
        assert_eq!(has_is_system, 1);
    }
}
