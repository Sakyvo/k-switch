// 配置相关 API
import { invoke } from "@tauri-apps/api/core";

export type AppType = "claude" | "codex" | "gemini" | "omo" | "omo_slim";

/**
 * 获取 Claude 通用配置片段（已废弃，使用 getCommonConfigSnippet）
 * @returns 通用配置片段（JSON 字符串），如果不存在则返回 null
 * @deprecated 使用 getCommonConfigSnippet('claude') 替代
 */
export async function getClaudeCommonConfigSnippet(): Promise<string | null> {
  return invoke<string | null>("get_claude_common_config_snippet");
}

/**
 * 设置 Claude 通用配置片段（已废弃，使用 setCommonConfigSnippet）
 * @param snippet - 通用配置片段（JSON 字符串）
 * @throws 如果 JSON 格式无效
 * @deprecated 使用 setCommonConfigSnippet('claude', snippet) 替代
 */
export async function setClaudeCommonConfigSnippet(
  snippet: string,
): Promise<void> {
  return invoke("set_claude_common_config_snippet", { snippet });
}

/**
 * 获取通用配置片段（统一接口）
 * @param appType - 应用类型（claude/codex/gemini）
 * @returns 通用配置片段（原始字符串），如果不存在则返回 null
 */
export async function getCommonConfigSnippet(
  appType: AppType,
): Promise<string | null> {
  return invoke<string | null>("get_common_config_snippet", { appType });
}

/**
 * 设置通用配置片段（统一接口）
 * @param appType - 应用类型（claude/codex/gemini）
 * @param snippet - 通用配置片段（原始字符串）
 * @throws 如果格式无效（Claude/Gemini 验证 JSON，Codex 暂不验证）
 */
export async function setCommonConfigSnippet(
  appType: AppType,
  snippet: string,
): Promise<void> {
  return invoke("set_common_config_snippet", { appType, snippet });
}

/**
 * 提取通用配置片段
 *
 * 默认读取当前激活供应商的配置；若传入 `options.settingsConfig`，则从编辑器当前内容提取。
 * 会自动排除差异化字段（API Key、模型配置、端点等），返回可复用的通用配置片段。
 *
 * @param appType - 应用类型（claude/codex/gemini）
 * @param options - 可选：提取来源
 * @returns 提取的通用配置片段（JSON/TOML 字符串）
 */
export type ExtractCommonConfigSnippetOptions = {
  settingsConfig?: string;
};

export async function extractCommonConfigSnippet(
  appType: Exclude<AppType, "omo">,
  options?: ExtractCommonConfigSnippetOptions,
): Promise<string> {
  const args: Record<string, unknown> = { appType };
  const settingsConfig = options?.settingsConfig;

  if (typeof settingsConfig === "string" && settingsConfig.trim()) {
    args.settingsConfig = settingsConfig;
  }

  return invoke<string>("extract_common_config_snippet", args);
}

// ========== 分层配置 ==========

/** 合并结果中某一条目的来源层 */
export type ConfigSource = "routing" | "common" | "localRouteOverlay";

export interface ProvenanceEntry {
  path: string;
  source: ConfigSource;
}

export interface LayeredConfig {
  routing: Record<string, unknown>;
  common: Record<string, unknown>;
  merged: Record<string, unknown>;
  provenance: ProvenanceEntry[];
}

/**
 * 合成有效配置，并返回每个条目的来源层。
 *
 * `common` 省略表示使用 `default`：由后端直接读取该 Harness 的磁盘实时视图，
 * 前端不持有磁盘镜像。
 */
export async function composeLayeredConfig(
  app: Exclude<AppType, "omo" | "omo_slim">,
  routing: Record<string, unknown>,
  common?: Record<string, unknown>,
): Promise<LayeredConfig> {
  return invoke<LayeredConfig>("compose_provider_layered_config", {
    app,
    routing,
    common,
  });
}

export interface EffectiveLine {
  source: ConfigSource | null;
}

export interface EffectiveFile {
  label: string;
  language: "json" | "toml" | "env";
  content: string;
  missing: boolean;
  lines: EffectiveLine[];
}

/** 渲染该应用将写入 Harness 的全部有效配置文件（规范化原生文本，凭据已脱敏，附行来源）。 */
export async function effectiveFiles(
  app: Exclude<AppType, "omo" | "omo_slim">,
  routing: Record<string, unknown>,
  common?: Record<string, unknown>,
): Promise<EffectiveFile[]> {
  return invoke<EffectiveFile[]>("effective_files", {
    app,
    routing,
    common,
  });
}

/** 读取 `default` 通用配置（磁盘实时视图，已剥离路由字段） */
export async function readDefaultCommonConfig(
  app: Exclude<AppType, "omo" | "omo_slim">,
): Promise<Record<string, unknown>> {
  return invoke("read_default_common_config", { app });
}

/** 保存 `default` 通用配置：只原子改写磁盘上的通用部分 */
export async function saveDefaultCommonConfig(
  app: Exclude<AppType, "omo" | "omo_slim">,
  common: Record<string, unknown>,
): Promise<void> {
  await invoke("save_default_common_config", { app, common });
}

export interface SplitConfigText {
  routing: Record<string, unknown>;
  common: Record<string, unknown>;
  routingText: string;
  commonText: string;
}

/** 把一份完整配置文本拆成路由与通用两段（解析在后端） */
export async function splitProviderConfigText(
  app: Exclude<AppType, "omo" | "omo_slim">,
  text: string,
): Promise<SplitConfigText> {
  return invoke("split_provider_config_text", { app, text });
}

/** 把两段文本合回一份完整配置文本 */
export async function mergeProviderConfigText(
  app: Exclude<AppType, "omo" | "omo_slim">,
  routingText: string,
  commonText: string,
): Promise<string> {
  return invoke("merge_provider_config_text", { app, routingText, commonText });
}

/** 校验结果里的一条问题，只含字段路径 */
export interface ConfigIssue {
  path: string;
}

export interface ValidationOutcome {
  /** 必须拒绝保存 */
  errors: ConfigIssue[];
}
