//! 分层配置
//!
//! 服务商路由配置只保存「请求如何到达并认证到该服务商」的最小信息，
//! 其余一切都是通用配置。两层按路由边界互斥，越界写入通用配置是硬性错误；
//! 残余冲突一律以服务商路由配置为准。

use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::app_config::AppType;

/// 合并结果中某一条目的来源层
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ConfigSource {
    /// 服务商路由配置
    Routing,
    /// 通用配置
    Common,
    /// 本地路由临时覆盖
    LocalRouteOverlay,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProvenanceEntry {
    /// 顶层键路径
    pub path: String,
    pub source: ConfigSource,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LayeredConfig {
    pub routing: Value,
    pub common: Value,
    /// 准备写入 Harness 的有效配置
    pub merged: Value,
    /// 每个顶层条目的来源，供界面按背景色区分
    pub provenance: Vec<ProvenanceEntry>,
}

/// 各应用声明的路由路径。支持点号分隔的嵌套路径，只有这些属于服务商路由配置。
///
/// Claude 与 Gemini 的端点、凭据混在同一个 `env` 表里，因此必须按嵌套键声明，
/// 不能把整张表都算作路由。
pub fn routing_paths(app: &AppType) -> &'static [&'static str] {
    match app {
        AppType::Codex => &[
            "model_provider",
            "model_providers",
            // ModelProviderInfo 专属字段:只属于 [model_providers.<id>],
            // 出现在顶层时归路由、不进通用(对上游 Codex 属功能损坏级残留)
            "base_url",
            "experimental_bearer_token",
            "wire_api",
            "requires_openai_auth",
        ],
        AppType::Claude => &[
            "env.ANTHROPIC_BASE_URL",
            "env.ANTHROPIC_AUTH_TOKEN",
            "env.ANTHROPIC_API_KEY",
            "apiKeyHelper",
            "apiBaseUrl",
        ],
        AppType::Gemini => &[
            "env.GEMINI_API_KEY",
            "env.GOOGLE_GEMINI_BASE_URL",
            "env.GOOGLE_API_KEY",
            "GEMINI_API_KEY",
            "GOOGLE_GEMINI_BASE_URL",
            "GOOGLE_API_KEY",
            "selectedAuthType",
        ],
        _ => &[],
    }
}

/// 判断一个路径（点号分隔）是否属于服务商路由配置
pub fn is_routing_path(app: &AppType, path: &str) -> bool {
    routing_paths(app).contains(&path)
}

/// 该应用是否声明了以 `prefix.` 开头的嵌套路由路径
pub fn has_nested_routing_under(app: &AppType, prefix: &str) -> bool {
    let needle = format!("{prefix}.");
    routing_paths(app)
        .iter()
        .any(|path| path.starts_with(&needle))
}

/// 把一份完整配置拆成「服务商路由配置」与「通用配置」
///
/// 未识别的新字段默认归通用配置，不因名字陌生就丢弃。
pub fn split_provider_config(app: &AppType, config: &Value) -> (Value, Value) {
    let mut routing = Map::new();
    let mut common = Map::new();

    if let Some(map) = config.as_object() {
        for (key, value) in map {
            if is_routing_path(app, key) {
                routing.insert(key.clone(), value.clone());
                continue;
            }

            // 同一张表里可能同时存在路由项与通用项，逐键再分
            if has_nested_routing_under(app, key) {
                if let Some(nested) = value.as_object() {
                    let mut nested_routing = Map::new();
                    let mut nested_common = Map::new();
                    for (nested_key, nested_value) in nested {
                        let full = format!("{key}.{nested_key}");
                        if is_routing_path(app, &full) {
                            nested_routing.insert(nested_key.clone(), nested_value.clone());
                        } else {
                            nested_common.insert(nested_key.clone(), nested_value.clone());
                        }
                    }
                    if !nested_routing.is_empty() {
                        routing.insert(key.clone(), Value::Object(nested_routing));
                    }
                    if !nested_common.is_empty() {
                        common.insert(key.clone(), Value::Object(nested_common));
                    }
                    continue;
                }
            }

            common.insert(key.clone(), value.clone());
        }
    }

    (Value::Object(routing), Value::Object(common))
}

/// 该应用需要脱敏的凭据字段（点号路径）。
///
/// 这些是路由认证字段：凭据值在预览中必须遮蔽，但字段名、路径、结构与
/// 非敏感路由元数据（Base URL、模型 ID）保持可见。
fn secret_paths(app: &AppType) -> &'static [&'static str] {
    match app {
        AppType::Claude => &["env.ANTHROPIC_AUTH_TOKEN", "env.ANTHROPIC_API_KEY"],
        AppType::Codex => &["env.OPENAI_API_KEY"],
        AppType::Gemini => &["env.GEMINI_API_KEY", "env.GOOGLE_API_KEY"],
        _ => &[],
    }
}

/// 递归把 `value` 中匹配 `secret_paths` 的叶子的值替换为掩码占位符
fn redact_secrets(app: &AppType, value: &mut Value) {
    for path in secret_paths(app) {
        redact_path(value, path);
    }
}

fn redact_path(root: &mut Value, path: &str) {
    let segments: Vec<&str> = path.split('.').collect();
    redact_path_segments(root, &segments);
}

fn redact_path_segments(root: &mut Value, segments: &[&str]) {
    if segments.is_empty() {
        return;
    }
    let Some(map) = root.as_object_mut() else {
        return;
    };
    let key = segments[0];
    if segments.len() == 1 {
        if let Some(v) = map.get_mut(key) {
            // 只遮蔽非空字符串凭据；空值与结构保持原样
            if v.is_string() {
                if let Some(s) = v.as_str() {
                    if !s.is_empty() {
                        *v = Value::String(SECRET_MASK.to_string());
                    }
                }
            }
        }
        return;
    }
    if let Some(child) = map.get_mut(key) {
        redact_path_segments(child, &segments[1..]);
    }
}

const SECRET_MASK: &str = "***";

/// 收集每个点号路径的来源（叶子路径 → 来源）。用于按行着色。
fn collect_leaf_sources(
    value: &Value,
    provenance: &[ProvenanceEntry],
) -> std::collections::HashMap<String, ConfigSource> {
    let mut map = std::collections::HashMap::new();
    collect_leaf_sources_inner(value, "", provenance, &mut map);
    map
}

fn collect_leaf_sources_inner(
    value: &Value,
    prefix: &str,
    provenance: &[ProvenanceEntry],
    out: &mut std::collections::HashMap<String, ConfigSource>,
) {
    match value {
        Value::Object(map) => {
            for (key, child) in map {
                let path = if prefix.is_empty() {
                    key.clone()
                } else {
                    format!("{prefix}.{key}")
                };
                collect_leaf_sources_inner(child, &path, provenance, out);
            }
        }
        _ => {
            // 叶子：直接查 provenance；未命中视为中性
            if let Some(entry) = provenance.iter().find(|e| e.path == prefix) {
                out.insert(prefix.to_string(), entry.source.clone());
            }
        }
    }
}

/// 一份有效配置文件（原生文本预览）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EffectiveLine {
    /// 该行的来源；`None` 表示混合/结构/空行，使用中性背景
    pub source: Option<ConfigSource>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EffectiveFile {
    /// 文件名标签（如 `settings.json`、`config.toml`）
    pub label: String,
    /// 原生格式语言标识：`json` / `toml` / `env`
    pub language: String,
    /// 与写入事务一致的规范化原生文本（凭据已脱敏）
    pub content: String,
    /// 文件不存在且本次不会创建时为 true
    pub missing: bool,
    /// 每一行的来源，长度与 content 行数一致
    pub lines: Vec<EffectiveLine>,
}

/// 合成并渲染该应用将写入 Harness 的全部有效配置文件。
///
/// 使用与写入事务相同的序列化器生成规范化原生文本，在跨越后端/前端边界前
/// 脱敏凭据，并为每行附上来源以供着色。Claude 返回单个 `settings.json`；
/// Codex 返回 `config.toml`（凭据不进入预览，由 CodexAuthSection 专属编辑）；
/// Gemini 返回 `.env` 与 `settings.json`。
pub fn effective_files(
    app: &AppType,
    routing: &Value,
    common: &Value,
    local_route_overlay: Option<&Value>,
) -> Vec<EffectiveFile> {
    let layered = compose_layered_config(routing, common, local_route_overlay);
    effective_files_from_layered(app, &layered.merged, &layered.provenance)
}

/// 由已合并的有效配置生成文件预览（供直接复用合并结果）
pub fn effective_files_from_layered(
    app: &AppType,
    merged: &Value,
    provenance: &[ProvenanceEntry],
) -> Vec<EffectiveFile> {
    let mut masked = merged.clone();
    redact_secrets(app, &mut masked);

    let leaf_sources = collect_leaf_sources(&masked, provenance);

    match app {
        AppType::Claude => vec![render_json_file("settings.json", &masked, &leaf_sources)],
        AppType::Gemini => gemini_files(&masked, &leaf_sources),
        AppType::Codex => codex_files(&masked, &leaf_sources),
        _ => vec![],
    }
}

/// Codex: `config.toml`（合并后的路由+通用配置，TOML 原生）。
///
/// 有效配置预览只产生 config.toml 一份文件；auth.json 由「Codex 凭据
/// 编辑区」（CodexAuthSection）独占编辑职责，这里不回放凭据。
fn codex_files(
    merged: &Value,
    leaf_sources: &std::collections::HashMap<String, ConfigSource>,
) -> Vec<EffectiveFile> {
    let content = render_codex_config_preserving_order(merged).unwrap_or_default();
    let lines = codex_line_sources(&content, leaf_sources);
    vec![EffectiveFile {
        label: "config.toml".to_string(),
        language: "toml".to_string(),
        content,
        missing: false,
        lines,
    }]
}

/// 为渲染后的 TOML 文本逐行映射 provenance 来源，得出背景色。
///
/// 按当前所在的表头追踪前缀，把单独的键名扩展成完整点号路径后进
/// `leaf_sources` 查来源；空行/注释保持中性。
fn codex_line_sources(
    content: &str,
    leaf_sources: &std::collections::HashMap<String, ConfigSource>,
) -> Vec<EffectiveLine> {
    let mut table_prefix = String::new();
    content
        .lines()
        .map(|line| {
            let trimmed = line.trim();
            let source = (|| {
                if trimmed.is_empty() || trimmed.starts_with('#') {
                    return None;
                }
                if let Some(name) = table_header_name(trimmed) {
                    table_prefix = name.to_string();
                    return provenance_lookup(leaf_sources, name);
                }
                let equ = trimmed.find('=')?;
                let bare_key = trimmed[..equ].trim().trim_matches('"');
                if bare_key.is_empty() {
                    return None;
                }
                let path = if table_prefix.is_empty() {
                    bare_key.to_string()
                } else {
                    format!("{table_prefix}.{bare_key}")
                };
                provenance_lookup(leaf_sources, &path)
            })();
            EffectiveLine { source }
        })
        .collect()
}

/// 抽取 TOML 表头（`[x.y]` 或 `[[x.y]]`）的点号键名；非表头返回 `None`。
fn table_header_name(line: &str) -> Option<&str> {
    if !line.starts_with('[') || !line.ends_with(']') {
        return None;
    }
    let name = line.trim_start_matches('[').trim_end_matches(']').trim();
    if name.is_empty() {
        None
    } else {
        Some(name)
    }
}

/// 按完整点号路径查 provenance，逐级上朔到最近已标注的祖先表。
///
/// 例如 `model_providers.custom.base_url` 未收录时，依次倒退到
/// `model_providers.custom`、`model_providers`，直至命中；仍不命中视为中性。
fn provenance_lookup(
    leaf_sources: &std::collections::HashMap<String, ConfigSource>,
    path: &str,
) -> Option<ConfigSource> {
    let mut candidates = std::iter::successors(Some(path.to_string()), |current| {
        current
            .rsplit_once('.')
            .map(|(prefix, _)| prefix.to_string())
    });
    candidates.find_map(|candidate| leaf_sources.get(&candidate).cloned())
}

/// 保序渲染 serde_json Value -> TOML
///
/// serde_json 启用 `preserve_order`（Map 即 IndexMap，插入序即迭代序），
/// toml_edit 的 DocumentMut 同样按插入序输出：标量行整体在表头之前（TOML 语法
/// 限制），同 类键内保持插入序。全链路的读（`parse_toml_text_preserving_order`）、
/// 编辑（`render_config_text`）、写盘（`save_live_common_config`）共用同一渲染器，
/// 保证往返字节稳定，不再触发「磁盘配置已被外部修改」的误报循环。
fn render_codex_config_preserving_order(value: &Value) -> Result<String> {
    let mut doc = toml_edit::DocumentMut::new();
    let Some(map) = value.as_object() else {
        return Ok(String::new());
    };
    for (key, val) in map.iter() {
        doc[key] = json_to_toml_item(val)?;
    }
    Ok(doc.to_string())
}

/// 把 toml_edit 文档按文档顺序反序列化为 serde_json 值（保序解析的唯一实现）。
///
/// toml_edit 的 Table 以文档顺序暴露键值；serde_json 的 `preserve_order` 特性把
/// 遍历顺序锁入输出。保证 config.toml 从磁盘读入不再被字母重排。
fn parse_toml_text_preserving_order(text: &str) -> Result<Value> {
    let doc = text.parse::<toml_edit::DocumentMut>()?;
    Ok(table_like_to_json(doc.as_table()))
}

fn table_like_to_json(table: &dyn toml_edit::TableLike) -> Value {
    let mut map = Map::new();
    for (key, item) in table.iter() {
        map.insert(
            key.to_string(),
            toml_edit_item_to_json(item).unwrap_or(Value::Null),
        );
    }
    Value::Object(map)
}

fn toml_edit_item_to_json(item: &toml_edit::Item) -> Option<Value> {
    match item {
        toml_edit::Item::None => None,
        toml_edit::Item::Value(value) => Some(toml_edit_value_to_json(value)),
        toml_edit::Item::Table(table) => Some(table_like_to_json(table)),
        toml_edit::Item::ArrayOfTables(array) => Some(Value::Array(
            array
                .iter()
                .map(|table| table_like_to_json(table))
                .collect(),
        )),
    }
}

fn toml_edit_value_to_json(value: &toml_edit::Value) -> Value {
    match value {
        toml_edit::Value::String(s) => Value::String(s.value().clone()),
        toml_edit::Value::Integer(i) => Value::from(*i.value()),
        toml_edit::Value::Float(f) => Value::from(*f.value()),
        toml_edit::Value::Boolean(b) => Value::from(*b.value()),
        toml_edit::Value::Datetime(datetime) => Value::String(datetime.to_string()),
        toml_edit::Value::Array(array) => {
            Value::Array(array.iter().map(toml_edit_value_to_json).collect())
        }
        toml_edit::Value::InlineTable(inline) => {
            let mut map = Map::new();
            for (key, value) in inline.iter() {
                map.insert(key.to_string(), toml_edit_value_to_json(value));
            }
            Value::Object(map)
        }
    }
}

/// Convert a serde_json::Value into a toml_edit::Item, preserving insertion order.
///
/// toml_edit 在渲染时会保证：标量 键 一律排在表头之前，表按插入序排列。
fn json_to_toml_item(value: &Value) -> Result<toml_edit::Item> {
    Ok(match value {
        Value::Object(map) => {
            let mut table = toml_edit::Table::new();
            for (key, child) in map.iter() {
                table[key] = json_to_toml_item(child)?;
            }
            toml_edit::Item::Table(table)
        }
        Value::Array(arr) => {
            // 数组元素全部是对象时渲染为 [[key]]（array of tables），不回丢数据
            if !arr.is_empty() && arr.iter().all(|item| item.is_object()) {
                let mut aot = toml_edit::ArrayOfTables::new();
                for item in arr {
                    if let toml_edit::Item::Table(table) = json_to_toml_item(item)? {
                        aot.push(table);
                    }
                }
                toml_edit::Item::ArrayOfTables(aot)
            } else {
                toml_edit::Item::Value({
                    let mut a = toml_edit::Array::new();
                    for item in arr {
                        // 混入对象的异常数组退化为内联表，不丢数据
                        match json_to_toml_item(item)? {
                            toml_edit::Item::Value(v) => a.push(v),
                            toml_edit::Item::Table(t) => {
                                a.push(toml_edit::Value::InlineTable(table_to_inline(&t)))
                            }
                            _ => {}
                        }
                    }
                    toml_edit::Value::Array(a)
                })
            }
        }
        Value::Bool(b) => toml_edit::Item::Value((*b).into()),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                toml_edit::Item::Value(i.into())
            } else if let Some(u) = n.as_u64() {
                toml_edit::Item::Value((u as i64).into())
            } else {
                toml_edit::Item::Value(
                    n.as_f64()
                        .ok_or_else(|| anyhow::anyhow!("unsupported number format"))?
                        .into(),
                )
            }
        }
        Value::String(s) => toml_edit::Item::Value(s.as_str().into()),
        Value::Null => toml_edit::Item::None,
    })
}

/// 把 `toml_edit::Table` 展平为 `InlineTable`（母表内的子表一层层内联桥接）。
///
/// 仅用于「标量+对象混杂数组」元数据降级路径；正常 Codex 配置不会走到这里。
fn table_to_inline(table: &toml_edit::Table) -> toml_edit::InlineTable {
    let mut inline = toml_edit::InlineTable::new();
    for (key, item) in table.iter() {
        match item {
            toml_edit::Item::Value(value) => {
                inline.insert(key, value.clone());
            }
            toml_edit::Item::Table(sub) => {
                inline.insert(key, toml_edit::Value::InlineTable(table_to_inline(sub)));
            }
            toml_edit::Item::ArrayOfTables(array) => {
                let values: Vec<toml_edit::Value> = array
                    .iter()
                    .map(|t| toml_edit::Value::InlineTable(table_to_inline(t)))
                    .collect();
                let mut arr = toml_edit::Array::new();
                for value in values {
                    arr.push(value);
                }
                inline.insert(key, toml_edit::Value::Array(arr));
            }
            toml_edit::Item::None => {}
        }
    }
    inline
}

fn gemini_files(
    merged: &Value,
    _leaf_sources: &std::collections::HashMap<String, ConfigSource>,
) -> Vec<EffectiveFile> {
    let env = merged
        .get("env")
        .cloned()
        .unwrap_or(Value::Object(Map::new()));
    let mut masked_env = env.clone();
    redact_path(&mut masked_env, "GEMINI_API_KEY");
    redact_path(&mut masked_env, "GOOGLE_API_KEY");

    let env_content = render_env_text(&masked_env);
    let env_lines = env_content
        .lines()
        .map(|_| EffectiveLine { source: None })
        .collect();
    let env_file = EffectiveFile {
        label: ".env".to_string(),
        language: "env".to_string(),
        content: env_content,
        missing: false,
        lines: env_lines,
    };

    let config = merged
        .get("config")
        .cloned()
        .unwrap_or(Value::Object(Map::new()));
    let settings_file =
        render_json_file("settings.json", &config, &std::collections::HashMap::new());

    vec![env_file, settings_file]
}

/// 把 env 表渲染为 dotenv 文本：`KEY=value`，空表为空串
fn render_env_text(env: &Value) -> String {
    let Some(map) = env.as_object() else {
        return String::new();
    };
    let mut keys: Vec<&String> = map.keys().collect();
    keys.sort();
    keys.iter()
        .filter_map(|key| {
            let value = map.get(*key)?;
            match value {
                Value::String(s) => Some(format!("{key}={s}")),
                _ => Some(format!("{key}={}", value)),
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn render_json_file(
    label: &str,
    value: &Value,
    leaf_sources: &std::collections::HashMap<String, ConfigSource>,
) -> EffectiveFile {
    let content = serde_json::to_string_pretty(value).unwrap_or_default();
    let lines = content
        .lines()
        .map(|line| {
            let source = json_line_source(line, leaf_sources);
            EffectiveLine { source }
        })
        .collect();
    EffectiveFile {
        label: label.to_string(),
        language: "json".to_string(),
        content,
        missing: false,
        lines,
    }
}

/// 从一行 JSON 文本中提取其叶子路径并查来源。
///
/// 漂亮打印的 JSON 形如 `  "key": value,`；解析出 key 后无法仅凭一行还原完整
/// 点号路径（需上下文）。这里按叶子 key 名匹配，能覆盖多数场景；
/// 结构行（`{`/`}`/`[`/`]`）返回 `None`。
fn json_line_source(
    line: &str,
    leaf_sources: &std::collections::HashMap<String, ConfigSource>,
) -> Option<ConfigSource> {
    let trimmed = line.trim_start();
    if !trimmed.starts_with('"') {
        return None;
    }
    // 取出第一个 "key" 文本
    let after = trimmed.strip_prefix('"')?;
    let end = after.find('"')?;
    let key = &after[..end];
    // 以此 key 结尾的叶子路径的来源
    leaf_sources
        .iter()
        .find(|(path, _)| path.as_str() == key || path.ends_with(&format!(".{key}")))
        .map(|(_, source)| source.clone())
}

/// 合成有效配置
///
/// 三层叠加与写入事务同序：先放服务商路由配置（保持服务商文档的原顺序），
/// 再把通用配置中和键填进去（路由已含同路径键时让路由赢不再插、不改横位
/// 置、不改 provenance），最后施加本地路由临时覆盖并把来源标为
/// `LocalRouteOverlay`。残余冲突一律以服务商路由配置为准。
pub fn compose_layered_config(
    routing: &Value,
    common: &Value,
    local_route_overlay: Option<&Value>,
) -> LayeredConfig {
    let mut merged = Map::new();
    let mut provenance: Vec<ProvenanceEntry> = Vec::new();

    // 路由层先入：键的顺序以服务商配置的书写顺序为准。
    apply_layer(
        &mut merged,
        &mut provenance,
        routing,
        ConfigSource::Routing,
        false,
    );
    // 通用层只补充路由未覆盖的键。
    apply_layer(
        &mut merged,
        &mut provenance,
        common,
        ConfigSource::Common,
        true,
    );
    if let Some(overlay) = local_route_overlay {
        // 覆盖层最后施力，插位固定、优先级最高。
        apply_layer(
            &mut merged,
            &mut provenance,
            overlay,
            ConfigSource::LocalRouteOverlay,
            false,
        );
    }

    provenance.sort_by(|a, b| a.path.cmp(&b.path));

    LayeredConfig {
        routing: routing.clone(),
        common: common.clone(),
        merged: Value::Object(merged),
        provenance,
    }
}

/// 把一层内容并入合并结果，并记录每个叶子路径的来源。
/// `fill_gaps_only = true` 时仅填入已有的键，不覆盖也不改变已有键的位置与 provenance，
/// 用于通用配置叠在服务商路由之上而不隐藏路由层的名姓。
fn apply_layer(
    merged: &mut Map<String, Value>,
    provenance: &mut Vec<ProvenanceEntry>,
    layer: &Value,
    source: ConfigSource,
    fill_gaps_only: bool,
) {
    let Some(map) = layer.as_object() else { return };
    for (key, value) in map {
        let existing_obj = merged.get_mut(key).and_then(|v| v.as_object_mut());
        match (value.as_object(), existing_obj) {
            // 双方都是表：逐键合并，同一张表可以同时来自两层。
            (Some(incoming), Some(existing)) => {
                for (nested_key, nested_value) in incoming {
                    let should_write = !existing.contains_key(nested_key) || !fill_gaps_only;
                    if should_write {
                        existing.insert(nested_key.clone(), nested_value.clone());
                        record(provenance, format!("{key}.{nested_key}"), source.clone());
                    }
                }
            }
            // 该层提供新表：整体插入并记录所有子键。
            (Some(incoming), None) => {
                merged.insert(key.clone(), value.clone());
                for nested_key in incoming.keys() {
                    record(provenance, format!("{key}.{nested_key}"), source.clone());
                }
            }
            // 该层提供标量或数组：若已有同名键且本层仅填缺，则让位。
            _ => {
                let existed = merged.contains_key(key);
                if !(fill_gaps_only && existed) {
                    merged.insert(key.clone(), value.clone());
                    record(provenance, key.clone(), source.clone());
                }
            }
        }
    }
}

fn record(provenance: &mut Vec<ProvenanceEntry>, path: String, source: ConfigSource) {
    provenance.retain(|entry| entry.path != path);
    provenance.push(ProvenanceEntry { path, source });
}

/// 读取该 Harness 磁盘上的实际配置，并剥离路由字段
///
/// 这是 `default` 通用配置档案的来源：它是磁盘实时视图，不是数据库副本。
/// 文件不存在时视为空配置，不创建。
pub fn read_live_common_config(app: &AppType) -> Result<Value> {
    let live = read_live_config(app)?;
    let (_, common) = split_provider_config(app, &live);
    Ok(common)
}

/// 读取该 Harness 磁盘上的实际配置原文
///
/// Codex 使用 toml_edit 解析并在转换为 JSON 时按文档顺序保序，
/// 保证读盘 → 编辑器 → 写盘不再重排（`toml::to_string_pretty` 会按字母序重排）。
pub fn read_live_config(app: &AppType) -> Result<Value> {
    let value = match app {
        AppType::Codex => {
            let path = crate::codex_config::get_codex_config_path();
            match std::fs::read_to_string(&path) {
                Ok(text) => parse_toml_text_preserving_order(&text)
                    .unwrap_or_else(|_| Value::Object(Map::new())),
                Err(_) => Value::Object(Map::new()),
            }
        }
        AppType::Claude => read_json_config(&crate::config::get_claude_settings_path()),
        AppType::Gemini => read_json_config(&crate::gemini_config::get_gemini_settings_path()),
        _ => Value::Object(Map::new()),
    };
    Ok(value)
}

fn read_json_config(path: &std::path::Path) -> Value {
    match std::fs::read_to_string(path) {
        Ok(text) => serde_json::from_str(&text).unwrap_or_else(|_| Value::Object(Map::new())),
        Err(_) => Value::Object(Map::new()),
    }
}

/// Codex 服务商身份字段：这些键只属于 `[model_providers.<id>]` 的身份定义，
/// 不允许出现在服务商通用档案中（它们不是「可共享的默认值」，而是每个服务商的身份）。
const CODEX_PROVIDER_IDENTITY_FIELDS: &[&str] = &[
    "base_url",
    "env_key",
    "wire_api",
    "requires_openai_auth",
    "experimental_bearer_token",
    "name",
    "model_provider",
    "model_providers",
];

/// 判断一个键是否是 Codex 服务商身份字段（不允许进服务商通用档案）。
pub fn is_codex_provider_identity_field(key: &str) -> bool {
    CODEX_PROVIDER_IDENTITY_FIELDS.contains(&key)
}

/// 读取当前激活供应商 `[model_providers.<active>]` 中的非身份键（服务商通用层实时视图）。
///
/// 这是服务商通用 `default` 档案的内容来源：磁盘真相，不是数据库副本。
/// 仅 Codex 有服务商通用层；其他应用返回空对象。
pub fn read_live_provider_common_config(app: &AppType) -> Result<Value> {
    if *app != AppType::Codex {
        return Ok(Value::Object(Map::new()));
    }
    let live = read_live_config(app)?;
    let provider_id = live
        .get("model_provider")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    if provider_id.is_empty() {
        return Ok(Value::Object(Map::new()));
    }
    let table = live
        .get("model_providers")
        .and_then(|mp| mp.get(provider_id))
        .and_then(|t| t.as_object());
    let Some(table) = table else {
        return Ok(Value::Object(Map::new()));
    };
    let mut result = Map::new();
    for (key, value) in table {
        if !is_codex_provider_identity_field(key) {
            result.insert(key.clone(), value.clone());
        }
    }
    Ok(Value::Object(result))
}

/// 把服务商通用内容写回当前激活供应商的 `[model_providers.<active>]` 表。
///
/// 只写非身份键；身份字段（base_url 等）由供应商路由配置管理，不被覆盖。
/// 档案值覆盖同名键（档案优先）。保留表内已有键的顺序，新键追加到末尾。
/// 仅 Codex 有服务商通用层；其他应用返回错误。
pub fn save_live_provider_common_config(app: &AppType, content: &Value) -> Result<()> {
    if *app != AppType::Codex {
        return Err(anyhow::anyhow!(
            "{} does not have a provider common configuration",
            app.as_str()
        ));
    }
    let path = crate::codex_config::get_codex_config_path();
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let mut doc = text.parse::<toml_edit::DocumentMut>()?;

    let provider_id = doc
        .get("model_provider")
        .and_then(|item| item.as_str())
        .unwrap_or("")
        .to_string();
    if provider_id.is_empty() {
        return Err(anyhow::anyhow!("no active model_provider in Codex config"));
    }

    // 确保 model_providers 表存在
    if doc.get("model_providers").is_none() {
        doc["model_providers"] = toml_edit::table();
    }
    // 确保激活供应商表存在
    if doc["model_providers"].get(&provider_id).is_none() {
        doc["model_providers"][&provider_id] = toml_edit::table();
    }

    let table = doc["model_providers"][&provider_id]
        .as_table_mut()
        .ok_or_else(|| anyhow::anyhow!("model_providers.{provider_id} is not a table"))?;

    // 写入非身份键（档案值覆盖同名键）
    if let Some(map) = content.as_object() {
        for (key, value) in map {
            if is_codex_provider_identity_field(key) {
                continue;
            }
            table[key] = json_value_to_toml_item(value)?;
        }
    }

    crate::config::atomic_write(&path, doc.to_string().as_bytes())?;
    Ok(())
}

/// 把 JSON Value 转为 toml_edit Item（用于服务商通用写回）。
fn json_value_to_toml_item(value: &Value) -> Result<toml_edit::Item> {
    match value {
        Value::Null => Err(anyhow::anyhow!("null is not a valid TOML value")),
        Value::Bool(b) => Ok(toml_edit::value(*b)),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                Ok(toml_edit::value(i))
            } else if let Some(f) = n.as_f64() {
                Ok(toml_edit::value(f))
            } else {
                Err(anyhow::anyhow!("unsupported number: {n}"))
            }
        }
        Value::String(s) => Ok(toml_edit::value(s)),
        Value::Array(arr) => {
            let mut toml_arr = toml_edit::Array::new();
            for item in arr {
                match json_value_to_toml_item(item)? {
                    toml_edit::Item::Value(v) => toml_arr.push(v),
                    _ => return Err(anyhow::anyhow!("nested table in array not supported")),
                }
            }
            Ok(toml_edit::Item::Value(toml_edit::Value::Array(toml_arr)))
        }
        Value::Object(map) => {
            let mut table = toml_edit::Table::new();
            for (k, v) in map {
                table[k] = json_value_to_toml_item(v)?;
            }
            Ok(toml_edit::Item::Table(table))
        }
    }
}

/// 原子改写 Harness 磁盘配置中的通用部分，保留当前服务商路由配置
///
/// 只替换非路由键；路由键原样保留并留在原位置，不因保存通用配置而被推后。
/// 新增通用键在原有键之后追加；已被移除的通用键从磁盘消失。
/// 顺序与读取路径一致（toml_edit 保序），保证读 → 存 → 读不产生重排。
pub fn save_live_common_config(app: &AppType, common: &Value) -> Result<()> {
    let live = read_live_config(app)?;
    let (routing, _) = split_provider_config(app, &live);

    let routing_map = routing.as_object();
    let common_map = common.as_object();

    let mut next = Map::new();
    // 按磁盘原序复摆：路由键取路由层内容、通用键取保存内容、被移除的通用键消失
    if let Some(live_map) = live.as_object() {
        for key in live_map.keys() {
            if let Some(routing_value) = routing_map.and_then(|map| map.get(key)) {
                next.insert(key.clone(), routing_value.clone());
            } else if let Some(common_value) = common_map.and_then(|map| map.get(key)) {
                next.insert(key.clone(), common_value.clone());
            }
        }
    }
    // 新增的通用键追加到末尾
    if let Some(common_map) = common_map {
        for (key, value) in common_map {
            if is_routing_path(app, key) {
                // 通用配置不得携带路由键；忽略越界内容，由校验层负责报错
                continue;
            }
            if !next.contains_key(key) {
                next.insert(key.clone(), value.clone());
            }
        }
    }

    write_live_config(app, &Value::Object(next))
}

fn write_live_config(app: &AppType, value: &Value) -> Result<()> {
    match app {
        AppType::Codex => {
            let path = crate::codex_config::get_codex_config_path();
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let text = render_codex_config_preserving_order(value)?;
            crate::config::atomic_write(&path, text.as_bytes())?;
            Ok(())
        }
        AppType::Claude => write_json_config(&crate::config::get_claude_settings_path(), value),
        AppType::Gemini => {
            write_json_config(&crate::gemini_config::get_gemini_settings_path(), value)
        }
        _ => Err(anyhow::anyhow!(
            "{} does not have a layered common configuration",
            app.as_str()
        )),
    }
}

fn write_json_config(path: &std::path::Path, value: &Value) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let text = serde_json::to_string_pretty(value)?;
    crate::config::atomic_write(path, text.as_bytes())?;
    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SplitConfigText {
    pub routing: Value,
    pub common: Value,
    /// 路由部分的原格式文本，供编辑器直接展示
    pub routing_text: String,
    /// 通用部分的原格式文本
    pub common_text: String,
}

/// 解析一份完整配置文本并拆层
pub fn split_config_text(app: &AppType, text: &str) -> Result<SplitConfigText> {
    let value: Value = match app {
        AppType::Codex => {
            if text.trim().is_empty() {
                Value::Object(Map::new())
            } else {
                parse_toml_text_preserving_order(text)?
            }
        }
        _ => {
            if text.trim().is_empty() {
                Value::Object(Map::new())
            } else {
                serde_json::from_str(text)?
            }
        }
    };

    let (routing, common) = split_provider_config(app, &value);
    Ok(SplitConfigText {
        routing_text: render_config_text(app, &routing)?,
        common_text: render_config_text(app, &common)?,
        routing,
        common,
    })
}

/// 按该应用的原生格式渲染一段配置
///
/// Codex 经由 `toml_edit` 保序渲染（`toml::to_string_pretty` 会按字母重排），
/// 保证「读盘 → 编辑器 → 写盘」往返不再错序。
pub fn render_config_text(app: &AppType, value: &Value) -> Result<String> {
    match app {
        AppType::Codex => render_codex_config_preserving_order(value),
        _ => Ok(serde_json::to_string_pretty(value)?),
    }
}

/// 把路由与通用两段文本合回一份完整配置文本
///
/// 残余冲突以路由为准（routing 的键先于同名 common 键取入，填入者不再被后者写入），
/// 与 `compose_layered_config` 保持同一规则与同一深度排序。
pub fn merge_config_text(app: &AppType, routing_text: &str, common_text: &str) -> Result<String> {
    let routing = split_config_text(app, routing_text)?;
    let common = split_config_text(app, common_text)?;

    let mut merged = Map::new();
    for source in [
        &routing.routing,
        &routing.common,
        &common.routing,
        &common.common,
    ] {
        if let Some(map) = source.as_object() {
            for (key, value) in map {
                if !merged.contains_key(key) {
                    merged.insert(key.clone(), value.clone());
                }
            }
        }
    }
    render_config_text(app, &Value::Object(merged))
}

// ========== Harness 配置监听 ==========

/// 该应用的 Harness 实际配置文件路径
pub fn live_config_path(app: &AppType) -> Option<std::path::PathBuf> {
    match app {
        AppType::Codex => Some(crate::codex_config::get_codex_config_path()),
        AppType::Claude => Some(crate::config::get_claude_settings_path()),
        AppType::Gemini => Some(crate::gemini_config::get_gemini_settings_path()),
        _ => None,
    }
}

/// 廉价签名：大小与修改时间
fn live_config_signature(app: &AppType) -> String {
    let Some(path) = live_config_path(app) else {
        return String::new();
    };
    match std::fs::metadata(&path) {
        Ok(meta) => {
            let modified = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            format!("{}|{}", meta.len(), modified)
        }
        Err(_) => String::new(),
    }
}

/// Harness 实际配置监听器
///
/// 与全局提示词同一模型：编辑器打开期间存活，丢弃即停。
/// 外部修改时磁盘版本立即取代 Lite 未保存草稿。
pub struct LiveConfigWatcher {
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl LiveConfigWatcher {
    pub fn watch<F>(app: AppType, on_change: F) -> std::result::Result<Self, crate::error::AppError>
    where
        F: Fn() + Send + 'static,
    {
        let signature_app = app.clone();
        let (stop, thread) = crate::discovery::spawn_poll_watcher(
            "live-config-watch",
            move || live_config_signature(&signature_app),
            on_change,
        )?;
        Ok(Self {
            stop,
            thread: Some(thread),
        })
    }
}

impl Drop for LiveConfigWatcher {
    fn drop(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::Release);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}
