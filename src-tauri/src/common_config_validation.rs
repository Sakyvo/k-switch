//! 通用配置的路径感知校验
//!
//! 硬性拒绝只保留两类：语法无效，以及通用配置写入了明确属于服务商路由配置的路径。
//! 内容里直接嵌了私钥材料也仍然拒绝。

use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::app_config::AppType;
use crate::layered_config::routing_paths;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConfigIssue {
    /// 字段路径；不含任何配置值
    pub path: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ValidationOutcome {
    /// 必须拒绝保存
    pub errors: Vec<ConfigIssue>,
}

/// 解析并分级校验一段通用配置
pub fn classify_common_config(app: &AppType, content: &str) -> Result<ValidationOutcome> {
    if content.trim().is_empty() {
        return Ok(ValidationOutcome::default());
    }

    let value: Value = match app {
        AppType::Codex => serde_json::to_value(toml::from_str::<toml::Value>(content)?)?,
        _ => serde_json::from_str(content)?,
    };

    let mut outcome = ValidationOutcome::default();
    walk(app, &value, "", &mut outcome);
    Ok(outcome)
}

fn walk(app: &AppType, value: &Value, path: &str, outcome: &mut ValidationOutcome) {
    let Some(map) = value.as_object() else { return };

    for (key, child) in map {
        let child_path = if path.is_empty() {
            key.clone()
        } else {
            format!("{path}.{key}")
        };

        if is_routing_violation(app, &child_path) || carries_private_key_material(child) {
            outcome.errors.push(ConfigIssue { path: child_path });
            continue;
        }

        walk(app, child, &child_path, outcome);
    }
}

/// 通用配置写入了该应用声明的路由路径
fn is_routing_violation(app: &AppType, path: &str) -> bool {
    routing_paths(app)
        .iter()
        .any(|routing| *routing == path || path.starts_with(&format!("{routing}.")))
}

/// 内容里直接嵌了私钥材料。这是按内容判断，与「名字像密钥」的启发式无关，仍然拒绝。
fn carries_private_key_material(value: &Value) -> bool {
    value
        .as_str()
        .is_some_and(|text| text.contains("-----BEGIN ") && text.contains("PRIVATE KEY-----"))
}
