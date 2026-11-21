use crate::database::{lock_conn, Database};
use crate::error::AppError;
use crate::provider::CommonConfigProfile;
use rusqlite::params;

impl Database {
    const NEW_PROVIDER_COMMON_CONFIG_ENABLED_KEY: &'static str =
        "new_provider_common_config_enabled";

    pub fn new_provider_common_config_profile_key(app_type: &str) -> String {
        format!("new_provider_common_config_profile_{app_type}")
    }

    pub fn get_new_provider_common_config_policy(
        &self,
    ) -> Result<crate::provider::NewProviderCommonConfigPolicy, AppError> {
        let defaults = crate::provider::NewProviderCommonConfigPolicy::default();
        let enabled = self
            .get_setting(Self::NEW_PROVIDER_COMMON_CONFIG_ENABLED_KEY)?
            .map(|value| matches!(value.as_str(), "true" | "1"))
            .unwrap_or(true);
        let profile_id = |app_type: &str, fallback: &str| -> Result<String, AppError> {
            Ok(self
                .get_setting(&Self::new_provider_common_config_profile_key(app_type))?
                .filter(|value| !value.trim().is_empty())
                .unwrap_or_else(|| fallback.to_string()))
        };

        Ok(crate::provider::NewProviderCommonConfigPolicy {
            enabled,
            claude_profile_id: profile_id("claude", &defaults.claude_profile_id)?,
            codex_profile_id: profile_id("codex", &defaults.codex_profile_id)?,
            gemini_profile_id: profile_id("gemini", &defaults.gemini_profile_id)?,
        })
    }

    pub fn save_new_provider_common_config_policy(
        &self,
        policy: &crate::provider::NewProviderCommonConfigPolicy,
    ) -> Result<(), AppError> {
        let mut conn = lock_conn!(self.conn);
        let transaction = conn
            .transaction()
            .map_err(|error| AppError::Database(error.to_string()))?;
        let entries = [
            (
                Self::NEW_PROVIDER_COMMON_CONFIG_ENABLED_KEY.to_string(),
                policy.enabled.to_string(),
            ),
            (
                Self::new_provider_common_config_profile_key("claude"),
                policy.claude_profile_id.clone(),
            ),
            (
                Self::new_provider_common_config_profile_key("codex"),
                policy.codex_profile_id.clone(),
            ),
            (
                Self::new_provider_common_config_profile_key("gemini"),
                policy.gemini_profile_id.clone(),
            ),
        ];
        for (key, value) in entries {
            transaction
                .execute(
                    "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
                    params![key, value],
                )
                .map_err(|error| AppError::Database(error.to_string()))?;
        }
        transaction
            .commit()
            .map_err(|error| AppError::Database(error.to_string()))
    }

    pub fn list_common_config_profiles(
        &self,
        app_type: &str,
    ) -> Result<Vec<CommonConfigProfile>, AppError> {
        self.list_common_config_profiles_by_kind(app_type, None)
    }

    /// 按类型过滤档案列表；kind=None 返回全部。
    pub fn list_common_config_profiles_by_kind(
        &self,
        app_type: &str,
        kind: Option<&str>,
    ) -> Result<Vec<CommonConfigProfile>, AppError> {
        let conn = lock_conn!(self.conn);
        let (sql, params_vec): (&str, Vec<Box<dyn rusqlite::types::ToSql>>) = match kind {
            Some(k) => (
                "SELECT id, app_type, name, content, is_default, kind, created_at, updated_at
                 FROM common_config_profiles
                 WHERE app_type = ?1 AND kind = ?2
                 ORDER BY is_default DESC, name COLLATE NOCASE, id",
                vec![Box::new(app_type.to_string()), Box::new(k.to_string())],
            ),
            None => (
                "SELECT id, app_type, name, content, is_default, kind, created_at, updated_at
                 FROM common_config_profiles
                 WHERE app_type = ?1
                 ORDER BY is_default DESC, kind, name COLLATE NOCASE, id",
                vec![Box::new(app_type.to_string())],
            ),
        };
        let mut statement = conn
            .prepare(sql)
            .map_err(|error| AppError::Database(error.to_string()))?;
        let params_refs: Vec<&dyn rusqlite::types::ToSql> =
            params_vec.iter().map(|p| p.as_ref()).collect();
        let profiles = statement
            .query_map(params_refs.as_slice(), |row| {
                Ok(CommonConfigProfile {
                    id: row.get(0)?,
                    app_type: row.get(1)?,
                    name: row.get(2)?,
                    content: row.get(3)?,
                    is_default: row.get(4)?,
                    kind: row.get(5)?,
                    created_at: row.get(6)?,
                    updated_at: row.get(7)?,
                })
            })
            .map_err(|error| AppError::Database(error.to_string()))?;

        profiles
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| AppError::Database(error.to_string()))
    }

    pub fn get_common_config_profile(
        &self,
        app_type: &str,
        id: &str,
    ) -> Result<Option<CommonConfigProfile>, AppError> {
        let conn = lock_conn!(self.conn);
        let result = conn.query_row(
            "SELECT id, app_type, name, content, is_default, kind, created_at, updated_at
             FROM common_config_profiles WHERE id = ?1 AND app_type = ?2",
            params![id, app_type],
            |row| {
                Ok(CommonConfigProfile {
                    id: row.get(0)?,
                    app_type: row.get(1)?,
                    name: row.get(2)?,
                    content: row.get(3)?,
                    is_default: row.get(4)?,
                    kind: row.get(5)?,
                    created_at: row.get(6)?,
                    updated_at: row.get(7)?,
                })
            },
        );
        match result {
            Ok(profile) => Ok(Some(profile)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(error) => Err(AppError::Database(error.to_string())),
        }
    }

    pub fn create_common_config_profile(
        &self,
        app_type: &str,
        content: &str,
    ) -> Result<CommonConfigProfile, AppError> {
        self.create_common_config_profile_with_kind(app_type, content, "global")
    }

    /// 创建指定类型的档案（global 或 provider）。
    pub fn create_common_config_profile_with_kind(
        &self,
        app_type: &str,
        content: &str,
        kind: &str,
    ) -> Result<CommonConfigProfile, AppError> {
        let mut conn = lock_conn!(self.conn);
        let transaction = conn
            .transaction()
            .map_err(|error| AppError::Database(error.to_string()))?;
        let profile = Self::create_common_config_profile_with_kind_on_tx(
            &transaction,
            app_type,
            content,
            kind,
            None,
        )?;
        transaction
            .commit()
            .map_err(|error| AppError::Database(error.to_string()))?;
        Ok(profile)
    }

    /// 创建迁移档案，可指定预制 id（迁移整事务版本）。name 仍由 `new-config-N` 避免冲突产生。
    pub(crate) fn create_common_config_profile_with_id_on_tx(
        transaction: &rusqlite::Transaction<'_>,
        app_type: &str,
        content: &str,
        preset_id: Option<&str>,
    ) -> Result<CommonConfigProfile, AppError> {
        Self::create_common_config_profile_with_kind_on_tx(
            transaction,
            app_type,
            content,
            "global",
            preset_id,
        )
    }

    pub(crate) fn create_common_config_profile_with_kind_on_tx(
        transaction: &rusqlite::Transaction<'_>,
        app_type: &str,
        content: &str,
        kind: &str,
        preset_id: Option<&str>,
    ) -> Result<CommonConfigProfile, AppError> {
        let mut suffix = 1;
        let name = loop {
            let candidate = if suffix == 1 {
                "new-config".to_string()
            } else {
                format!("new-config-{suffix}")
            };
            let exists: bool = transaction
                .query_row(
                    "SELECT EXISTS(
                        SELECT 1 FROM common_config_profiles
                        WHERE app_type = ?1 AND name = ?2 COLLATE NOCASE
                    )",
                    params![app_type, candidate],
                    |row| row.get(0),
                )
                .map_err(|error| AppError::Database(error.to_string()))?;
            if !exists {
                break candidate;
            }
            suffix += 1;
        };

        let now = chrono::Utc::now().timestamp();
        let id = preset_id
            .map(|s| s.to_string())
            .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
        let profile = CommonConfigProfile {
            id,
            app_type: app_type.to_string(),
            name,
            content: content.to_string(),
            is_default: false,
            kind: kind.to_string(),
            created_at: now,
            updated_at: now,
        };
        transaction
            .execute(
                "INSERT INTO common_config_profiles
                 (id, app_type, name, content, is_default, kind, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, 0, ?5, ?6, ?7)",
                params![
                    profile.id,
                    profile.app_type,
                    profile.name,
                    profile.content,
                    profile.kind,
                    profile.created_at,
                    profile.updated_at,
                ],
            )
            .map_err(|error| AppError::Database(error.to_string()))?;
        Ok(profile)
    }

    pub fn update_common_config_profile(
        &self,
        app_type: &str,
        id: &str,
        name: &str,
        content: &str,
    ) -> Result<CommonConfigProfile, AppError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(AppError::InvalidInput(
                "Common-config profile name cannot be empty".to_string(),
            ));
        }

        let mut conn = lock_conn!(self.conn);
        let transaction = conn
            .transaction()
            .map_err(|error| AppError::Database(error.to_string()))?;
        let mut profile = transaction
            .query_row(
                "SELECT id, app_type, name, content, is_default, kind, created_at, updated_at
                 FROM common_config_profiles WHERE id = ?1 AND app_type = ?2",
                params![id, app_type],
                |row| {
                    Ok(CommonConfigProfile {
                        id: row.get(0)?,
                        app_type: row.get(1)?,
                        name: row.get(2)?,
                        content: row.get(3)?,
                        is_default: row.get(4)?,
                        kind: row.get(5)?,
                        created_at: row.get(6)?,
                        updated_at: row.get(7)?,
                    })
                },
            )
            .map_err(|error| match error {
                rusqlite::Error::QueryReturnedNoRows => {
                    AppError::InvalidInput("Common-config profile does not exist".to_string())
                }
                other => AppError::Database(other.to_string()),
            })?;

        if profile.is_default && name != profile.name {
            return Err(AppError::InvalidInput(
                "The default common-config profile cannot be renamed".to_string(),
            ));
        }
        let name_exists: bool = transaction
            .query_row(
                "SELECT EXISTS(
                    SELECT 1 FROM common_config_profiles
                    WHERE app_type = ?1 AND name = ?2 COLLATE NOCASE AND id <> ?3
                )",
                params![app_type, name, id],
                |row| row.get(0),
            )
            .map_err(|error| AppError::Database(error.to_string()))?;
        if name_exists {
            return Err(AppError::InvalidInput(
                "A common-config profile with this name already exists".to_string(),
            ));
        }

        profile.name = name.to_string();
        profile.content = content.to_string();
        profile.updated_at = chrono::Utc::now().timestamp();
        transaction
            .execute(
                "UPDATE common_config_profiles
                 SET name = ?1, content = ?2, updated_at = ?3
                 WHERE id = ?4 AND app_type = ?5",
                params![
                    profile.name,
                    profile.content,
                    profile.updated_at,
                    profile.id,
                    profile.app_type,
                ],
            )
            .map_err(|error| AppError::Database(error.to_string()))?;
        transaction
            .commit()
            .map_err(|error| AppError::Database(error.to_string()))?;
        Ok(profile)
    }

    pub fn replace_common_config_profile_content_for_migration(
        &self,
        app_type: &str,
        id: &str,
        content: &str,
    ) -> Result<(), AppError> {
        let conn = lock_conn!(self.conn);
        Self::replace_common_config_profile_content_for_migration_on_conn(
            &conn, app_type, id, content,
        )
    }

    pub(crate) fn replace_common_config_profile_content_for_migration_on_conn(
        conn: &rusqlite::Connection,
        app_type: &str,
        id: &str,
        content: &str,
    ) -> Result<(), AppError> {
        let updated_at = chrono::Utc::now().timestamp();
        conn.execute(
            "UPDATE common_config_profiles
             SET content = ?1, updated_at = ?2
             WHERE app_type = ?3 AND id = ?4",
            params![content, updated_at, app_type, id],
        )
        .map_err(|error| AppError::Database(error.to_string()))?;
        Ok(())
    }

    pub fn delete_common_config_profile(&self, app_type: &str, id: &str) -> Result<(), AppError> {
        let mut conn = lock_conn!(self.conn);
        let transaction = conn
            .transaction()
            .map_err(|error| AppError::Database(error.to_string()))?;
        let is_default: bool = transaction
            .query_row(
                "SELECT is_default FROM common_config_profiles
                 WHERE id = ?1 AND app_type = ?2",
                params![id, app_type],
                |row| row.get(0),
            )
            .map_err(|error| match error {
                rusqlite::Error::QueryReturnedNoRows => {
                    AppError::InvalidInput("Common-config profile does not exist".to_string())
                }
                other => AppError::Database(other.to_string()),
            })?;
        if is_default {
            return Err(AppError::InvalidInput(
                "The default common-config profile cannot be deleted".to_string(),
            ));
        }

        let provider_reference_exists: bool = transaction
            .query_row(
                "SELECT EXISTS(
                    SELECT 1 FROM providers
                    WHERE app_type = ?1 AND (common_config_profile_id = ?2 OR provider_common_config_profile_id = ?2)
                )",
                params![app_type, id],
                |row| row.get(0),
            )
            .map_err(|error| AppError::Database(error.to_string()))?;
        let policy_reference_exists: bool = transaction
            .query_row(
                "SELECT EXISTS(
                    SELECT 1 FROM settings WHERE key = ?1 AND value = ?2
                )",
                params![Self::new_provider_common_config_profile_key(app_type), id],
                |row| row.get(0),
            )
            .map_err(|error| AppError::Database(error.to_string()))?;
        if provider_reference_exists || policy_reference_exists {
            return Err(AppError::InvalidInput(
                "The common-config profile is still referenced".to_string(),
            ));
        }

        transaction
            .execute(
                "DELETE FROM common_config_profiles WHERE id = ?1 AND app_type = ?2",
                params![id, app_type],
            )
            .map_err(|error| AppError::Database(error.to_string()))?;
        transaction
            .commit()
            .map_err(|error| AppError::Database(error.to_string()))?;
        Ok(())
    }
}
