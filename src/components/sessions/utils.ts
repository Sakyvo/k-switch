import type { ReactNode } from "react";
import { createElement } from "react";
import { APP_ORDER } from "@/lib/appOrder";
import type { AppId } from "@/lib/api";
import { SessionMessage, SessionMeta } from "@/types";

/** 虚拟列表估值的上下界，避免极端消息把首帧偏移拉飞。 */
const ESTIMATED_SIZE_MIN = 48;
const ESTIMATED_SIZE_MAX = 900;

/**
 * 会话消息的虚拟列表估值。
 *
 * 必须计入 `blocks`：助手消息的体积大多在工具结果/代码块里，`content`
 * 反而很短；只按 `content` 估会严重低估，放大跳转时的逐帧校正次数。
 */
export const estimateMessageSize = (message: SessionMessage): number => {
  let size = 24 + (message.content?.length ?? 0) / 2;

  for (const block of message.blocks ?? []) {
    switch (block.type) {
      case "toolResult":
        size += 120;
        break;
      case "image":
        size += 160;
        break;
      case "text":
        size += 24 + block.text.length / 2;
        break;
      default:
        size += 56;
    }
  }

  return Math.min(
    ESTIMATED_SIZE_MAX,
    Math.max(ESTIMATED_SIZE_MIN, Math.round(size)),
  );
};

export const getSessionKey = (session: SessionMeta) =>
  `${session.providerId}:${session.sessionId}:${session.sourcePath ?? ""}`;

/** 会话过滤菜单的显示名：产品名不翻译，与各 app 的官方叫法对齐。 */
const SESSION_PROVIDER_LABELS: Record<string, string> = {
  claude: "Claude Code",
  codex: "Codex",
  pi: "pi",
  opencode: "OpenCode",
  hermes: "Hermes",
  openclaw: "OpenClaw",
  gemini: "Gemini CLI",
};

/**
 * 会话过滤菜单项：由规范应用顺序派生，去掉无会话能力的 Claude Desktop。
 * 单一来源是 `APP_ORDER`，不要另起手写清单。
 */
export const getSessionProviderFilters = (): {
  id: AppId;
  label: string;
}[] =>
  APP_ORDER.filter((id) => id !== "claude-desktop").map((id) => ({
    id,
    label: SESSION_PROVIDER_LABELS[id] ?? id,
  }));

export const getBaseName = (value?: string | null) => {
  if (!value) return "";
  const trimmed = value.trim();
  if (!trimmed) return "";
  const normalized = trimmed.replace(/[\\/]+$/, "");
  const parts = normalized.split(/[\\/]/).filter(Boolean);
  return parts[parts.length - 1] || trimmed;
};

export const formatTimestamp = (value?: number) => {
  if (!value) return "";
  return new Date(value).toLocaleString();
};

export const formatRelativeTime = (
  value: number | undefined,
  t: (key: string, options?: Record<string, unknown>) => string,
) => {
  if (!value) return "";
  const now = Date.now();
  const diff = now - value;
  const minutes = Math.floor(diff / 60000);
  const hours = Math.floor(diff / 3600000);
  const days = Math.floor(diff / 86400000);

  if (minutes < 1) return t("sessionManager.justNow");
  if (minutes < 60) return t("sessionManager.minutesAgo", { count: minutes });
  if (hours < 24) return t("sessionManager.hoursAgo", { count: hours });
  if (days < 7) return t("sessionManager.daysAgo", { count: days });
  return new Date(value).toLocaleDateString();
};

export const getProviderLabel = (
  providerId: string,
  t: (key: string) => string,
) => {
  const key = `apps.${providerId}`;
  const translated = t(key);
  return translated === key ? providerId : translated;
};

// 根据 providerId 获取对应的图标名称
export const getProviderIconName = (providerId: string) => {
  if (providerId === "codex") return "openai";
  if (providerId === "claude") return "claude";
  if (providerId === "opencode") return "opencode";
  if (providerId === "openclaw") return "openclaw";
  if (providerId === "pi") return "pi";
  return providerId;
};

export const getRoleTone = (role: string) => {
  const normalized = role.toLowerCase();
  if (normalized === "assistant") return "text-blue-500";
  if (normalized === "user") return "text-emerald-500";
  if (normalized === "system") return "text-kaiser-500";
  if (normalized === "tool") return "text-purple-500";
  return "text-muted-foreground";
};

export const getRoleLabel = (role: string, t: (key: string) => string) => {
  const normalized = role.toLowerCase();
  if (normalized === "assistant") return "AI";
  if (normalized === "user") return t("sessionManager.roleUser");
  if (normalized === "system") return t("sessionManager.roleSystem");
  if (normalized === "tool") return t("sessionManager.roleTool");
  return role;
};

export const formatSessionTitle = (session: SessionMeta) => {
  return (
    session.title ||
    getBaseName(session.projectDir) ||
    session.sessionId.slice(0, 8)
  );
};

export const highlightText = (text: string, query: string): ReactNode => {
  if (!query) return text;
  const escaped = query.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const parts = text.split(new RegExp(`(${escaped})`, "gi"));
  if (parts.length === 1) return text;
  return parts.map((part, i) =>
    i % 2 === 1
      ? createElement(
          "mark",
          {
            key: i,
            className:
              "bg-yellow-200/60 dark:bg-yellow-500/30 text-inherit rounded-sm px-0.5",
          },
          part,
        )
      : part,
  );
};
