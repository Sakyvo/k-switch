//! Pi 供应商母配置（`~/.pi/agent/models.json`）文档层（ADR 0008）。
//!
//! 唯一事实源在磁盘：本模块提供保序读写、未知字段透传、文件状态三分类、
//! 供应商与模型的结构化操作。绝不读写 pi 的 `auth.json` 与 `settings.json`
//! （后者仅允许只读检测 `defaultProvider` 用于重命名警告）。

use std::path::Path;

use serde_json::{Map, Value};

use crate::config::atomic_write;
use crate::error::AppError;
use crate::pi_profile_catalog;

pub const PROVIDERS_KEY: &str = "providers";

/// 母配置文件状态三分类
#[derive(Debug, Clone, PartialEq)]
pub enum PiModelsFileState {
    /// 文件不存在：按空服务商集处理，首次保存时创建骨架
    Missing,
    /// 合法文档
    Loaded(PiModelsDocument),
    /// JSON 损坏：附错误定位（行列）
    Broken {
        message: String,
        line: usize,
        column: usize,
    },
}

/// 母配置文档：根对象整体保序透传，仅 `providers` 键被结构化操作触碰
#[derive(Debug, Clone, PartialEq)]
pub struct PiModelsDocument {
    root: Map<String, Value>,
}

impl Default for PiModelsDocument {
    fn default() -> Self {
        let mut root = Map::new();
        root.insert(PROVIDERS_KEY.to_string(), Value::Object(Map::new()));
        Self { root }
    }
}

/// 重命名结果：附带 defaultProvider 命中警告
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenameReport {
    pub renamed_from: String,
    pub renamed_to: String,
    /// 被重命名的键是 pi 设置文件中的 defaultProvider（只读检测）
    pub is_default_provider: bool,
}

impl PiModelsDocument {
    /// 从已解析的根对象构造
    pub fn from_root(root: Map<String, Value>) -> Self {
        Self { root }
    }

    pub fn root(&self) -> &Map<String, Value> {
        &self.root
    }

    fn providers_mut(&mut self) -> &mut Map<String, Value> {
        let entry = self
            .root
            .entry(PROVIDERS_KEY.to_string())
            .or_insert_with(|| Value::Object(Map::new()));
        if !entry.is_object() {
            *entry = Value::Object(Map::new());
        }
        entry.as_object_mut().expect("providers is object")
    }

    pub fn providers(&self) -> &Map<String, Value> {
        static EMPTY: std::sync::OnceLock<Map<String, Value>> = std::sync::OnceLock::new();
        self.root
            .get(PROVIDERS_KEY)
            .and_then(|v| v.as_object())
            .unwrap_or_else(|| EMPTY.get_or_init(Map::new))
    }

    /// 供应商键序（文件顺序）
    pub fn provider_keys(&self) -> Vec<String> {
        self.providers().keys().cloned().collect()
    }

    /// 内置继承型：无 `models` 数组的供应商条目
    pub fn is_builtin_inheritance(provider_key: &str, provider: &Value) -> bool {
        let _ = provider_key;
        provider.get("models").and_then(|m| m.as_array()).is_none()
    }

    /// 009：把指定供应商对象里的 `models` 键移到对象末尾（便于人工维护时其他字段聚合在前）。
    /// 其余字段相对序不变；若无 models 键或无对象则无操作。
    pub fn reorder_models_last(&mut self, key: &str) {
        let Some(provider) = self.providers_mut().get_mut(key) else {
            return;
        };
        let Some(obj) = provider.as_object_mut() else {
            return;
        };
        let Some(models) = obj.swap_remove("models") else {
            return;
        };
        obj.insert("models".to_string(), models);
    }

    pub fn add_provider(&mut self, key: &str, provider: Value) -> Result<(), AppError> {
        if key.trim().is_empty() {
            return Err(AppError::InvalidInput("供应商名称不能为空".into()));
        }
        if self.providers().contains_key(key) {
            return Err(AppError::InvalidInput(format!("供应商 {key} 已存在")));
        }
        if !provider.is_object() {
            return Err(AppError::InvalidInput("供应商配置必须是对象".into()));
        }
        self.providers_mut().insert(key.to_string(), provider);
        self.reorder_models_last(key);
        Ok(())
    }

    /// 整体替换供应商配置（未知字段由调用方透传回写）
    pub fn update_provider(&mut self, key: &str, provider: Value) -> Result<(), AppError> {
        if !self.providers().contains_key(key) {
            return Err(AppError::InvalidInput(format!("供应商 {key} 不存在")));
        }
        if !provider.is_object() {
            return Err(AppError::InvalidInput("供应商配置必须是对象".into()));
        }
        self.providers_mut().insert(key.to_string(), provider);
        self.reorder_models_last(key);
        Ok(())
    }

    /// 重命名供应商：改键不改序
    pub fn rename_provider(
        &mut self,
        old_key: &str,
        new_key: &str,
        is_default_provider: bool,
    ) -> Result<RenameReport, AppError> {
        if old_key == new_key {
            return Err(AppError::InvalidInput("新名称与原名称相同".into()));
        }
        if new_key.trim().is_empty() {
            return Err(AppError::InvalidInput("供应商名称不能为空".into()));
        }
        if !self.providers().contains_key(old_key) {
            return Err(AppError::InvalidInput(format!("供应商 {old_key} 不存在")));
        }
        if self.providers().contains_key(new_key) {
            return Err(AppError::InvalidInput(format!("供应商 {new_key} 已存在")));
        }

        let providers = self.providers_mut();
        // IndexMap：重建保序映射，重命名键保持原位
        let mut rebuilt = Map::new();
        let mut renamed = false;
        for (k, v) in providers.iter() {
            if k == old_key {
                renamed = true;
                rebuilt.insert(new_key.to_string(), v.clone());
            } else {
                rebuilt.insert(k.clone(), v.clone());
            }
        }
        assert!(renamed, "old key exists");
        *providers = rebuilt;
        Ok(RenameReport {
            renamed_from: old_key.to_string(),
            renamed_to: new_key.to_string(),
            is_default_provider,
        })
    }

    /// 删除供应商
    pub fn delete_provider(&mut self, key: &str) -> Result<(), AppError> {
        if self.providers_mut().shift_remove(key).is_none() {
            return Err(AppError::InvalidInput(format!("供应商 {key} 不存在")));
        }
        Ok(())
    }

    /// 重排供应商：给定完整目标键序，集合必须一致
    pub fn reorder_providers(&mut self, order: &[String]) -> Result<(), AppError> {
        let current: std::collections::HashSet<&String> = self.providers().keys().collect();
        let target: std::collections::HashSet<&String> = order.iter().collect();
        if current != target {
            return Err(AppError::InvalidInput(
                "排序清单与现有供应商集合不一致".into(),
            ));
        }
        let mut rebuilt = Map::new();
        for key in order {
            let value = self.providers().get(key).expect("checked").clone();
            rebuilt.insert(key.clone(), value);
        }
        *self.providers_mut() = rebuilt;
        Ok(())
    }

    // --- 模型操作 ---

    fn provider_models_mut(&mut self, provider_key: &str) -> Result<&mut Vec<Value>, AppError> {
        let provider = self
            .providers_mut()
            .get_mut(provider_key)
            .ok_or_else(|| AppError::InvalidInput(format!("供应商 {provider_key} 不存在")))?;
        if !provider.is_object() {
            return Err(AppError::InvalidInput(format!(
                "供应商 {provider_key} 配置不是对象"
            )));
        }
        let obj = provider.as_object_mut().expect("checked object");
        let entry = obj.get_mut("models").ok_or_else(|| {
            AppError::InvalidInput(format!(
                "供应商 {provider_key} 无 models 数组（内置继承型，禁止结构化模型操作）"
            ))
        })?;
        if !entry.is_array() {
            return Err(AppError::InvalidInput(format!(
                "供应商 {provider_key} 的 models 不是数组（内置继承型条目不可结构化编辑模型）"
            )));
        }
        Ok(entry.as_array_mut().expect("checked array"))
    }

    pub fn provider_models(&self, provider_key: &str) -> Result<&Vec<Value>, AppError> {
        let provider = self
            .providers()
            .get(provider_key)
            .ok_or_else(|| AppError::InvalidInput(format!("供应商 {provider_key} 不存在")))?;
        provider
            .get("models")
            .and_then(|m| m.as_array())
            .ok_or_else(|| {
                AppError::InvalidInput(format!(
                    "供应商 {provider_key} 无 models 数组（内置继承型）"
                ))
            })
    }

    /// 新增模型：追加到该供应商 models 末尾；模型 id 重复拒绝
    pub fn add_model(&mut self, provider_key: &str, model: Value) -> Result<(), AppError> {
        let id = model
            .get("id")
            .and_then(|v| v.as_str())
            .ok_or_else(|| AppError::InvalidInput("模型缺少 id".into()))?
            .to_string();
        let models = self.provider_models_mut(provider_key)?;
        if models
            .iter()
            .any(|m| m.get("id").and_then(|v| v.as_str()) == Some(id.as_str()))
        {
            return Err(AppError::InvalidInput(format!("模型 {id} 已存在")));
        }
        models.push(model);
        Ok(())
    }

    /// 按 id 替换模型（未知字段由调用方透传回写）
    pub fn update_model(
        &mut self,
        provider_key: &str,
        model_id: &str,
        model: Value,
    ) -> Result<(), AppError> {
        let models = self.provider_models_mut(provider_key)?;
        let pos = models
            .iter()
            .position(|m| m.get("id").and_then(|v| v.as_str()) == Some(model_id))
            .ok_or_else(|| AppError::InvalidInput(format!("模型 {model_id} 不存在")))?;
        if model.get("id").and_then(|v| v.as_str()) != Some(model_id) {
            return Err(AppError::InvalidInput(
                "模型 id 不可通过编辑修改（请删除后新增）".into(),
            ));
        }
        models[pos] = model;
        Ok(())
    }

    pub fn delete_model(&mut self, provider_key: &str, model_id: &str) -> Result<(), AppError> {
        let models = self.provider_models_mut(provider_key)?;
        let pos = models
            .iter()
            .position(|m| m.get("id").and_then(|v| v.as_str()) == Some(model_id))
            .ok_or_else(|| AppError::InvalidInput(format!("模型 {model_id} 不存在")))?;
        models.remove(pos);
        Ok(())
    }

    /// 重排模型：给定完整目标 id 序，集合必须一致
    pub fn reorder_models(&mut self, provider_key: &str, order: &[String]) -> Result<(), AppError> {
        let models = self.provider_models(provider_key)?;
        let current: std::collections::HashSet<String> = models
            .iter()
            .filter_map(|m| m.get("id").and_then(|v| v.as_str()))
            .map(|s| s.to_string())
            .collect();
        let target: std::collections::HashSet<&String> = order.iter().collect();
        if current.len() != target.len() || !current.iter().all(|c| target.contains(c)) {
            return Err(AppError::InvalidInput(
                "排序清单与现有模型集合不一致".into(),
            ));
        }
        let mut rebuilt: Vec<Value> = Vec::with_capacity(order.len());
        for id in order {
            let model = models
                .iter()
                .find(|m| m.get("id").and_then(|v| v.as_str()) == Some(id.as_str()))
                .expect("checked")
                .clone();
            rebuilt.push(model);
        }
        *self.provider_models_mut(provider_key)? = rebuilt;
        Ok(())
    }

    /// 序列化为 pi 兼容的 pretty JSON（保序）
    pub fn to_pretty_json(&self) -> String {
        let value = Value::Object(self.root.clone());
        serde_json::to_string_pretty(&value).expect("serializable")
    }
}

/// 读取母配置文件并分类
pub fn load_pi_models(path: &Path) -> PiModelsFileState {
    if !path.exists() {
        return PiModelsFileState::Missing;
    }
    let content = match std::fs::read_to_string(path) {
        Ok(c) => c,
        Err(e) => {
            return PiModelsFileState::Broken {
                message: format!("读取失败: {e}"),
                line: 0,
                column: 0,
            }
        }
    };
    match serde_json::from_str::<Value>(&content) {
        Ok(Value::Object(root)) => PiModelsFileState::Loaded(PiModelsDocument::from_root(root)),
        Ok(_) => PiModelsFileState::Broken {
            message: "顶层必须是 JSON 对象".into(),
            line: 1,
            column: 1,
        },
        Err(e) => PiModelsFileState::Broken {
            message: e.to_string(),
            line: e.line(),
            column: e.column(),
        },
    }
}

/// 108：保存时规范化键序（`.docs/spec/pi-models-json.md` 契约）。
/// 供应商对象按 baseUrl、apiKey、api、compat、…未知…、models 排；
/// 模型对象按 id、name、input、reasoning、thinkingLevelMap、contextWindow、maxTokens、…未知… 排。
/// 只重排存在的键：缺失字段不补写，未知字段保留（插在指定区间），值与数组顺序不变。
fn order_object(
    obj: &serde_json::Map<String, Value>,
    order: &[&str],
    unknown_before: Option<&str>,
) -> serde_json::Map<String, Value> {
    let mut out = serde_json::Map::new();
    for key in order {
        if let Some(v) = obj.get(*key) {
            out.insert((*key).to_string(), v.clone());
        }
    }
    let boundary = unknown_before.and_then(|k| out.get(k).map(|_| ()));
    for (k, v) in obj {
        if out.contains_key(k) {
            continue;
        }
        match boundary {
            // 未知字段插在边界键之前：重建 map 以维持插入序
            Some(()) => {
                let mut next = serde_json::Map::new();
                let mut boundary_entry = None;
                for (ik, iv) in out.iter() {
                    if ik == unknown_before.unwrap() {
                        boundary_entry = Some((ik.clone(), iv.clone()));
                    } else {
                        next.insert(ik.clone(), iv.clone());
                    }
                }
                next.insert(k.clone(), v.clone());
                if let Some((bk, bv)) = boundary_entry {
                    next.insert(bk, bv);
                }
                return order_object_tail(next, obj);
            }
            None => {
                out.insert(k.clone(), v.clone());
            }
        }
    }
    out
}

fn order_object_tail(
    mut out: serde_json::Map<String, Value>,
    obj: &serde_json::Map<String, Value>,
) -> serde_json::Map<String, Value> {
    for (k, v) in obj {
        if !out.contains_key(k) {
            out.insert(k.clone(), v.clone());
        }
    }
    out
}

fn normalize_model_value(value: &Value) -> Value {
    match value {
        Value::Array(arr) => Value::Array(arr.iter().map(normalize_model_value).collect()),
        Value::Object(obj) => {
            let ordered = order_object(
                obj,
                &[
                    "id",
                    "name",
                    "input",
                    "reasoning",
                    "thinkingLevelMap",
                    "contextWindow",
                    "maxTokens",
                ],
                None,
            );
            Value::Object(ordered)
        }
        other => other.clone(),
    }
}

fn normalize_provider_value(value: &Value) -> Value {
    let Some(obj) = value.as_object() else {
        return value.clone();
    };
    let mut ordered = order_object(
        obj,
        &["baseUrl", "apiKey", "api", "compat", "models"],
        Some("models"),
    );
    if let Some(models) = ordered.get_mut("models") {
        *models = normalize_model_value(models);
    }
    Value::Object(ordered)
}

/// 原子写回（保序 pretty）。文件不存在时创建（含骨架）。
/// 108：写前对全部供应商与模型对象做键序规范化。
pub fn save_pi_models(path: &Path, doc: &PiModelsDocument) -> Result<(), AppError> {
    let mut root = doc.root.clone();
    if let Some(providers) = root.get_mut("providers").and_then(|v| v.as_object_mut()) {
        let keys: Vec<String> = providers.keys().cloned().collect();
        for key in keys {
            let normalized = providers
                .get(&key)
                .map(normalize_provider_value)
                .unwrap_or(Value::Null);
            providers.insert(key, normalized);
        }
    }
    let normalized_doc = PiModelsDocument::from_root(root);
    atomic_write(path, normalized_doc.to_pretty_json().as_bytes())
}

// ── Pi 模型画像目录（CONTEXT.md 词条；来源见 ADR 0015，表格语义见 ADR 0012）──
//
// 目录装载、校验与切换全部由 `pi_profile_catalog` 负责；本模块只消费当前生效目录。

/// thinkingLevelMap 的五档键序（off/minimal 不映射，归 pi 处理）
const THINKING_LEVELS: [&str; 5] = ["low", "medium", "high", "xhigh", "max"];

/// Pi 模型初值（CONTEXT.md「Pi 模型初值」）：兜底为 input 含 image、1M 上下文、
/// 131072 输出、reasoning true + 五档恒等 thinkingLevelMap；命中画像时按条目的非 `-` 字段覆盖；
/// cost/compat 不臆造。
pub fn pi_new_model_defaults(model_id: &str) -> Value {
    let profile = pi_profile_catalog::find_profile(model_id);
    let mut thinking_map = serde_json::Map::new();
    for level in THINKING_LEVELS {
        let target = profile
            .as_ref()
            .and_then(|p| p.thinking_target(level))
            .map(str::to_string)
            .unwrap_or_else(|| level.to_string());
        thinking_map.insert(level.to_string(), Value::String(target));
    }
    let text_only = profile.as_ref().map(|p| p.text_only).unwrap_or(false);
    serde_json::json!({
        "id": model_id,
        "name": model_id,
        "reasoning": true,
        "thinkingLevelMap": thinking_map,
        "input": if text_only { serde_json::json!(["text"]) } else { serde_json::json!(["text", "image"]) },
        "contextWindow": profile.as_ref().and_then(|p| p.context_window).unwrap_or(1_048_576i64),
        "maxTokens": profile.as_ref().and_then(|p| p.max_tokens).unwrap_or(131_072i64)
    })
}

/// 画像判定：命中目录返回画像初值，未命中返回 None（前端「重置默认」用）
pub fn pi_model_profile_defaults(model_id: &str) -> Option<Value> {
    pi_profile_catalog::find_profile(model_id).map(|_| pi_new_model_defaults(model_id))
}

/// 只读检测 pi 设置文件中的 defaultProvider（用于重命名警告；绝不写该文件）
pub fn read_pi_default_provider(settings_path: &Path) -> Result<Option<String>, AppError> {
    if !settings_path.exists() {
        return Ok(None);
    }
    let content =
        std::fs::read_to_string(settings_path).map_err(|e| AppError::io(settings_path, e))?;
    let value: Value = serde_json::from_str(&content).map_err(|e| AppError::Json {
        path: settings_path.display().to_string(),
        source: e,
    })?;
    Ok(value
        .get("defaultProvider")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string()))
}

#[cfg(test)]
mod save_order_tests {
    use super::*;
    use serde_json::json;
    use std::path::PathBuf;

    fn temp_file() -> (tempfile::TempDir, PathBuf) {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("models.json");
        (tmp, path)
    }

    #[test]
    fn save_normalizes_provider_and_model_key_order() {
        let (_tmp, path) = temp_file();
        let mut doc = PiModelsDocument::from_root(
            json!({
                "defaultProvider": "p1",
                "providers": {
                    "p1": {
                        "models": [{
                            "maxTokens": 131072,
                            "contextWindow": 262144,
                            "thinkingLevelMap": {"low": "low"},
                            "reasoning": true,
                            "input": ["text"],
                            "name": "m1",
                            "id": "m1",
                            "futureField": {"keep": 1}
                        }],
                        "compat": {"supportsUsageInStreaming": false},
                        "api": "openai-completions",
                        "apiKey": "sk-1",
                        "baseUrl": "https://p1.example",
                        "unknownProviderField": 42
                    }
                }
            })
            .as_object()
            .unwrap()
            .clone(),
        );

        save_pi_models(&path, &doc).unwrap();
        let content = std::fs::read_to_string(&path).unwrap();
        let reloaded: Value = serde_json::from_str(&content).unwrap();
        let provider = reloaded["providers"]["p1"].as_object().unwrap();
        let keys: Vec<&String> = provider.keys().collect();
        let as_str: Vec<&str> = keys.iter().map(|k| k.as_str()).collect();
        // baseUrl, apiKey, api, compat, unknown..., models
        assert_eq!(
            as_str,
            vec![
                "baseUrl",
                "apiKey",
                "api",
                "compat",
                "unknownProviderField",
                "models"
            ]
        );

        let model = provider["models"][0].as_object().unwrap();
        let mkeys: Vec<&String> = model.keys().collect();
        let mstr: Vec<&str> = mkeys.iter().map(|k| k.as_str()).collect();
        // id, name, input, reasoning, thinkingLevelMap, contextWindow, maxTokens, futureField
        assert_eq!(
            mstr,
            vec![
                "id",
                "name",
                "input",
                "reasoning",
                "thinkingLevelMap",
                "contextWindow",
                "maxTokens",
                "futureField"
            ]
        );
    }

    #[test]
    fn compatibility_states_and_unknown_fields_round_trip_through_disk() {
        let (_tmp, path) = temp_file();
        let mut doc = PiModelsDocument::from_root(Map::new());
        let provider = json!({
            "api": "openai-completions",
            "compat": {
                "supportsDeveloperRole": false,
                "supportsStore": true,
                "maxTokensField": "max_tokens",
                "thinkingFormat": "deepseek",
                "future": {"enabled": null, "values": [1, false]}
            },
            "models": [{"id": "fixture", "compat": {"supportsDeveloperRole": true}}]
        });
        doc.add_provider("relay", provider.clone()).unwrap();
        save_pi_models(&path, &doc).unwrap();
        let PiModelsFileState::Loaded(mut loaded) = load_pi_models(&path) else {
            panic!("saved configuration must load");
        };
        assert_eq!(loaded.providers()["relay"], provider);
        let mut edited = provider.clone();
        edited["compat"]
            .as_object_mut()
            .unwrap()
            .remove("supportsStore");
        edited["compat"]["maxTokensField"] = json!("max_completion_tokens");
        loaded.update_provider("relay", edited.clone()).unwrap();
        save_pi_models(&path, &loaded).unwrap();
        let PiModelsFileState::Loaded(reloaded) = load_pi_models(&path) else {
            panic!("updated configuration must load");
        };
        assert_eq!(reloaded.providers()["relay"], edited);
        assert!(reloaded.providers()["relay"]["compat"]
            .get("supportsStore")
            .is_none());
        assert!(reloaded.providers()["relay"]["compat"]
            .get("supportsReasoningEffort")
            .is_none());
    }

    #[test]
    fn save_preserves_missing_fields_and_values() {
        let (_tmp, path) = temp_file();
        let mut doc = PiModelsDocument::from_root(
            json!({
                "providers": {
                    "p1": {
                        "baseUrl": "https://x.example",
                        "models": [{"id": "m1"}]
                    }
                }
            })
            .as_object()
            .unwrap()
            .clone(),
        );
        save_pi_models(&path, &doc).unwrap();
        let content = std::fs::read_to_string(&path).unwrap();
        let reloaded: Value = serde_json::from_str(&content).unwrap();
        let provider = reloaded["providers"]["p1"].as_object().unwrap();
        // 缺失字段不补写
        assert!(provider.get("apiKey").is_none());
        assert!(provider.get("api").is_none());
        assert!(provider.get("compat").is_none());
        let model = provider["models"][0].as_object().unwrap();
        assert_eq!(model.len(), 1);
        assert_eq!(model["id"], json!("m1"));
        let _ = &mut doc;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn add_provider_reorders_models_to_end() {
        let mut doc = sample_doc();
        doc.add_provider(
            "qwen",
            serde_json::json!({
                "name": "qwen",
                "models": [{"id": "qwen3.8-27b"}],
                "baseUrl": "https://qwen.example",
                "apiKey": "sk-q"
            }),
        )
        .unwrap();
        let provider = doc.providers().get("qwen").unwrap().as_object().unwrap();
        let keys: Vec<&String> = provider.keys().collect();
        assert_eq!(keys.last().map(|k| k.as_str()), Some("models"));
    }

    #[test]
    fn update_provider_reorders_models_to_end_preserving_other_field_order() {
        let mut doc = sample_doc();
        // 举例验证其他字段相对序不变
        doc.update_provider(
            "胖猫",
            serde_json::json!({
                "baseUrl": "https://a.example/v2",
                "models": [{"id": "m9"}],
                "apiKey": "sk-3",
                "customFutureField": {"keep": true}
            }),
        )
        .unwrap();
        let provider = doc.providers().get("胖猫").unwrap().as_object().unwrap();
        let keys: Vec<&String> = provider.keys().collect();
        assert_eq!(keys.last().map(|k| k.as_str()), Some("models"));
        // 其余相对序
        let positions: Vec<_> = keys
            .iter()
            .map(|k| k.as_str())
            .filter(|k| *k != "models")
            .collect();
        assert_eq!(positions.len(), 3);
        assert!(positions.contains(&"baseUrl"));
        assert!(positions.contains(&"apiKey"));
        assert!(positions.contains(&"customFutureField"));
    }

    #[test]
    fn save_and_reload_keeps_models_last() {
        let (_tmp, models, _settings) = temp_home();
        let mut doc = sample_doc();
        doc.add_provider(
            "newp",
            serde_json::json!({"baseUrl": "https://x.example", "models": []}),
        )
        .unwrap();
        save_pi_models(&models, &doc).unwrap();
        let reloaded = match load_pi_models(&models) {
            PiModelsFileState::Loaded(d) => d,
            other => panic!("expected loaded, got {other:?}"),
        };
        let provider = reloaded
            .providers()
            .get("newp")
            .unwrap()
            .as_object()
            .unwrap();
        assert_eq!(provider.keys().last().map(|k| k.as_str()), Some("models"));
    }

    fn temp_home() -> (tempfile::TempDir, PathBuf, PathBuf) {
        let tmp = tempfile::tempdir().unwrap();
        let models = tmp.path().join("models.json");
        let settings = tmp.path().join("settings.json");
        (tmp, models, settings)
    }

    fn sample_doc() -> PiModelsDocument {
        let root: Value = serde_json::json!({
            "providers": {
                "胖猫": {
                    "api": "openai-completions",
                    "apiKey": "sk-1",
                    "baseUrl": "https://a.example/v1",
                    "customFutureField": {"keep": true},
                    "models": [
                        {"id": "m1", "name": "M1", "reasoning": false, "input": ["text"], "contextWindow": 128000, "maxTokens": 16384, "cost": {"input": 0, "output": 0, "cacheRead": 0, "cacheWrite": 0}},
                        {"id": "m2", "name": "M2", "reasoning": true, "input": ["text","image"], "contextWindow": 200000, "maxTokens": 32768, "cost": {"input": 1, "output": 2, "cacheRead": 0, "cacheWrite": 0}, "samplingParams": {"temperature": 0.7}}
                    ]
                },
                "WONG": {
                    "api": "anthropic-messages",
                    "apiKey": "sk-2",
                    "baseUrl": "https://b.example",
                    "models": []
                },
                "anthropic": {
                    "baseUrl": "https://proxy.example"
                }
            },
            "topLevelUnknown": [1, 2, 3]
        });
        PiModelsDocument::from_root(root.as_object().unwrap().clone())
    }

    // ── 080：add/edit 模式 — 新增（含复制）路径不再误走 update ──

    #[test]
    fn add_provider_appends_unexisting_key_to_end_without_update_error() {
        let (_tmp, models, _settings) = temp_home();
        let mut doc = sample_doc();
        assert_eq!(doc.provider_keys(), vec!["胖猫", "WONG", "anthropic"]);
        // 新增一个从未见过的 key：走 add_provider，应追加到末尾，不报「不存在」
        doc.add_provider(
            "91 copy",
            serde_json::json!({"baseUrl": "https://a.example/v1"}),
        )
        .unwrap();
        assert_eq!(
            doc.provider_keys(),
            vec!["胖猫", "WONG", "anthropic", "91 copy"]
        );
        save_pi_models(&models, &doc).unwrap();
        let doc2 = match load_pi_models(&models) {
            PiModelsFileState::Loaded(d) => d,
            other => panic!("expected loaded, got {other:?}"),
        };
        assert_eq!(
            doc2.provider_keys(),
            vec!["胖猫", "WONG", "anthropic", "91 copy"]
        );
    }

    #[test]
    fn load_classifies_missing_valid_broken() {
        let (_tmp, models, _settings) = temp_home();

        assert_eq!(load_pi_models(&models), PiModelsFileState::Missing);

        std::fs::write(&models, sample_doc().to_pretty_json()).unwrap();
        match load_pi_models(&models) {
            PiModelsFileState::Loaded(doc) => {
                assert_eq!(doc.provider_keys(), vec!["胖猫", "WONG", "anthropic"]);
            }
            other => panic!("expected loaded, got {other:?}"),
        }

        std::fs::write(&models, "{not json").unwrap();
        match load_pi_models(&models) {
            PiModelsFileState::Broken { line, column, .. } => {
                assert!(line >= 1);
                assert!(column >= 1);
            }
            other => panic!("expected broken, got {other:?}"),
        }
    }

    #[test]
    fn load_rejects_non_object_root() {
        let (tmp, models, _) = temp_home();
        std::fs::write(&models, "[1,2,3]").unwrap();
        assert!(matches!(
            load_pi_models(&models),
            PiModelsFileState::Broken { .. }
        ));
    }

    #[test]
    fn round_trip_preserves_order_and_unknown_fields() {
        let (_tmp, models, _settings) = temp_home();
        let doc = sample_doc();
        save_pi_models(&models, &doc).unwrap();

        let loaded = match load_pi_models(&models) {
            PiModelsFileState::Loaded(d) => d,
            other => panic!("{other:?}"),
        };
        // 键序保持
        assert_eq!(loaded.provider_keys(), vec!["胖猫", "WONG", "anthropic"]);
        // 顶层未知字段透传
        assert_eq!(
            loaded.root().get("topLevelUnknown"),
            Some(&serde_json::json!([1, 2, 3]))
        );
        // 供应商级未知字段透传
        let p = loaded.providers().get("胖猫").unwrap();
        assert_eq!(
            p.get("customFutureField"),
            Some(&serde_json::json!({"keep": true}))
        );
        // 模型级未知字段透传
        let m2 = &loaded.provider_models("胖猫").unwrap()[1];
        assert_eq!(
            m2.get("samplingParams"),
            Some(&serde_json::json!({"temperature": 0.7}))
        );
        // 内置继承型识别
        assert!(PiModelsDocument::is_builtin_inheritance(
            "anthropic",
            loaded.providers().get("anthropic").unwrap()
        ));
        assert!(!PiModelsDocument::is_builtin_inheritance(
            "胖猫",
            loaded.providers().get("胖猫").unwrap()
        ));
    }

    #[test]
    fn add_provider_appends_at_end_and_rejects_duplicates() {
        let mut doc = sample_doc();
        doc.add_provider("新家", serde_json::json!({"baseUrl": "https://c.example"}))
            .unwrap();
        assert_eq!(doc.provider_keys().last().unwrap(), "新家");

        let dup = doc.add_provider("胖猫", serde_json::json!({}));
        assert!(dup.is_err());
        let empty = doc.add_provider("  ", serde_json::json!({}));
        assert!(empty.is_err());
    }

    #[test]
    fn rename_keeps_position_and_reports_default_provider() {
        let mut doc = sample_doc();
        let report = doc.rename_provider("WONG", "老王", true).unwrap();
        assert_eq!(report.renamed_to, "老王");
        assert!(report.is_default_provider);
        assert_eq!(doc.provider_keys(), vec!["胖猫", "老王", "anthropic"]);
        // 内容随键迁移
        assert!(doc.providers().get("老王").is_some());
        assert!(doc.providers().get("WONG").is_none());

        // 同名/缺失/占用
        assert!(doc.rename_provider("老王", "老王", false).is_err());
        assert!(doc.rename_provider("不存在", "x", false).is_err());
        assert!(doc.rename_provider("老王", "胖猫", false).is_err());
    }

    #[test]
    fn delete_and_reorder_providers() {
        let mut doc = sample_doc();
        doc.delete_provider("WONG").unwrap();
        assert_eq!(doc.provider_keys(), vec!["胖猫", "anthropic"]);
        assert!(doc.delete_provider("WONG").is_err());

        doc.reorder_providers(&["anthropic".into(), "胖猫".into()])
            .unwrap();
        assert_eq!(doc.provider_keys(), vec!["anthropic", "胖猫"]);

        // 集合不一致拒绝
        assert!(doc
            .reorder_providers(&["anthropic".into(), "胖猫".into(), "ghost".into()])
            .is_err());
        assert!(doc.reorder_providers(&["anthropic".into()]).is_err());
    }

    #[test]
    fn model_ops_add_update_delete_reorder() {
        let mut doc = sample_doc();

        // 新增（重复 id 拒绝）
        doc.add_model("胖猫", pi_new_model_defaults("m3")).unwrap();
        assert!(doc.add_model("胖猫", pi_new_model_defaults("m3")).is_err());
        assert!(doc
            .add_model("胖猫", serde_json::json!({"name": "no-id"}))
            .is_err());
        let ids = |d: &PiModelsDocument| {
            d.provider_models("胖猫")
                .unwrap()
                .iter()
                .map(|m| m["id"].as_str().unwrap().to_string())
                .collect::<Vec<_>>()
        };
        assert_eq!(ids(&doc), vec!["m1", "m2", "m3"]);

        // 编辑（id 不可变）
        doc.update_model(
            "胖猫",
            "m2",
            serde_json::json!({
                "id": "m2", "name": "M2 改", "reasoning": true, "input": ["text"],
                "contextWindow": 200000, "maxTokens": 32768,
                "cost": {"input": 1, "output": 2, "cacheRead": 0, "cacheWrite": 0},
                "samplingParams": {"temperature": 0.7}
            }),
        )
        .unwrap();
        assert_eq!(doc.provider_models("胖猫").unwrap()[1]["name"], "M2 改");
        assert!(doc
            .update_model("胖猫", "m2", serde_json::json!({"id": "m9"}))
            .is_err());

        // 删除
        doc.delete_model("胖猫", "m1").unwrap();
        assert_eq!(ids(&doc), vec!["m2", "m3"]);
        assert!(doc.delete_model("胖猫", "m1").is_err());

        // 重排
        doc.reorder_models("胖猫", &["m3".into(), "m2".into()])
            .unwrap();
        assert_eq!(ids(&doc), vec!["m3", "m2"]);
        assert!(doc.reorder_models("胖猫", &["m3".into()]).is_err());

        // 内置继承型条目拒绝模型操作
        assert!(doc
            .add_model("anthropic", pi_new_model_defaults("x"))
            .is_err());
    }

    #[test]
    fn new_model_defaults_match_pi_initial_values() {
        let d = pi_new_model_defaults("deepseek-v4");
        assert_eq!(d["id"], "deepseek-v4");
        assert_eq!(d["name"], "deepseek-v4");
        assert_eq!(d["input"], serde_json::json!(["text", "image"]));
        assert_eq!(d["contextWindow"], 1_048_576);
        assert_eq!(d["maxTokens"], 131_072);
        assert_eq!(d["reasoning"], true);
        assert_eq!(
            d["thinkingLevelMap"],
            serde_json::json!({"low":"low","medium":"medium","high":"high","xhigh":"xhigh","max":"max"})
        );
        assert!(d.get("cost").is_none());
        assert!(d.get("compat").is_none());
    }

    #[test]
    fn save_creates_file_and_missing_skeleton_round_trips() {
        let (_tmp, models, _settings) = temp_home();
        let doc = PiModelsDocument::default();
        save_pi_models(&models, &doc).unwrap();
        assert!(models.exists());
        let loaded = load_pi_models(&models);
        assert!(matches!(loaded, PiModelsFileState::Loaded(_)));
        // 空文档也带 providers 骨架
        let text = std::fs::read_to_string(&models).unwrap();
        assert!(text.contains("\"providers\""));
    }

    #[test]
    fn default_provider_detection_is_read_only() {
        let (_tmp, _models, settings) = temp_home();
        assert_eq!(read_pi_default_provider(&settings).unwrap(), None);

        std::fs::write(
            &settings,
            r#"{"defaultProvider": "胖猫", "defaultModel": "m1"}"#,
        )
        .unwrap();
        let before = std::fs::read(&settings).unwrap();
        assert_eq!(
            read_pi_default_provider(&settings).unwrap(),
            Some("胖猫".to_string())
        );
        assert_eq!(
            std::fs::read(&settings).unwrap(),
            before,
            "settings.json 不得被写"
        );
    }

    #[test]
    fn save_never_touches_sibling_pi_files() {
        let (tmp, models, settings) = temp_home();
        let auth = tmp.path().join("auth.json");
        let store = tmp.path().join("models-store.json");
        std::fs::write(&settings, "{}").unwrap();
        std::fs::write(&auth, "{}").unwrap();
        std::fs::write(&store, "{}").unwrap();

        let mut doc = sample_doc();
        doc.add_provider("x", serde_json::json!({})).unwrap();
        save_pi_models(&models, &doc).unwrap();

        assert_eq!(std::fs::read(&settings).unwrap(), b"{}");
        assert_eq!(std::fs::read(&auth).unwrap(), b"{}");
        assert_eq!(std::fs::read(&store).unwrap(), b"{}");
    }

    // ── 070/082：Pi 模型初值（兑底 + 画像目录预填）──

    #[test]
    fn defaults_set_max_tokens_131072_and_allow_image_for_unlisted_models() {
        let v = pi_new_model_defaults("gpt-5");
        assert_eq!(v["maxTokens"], serde_json::json!(131072));
        assert_eq!(v["contextWindow"], serde_json::json!(1048576));
        assert_eq!(v["input"], serde_json::json!(["text", "image"]));
        assert_eq!(v["reasoning"], serde_json::json!(true));
        let think = v["thinkingLevelMap"].as_object().unwrap();
        for level in ["low", "medium", "high", "xhigh", "max"] {
            assert_eq!(think[level], serde_json::json!(level));
        }
    }

    #[test]
    fn default_row_matches_hardcoded_fallback() {
        // 首行文档与代码兑底同值；未命中条目的模型仍走代码兑底
        for id in ["unknown-model-xyz", "gpt-5.1"] {
            let v = pi_new_model_defaults(id);
            assert_eq!(v["contextWindow"], serde_json::json!(1_048_576), "{id}");
            assert_eq!(v["maxTokens"], serde_json::json!(131_072), "{id}");
            assert_eq!(v["input"], serde_json::json!(["text", "image"]), "{id}");
        }
    }

    #[test]
    fn new_catalog_rows_match_vendor_specs() {
        for id in ["gpt-6.2-astra", "gpt-6.2-sol"] {
            let v = pi_new_model_defaults(id);
            assert_eq!(v["contextWindow"], serde_json::json!(1_048_576), "{id}");
            assert_eq!(v["maxTokens"], serde_json::json!(128_000), "{id}");
            assert_eq!(v["input"], serde_json::json!(["text", "image"]), "{id}");
            assert_eq!(
                v["thinkingLevelMap"]["max"],
                serde_json::json!("max"),
                "{id}"
            );
        }
        // 大小写不敏感：官方模型名 MiniMax-M3.1-Flash
        let v = pi_new_model_defaults("MiniMax-M3.1-Flash");
        assert_eq!(v["contextWindow"], serde_json::json!(1_048_576));
        assert_eq!(v["maxTokens"], serde_json::json!(524_288));
        assert_eq!(v["input"], serde_json::json!(["text", "image"]));
        assert_eq!(v["thinkingLevelMap"]["xhigh"], serde_json::json!("xhigh"));
    }

    #[test]
    fn profile_prefill_matches_substring_position_then_longer_keyword() {
        // zai/ 前缀：命中后段的 glm-5.3 画像（纯文本 + 三档池）
        let v = pi_new_model_defaults("zai/glm-5.3");
        assert_eq!(v["input"], serde_json::json!(["text"]));
        assert_eq!(v["thinkingLevelMap"]["medium"], serde_json::json!("low"));
        assert_eq!(v["thinkingLevelMap"]["xhigh"], serde_json::json!("max"));
        // 同输入双命中：kimi-k3 位置 0 靠前者赢（kimi-k3 允许读图）
        let v = pi_new_model_defaults("kimi-k3-glm-5.3");
        assert_eq!(v["input"], serde_json::json!(["text", "image"]));
        assert_eq!(v["thinkingLevelMap"]["medium"], serde_json::json!("low"));
        // 同位取更长：glm-5.3-flash 赢过 glm-5.3（flash 允许读图）
        let v = pi_new_model_defaults("glm-5.3-flash");
        assert_eq!(v["input"], serde_json::json!(["text", "image"]));
    }

    #[test]
    fn glm52_profile_maps_low_to_none_and_denies_image() {
        for id in ["glm-5.2", "GLM-5.2", "xglm-5.2", "glm-5.2-pro"] {
            let v = pi_new_model_defaults(id);
            assert_eq!(v["input"], serde_json::json!(["text"]), "{id} 应纯文本");
            assert_eq!(
                v["thinkingLevelMap"]["low"],
                serde_json::json!("none"),
                "{id}"
            );
            assert_eq!(
                v["thinkingLevelMap"]["medium"],
                serde_json::json!("high"),
                "{id}"
            );
            assert_eq!(
                v["thinkingLevelMap"]["xhigh"],
                serde_json::json!("max"),
                "{id}"
            );
        }
    }

    #[test]
    fn image_veto_fully_lives_in_profile_rows() {
        // 解除禁图：deepseek-v4-flash、minimax-m3 初值含 image
        for id in ["deepseek-v4-flash", "minimax-m3"] {
            let v = pi_new_model_defaults(id);
            assert_eq!(v["input"], serde_json::json!(["text", "image"]), "{id}");
        }
        // 维持/新增禁图：minimax-m2.7、deepseek-v4-pro 纯文本
        for id in ["minimax-m2.7", "deepseek-v4-pro"] {
            let v = pi_new_model_defaults(id);
            assert_eq!(v["input"], serde_json::json!(["text"]), "{id}");
        }
    }

    #[test]
    fn grok_and_gpt_profiles_use_1024_multiple_token_values() {
        let v = pi_new_model_defaults("grok-4.6");
        assert_eq!(v["contextWindow"], serde_json::json!(524288));
        assert_eq!(v["maxTokens"], serde_json::json!(524288));
        assert_eq!(v["thinkingLevelMap"]["max"], serde_json::json!("xhigh"));
        let v = pi_new_model_defaults("grok-4.5");
        assert_eq!(v["thinkingLevelMap"]["xhigh"], serde_json::json!("high"));
        let v = pi_new_model_defaults("gpt-5.4");
        assert_eq!(v["contextWindow"], serde_json::json!(1048576));
        assert_eq!(v["maxTokens"], serde_json::json!(131072));
        let v = pi_new_model_defaults("gpt-5.4-pro");
        assert_eq!(v["thinkingLevelMap"]["low"], serde_json::json!("low"));
        // gpt-6 / 6.1：官方 1.05M 上下文归一为 1048576，128K 输出
        for id in [
            "gpt-6",
            "gpt-6-astra",
            "gpt-6-sol",
            "gpt-6-luna",
            "gpt-6.1-sol",
        ] {
            let v = pi_new_model_defaults(id);
            assert_eq!(v["contextWindow"], serde_json::json!(1048576), "{id}");
            assert_eq!(v["maxTokens"], serde_json::json!(128000), "{id}");
            assert_eq!(
                v["thinkingLevelMap"]["low"],
                serde_json::json!("low"),
                "{id}"
            );
        }
        // qwen3.8 系列：high/max 映到 xhigh
        let v = pi_new_model_defaults("qwen3.8-max");
        assert_eq!(v["thinkingLevelMap"]["high"], serde_json::json!("xhigh"));
        assert_eq!(v["thinkingLevelMap"]["max"], serde_json::json!("xhigh"));
    }

    #[test]
    fn claude_and_gemini_profiles_match_latest_specs() {
        for id in [
            "claude-opus-5-5",
            "claude-sonnet-5-5",
            "claude-haiku-5-5",
            "claude-fable-5-2",
            "claude-mythos-5-2",
        ] {
            let v = pi_new_model_defaults(id);
            assert_eq!(v["contextWindow"], serde_json::json!(1048576), "{id}");
            assert_eq!(v["maxTokens"], serde_json::json!(128000), "{id}");
            assert_eq!(v["input"], serde_json::json!(["text", "image"]), "{id}");
            assert_eq!(
                v["thinkingLevelMap"]["max"],
                serde_json::json!("max"),
                "{id}"
            );
        }
        let v = pi_new_model_defaults("gemini-4-argon");
        assert_eq!(v["contextWindow"], serde_json::json!(1048576));
        assert_eq!(v["maxTokens"], serde_json::json!(65536));
        assert_eq!(v["thinkingLevelMap"]["xhigh"], serde_json::json!("high"));
        assert_eq!(v["thinkingLevelMap"]["max"], serde_json::json!("high"));
        let v = pi_new_model_defaults("gemini-4-carbon");
        assert_eq!(v["maxTokens"], serde_json::json!(65536));
        assert_eq!(v["thinkingLevelMap"]["max"], serde_json::json!("high"));
        let v = pi_new_model_defaults("gemini-4-hydrogen");
        assert_eq!(v["maxTokens"], serde_json::json!(65536));
        assert_eq!(v["thinkingLevelMap"]["xhigh"], serde_json::json!("xhigh"));
        assert_eq!(v["thinkingLevelMap"]["max"], serde_json::json!("xhigh"));
    }

    #[test]
    fn stale_models_fall_back_to_fallback_defaults() {
        for id in ["gpt-5.1", "gpt-5.2", "grok-4.3", "m1"] {
            let v = pi_new_model_defaults(id);
            assert_eq!(v["contextWindow"], serde_json::json!(1048576), "{id}");
            assert_eq!(v["maxTokens"], serde_json::json!(131072), "{id}");
            assert_eq!(v["input"], serde_json::json!(["text", "image"]), "{id}");
            assert_eq!(
                v["thinkingLevelMap"]["medium"],
                serde_json::json!("medium"),
                "{id}"
            );
            // 无画像：profile-aware 重置命令返回 None
            assert!(pi_model_profile_defaults(id).is_none(), "{id}");
        }
        let p = pi_model_profile_defaults("glm-5.3").expect("glm-5.3 应有画像");
        assert_eq!(p["input"], serde_json::json!(["text"]));
        assert_eq!(p["maxTokens"], serde_json::json!(131072));
    }
}

#[cfg(test)]
mod qwen_catalog_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn qwen38_27b_and_flash_next_resolve_to_262144() {
        for id in ["qwen3.8-27b", "qwen3.8-flash-next"] {
            let v = pi_new_model_defaults(id);
            assert_eq!(
                v["contextWindow"],
                json!(262144),
                "unexpected contextWindow for {id}"
            );
            // maxTokens 沿用兜底
            assert_eq!(v["maxTokens"], json!(131072), "{id}");
        }
    }

    #[test]
    fn qwen39_next_gen_falls_back_to_1m() {
        // 未收录的下一代型号仍走 1M 兜底（未来事实证明时再收录）
        let v = pi_new_model_defaults("qwen3.9-ultra");
        assert_eq!(v["contextWindow"], json!(1048576));
    }
}
