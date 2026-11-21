import type { AppId } from "@/lib/api/types";
import type { Provider, UniversalProvider } from "@/types";
import { extractCodexBaseUrl } from "@/utils/providerConfigUtils";

/**
 * 098：供应商图标不再可存储/可选，渲染时按 base url 推断官方身份。
 * 仅官方主机（精确主机名匹配，防仿冒域）命中对应图标；其余走默认首字母兜底。
 */
const OFFICIAL_ICON_BY_HOST: Record<string, string> = {
  "api.anthropic.com": "anthropic",
  "api.openai.com": "openai",
};

export function officialIconForBaseUrl(
  baseUrl?: string | null,
): string | undefined {
  if (!baseUrl) return undefined;
  try {
    return OFFICIAL_ICON_BY_HOST[new URL(baseUrl).hostname];
  } catch {
    return undefined;
  }
}

/**
 * 推断供应商图标：claude/codex 按各自配置的 base url 判定；
 * 未配置 base url 视为使用官方默认端点（即官方身份）。
 * 其他应用不参与推断（无官方图标概念）。
 */
export function deriveProviderIcon(
  provider: Pick<Provider, "settingsConfig">,
  appId: AppId,
): string | undefined {
  if (appId === "claude") {
    const env = provider.settingsConfig?.env as
      | Record<string, unknown>
      | undefined;
    const baseUrl =
      typeof env?.ANTHROPIC_BASE_URL === "string"
        ? env.ANTHROPIC_BASE_URL
        : undefined;
    if (baseUrl === undefined || baseUrl.trim() === "") return "anthropic";
    return officialIconForBaseUrl(baseUrl);
  }
  if (appId === "codex") {
    const config = provider.settingsConfig?.config;
    const baseUrl =
      typeof config === "string" && config.trim() !== ""
        ? extractCodexBaseUrl(config)
        : undefined;
    if (baseUrl === undefined || baseUrl.trim() === "") return "openai";
    return officialIconForBaseUrl(baseUrl);
  }
  return undefined;
}

/** universal（claude-desktop 等）卡片的 base url 直接字段推断 */
export function deriveUniversalIcon(
  provider: Pick<UniversalProvider, "baseUrl">,
): string | undefined {
  const baseUrl = provider.baseUrl;
  if (!baseUrl || baseUrl.trim() === "") return undefined;
  return officialIconForBaseUrl(baseUrl);
}
