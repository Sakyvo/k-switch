//! 通用配置档案的模板语义
//!
//! `default` 是磁盘实时视图，Lite 不保存它的内容；自建档案是 Lite 保存的可复用模板，
//! 只有明确应用时才写入磁盘，写入后 `default` 立即跟随，不保留隐藏旧副本。

use std::sync::Arc;

use anyhow::{anyhow, Result};

use crate::app_config::AppType;
use crate::database::Database;
use crate::layered_config::{
    read_live_common_config, read_live_provider_common_config, render_config_text,
    save_live_common_config, save_live_provider_common_config, split_config_text,
};
use crate::provider::CommonConfigProfile;

/// 列出该应用的全部档案；`default` 的内容取自磁盘实时视图
///
/// kind 为 Some("provider") 时只返回服务商通用档案（仅 Codex），
/// 其 default 内容来自激活供应商路由表的非身份键实时视图。
pub fn list_profiles_with_live_default(
    db: &Arc<Database>,
    app: &AppType,
) -> Result<Vec<CommonConfigProfile>> {
    list_profiles_with_live_default_by_kind(db, app, None)
}

/// 按类型列出档案；`default` 的内容取自磁盘实时视图。
///
/// kind=None（全部档案）时，每个 default 按其自身 kind 取对应实时视图，
/// 不能用一个全局视图覆盖所有 default（否则供应商 default 会被塞进全局内容）。
pub fn list_profiles_with_live_default_by_kind(
    db: &Arc<Database>,
    app: &AppType,
    kind: Option<&str>,
) -> Result<Vec<CommonConfigProfile>> {
    let mut profiles = db.list_common_config_profiles_by_kind(app.as_str(), kind)?;
    for profile in profiles.iter_mut() {
        if profile.is_default {
            let live = if profile.kind == "provider" {
                read_live_provider_common_config(app)?
            } else {
                read_live_common_config(app)?
            };
            profile.content = render_config_text(app, &live)?;
        }
    }
    Ok(profiles)
}

/// 明确把一个档案应用到磁盘
///
/// 全局档案：只改写通用部分，供应商路由配置原样保留。
/// 供应商档案：把档案内容合并进激活供应商的 `[model_providers.<active>]`（档案值覆盖同名键）。
/// 应用成功后 `default` 即为该内容。
pub fn apply_profile_to_disk(db: &Arc<Database>, app: &AppType, profile_id: &str) -> Result<()> {
    let profile = db
        .get_common_config_profile(app.as_str(), profile_id)?
        .ok_or_else(|| anyhow!("Common-config profile not found: {profile_id}"))?;

    if profile.is_default {
        // `default` 本身就是磁盘视图，应用它没有任何变化
        return Ok(());
    }

    if profile.kind == "provider" {
        let value = parse_config_text(app, &profile.content)?;
        save_live_provider_common_config(app, &value)
    } else {
        let value = parse_config_text(app, &profile.content)?;
        save_live_common_config(app, &value)
    }
}

pub(crate) fn parse_config_text(app: &AppType, text: &str) -> Result<serde_json::Value> {
    if text.trim().is_empty() {
        return Ok(serde_json::Value::Object(serde_json::Map::new()));
    }
    // 用分层拆分的同源解析器,保序、不拖错序,与 read_live_common_config 同源同字
    Ok(split_config_text(app, text)
        .map_err(|error| anyhow!("{error}"))?
        .common)
}

/// 保存 `default` 后的返回值:名字仍是锁定名,内容与读盘渲染一致,供前端同步回填草稿。
/// 服务商 default 的内容来自激活路由表非身份键的实时视图。
pub fn default_profile_live_view(
    app: &AppType,
    profile: &CommonConfigProfile,
) -> Result<CommonConfigProfile> {
    let live = if profile.kind == "provider" {
        read_live_provider_common_config(app)?
    } else {
        read_live_common_config(app)?
    };
    let live_text = render_config_text(app, &live)?;
    Ok(CommonConfigProfile {
        id: profile.id.clone(),
        app_type: profile.app_type.clone(),
        name: profile.name.clone(),
        content: live_text,
        is_default: true,
        kind: profile.kind.clone(),
        created_at: profile.created_at,
        updated_at: profile.updated_at,
    })
}

/// 应用失败时不留下半写状态：先备份磁盘原文，写入失败即还原
pub fn apply_profile_to_disk_transactional(
    db: &Arc<Database>,
    app: &AppType,
    profile_id: &str,
) -> Result<()> {
    let Some(path) = crate::layered_config::live_config_path(app) else {
        return apply_profile_to_disk(db, app, profile_id);
    };
    let backup = std::fs::read(&path).ok();

    match apply_profile_to_disk(db, app, profile_id) {
        Ok(()) => Ok(()),
        Err(error) => {
            match backup {
                Some(bytes) => {
                    if let Err(restore_error) = crate::config::atomic_write(&path, &bytes) {
                        log::error!("Failed to restore harness config after a failed apply: {restore_error}");
                    }
                }
                None => {
                    let _ = std::fs::remove_file(&path);
                }
            }
            Err(error)
        }
    }
}
