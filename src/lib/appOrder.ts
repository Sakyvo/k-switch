import type { AppId } from "@/lib/api";
import type { VisibleApps } from "@/types";

/**
 * 八个 Harness 应用的唯一规范顺序：
 * Claude Code → Codex → pi → OpenCode → Hermes → OpenClaw → Gemini → Claude Desktop。
 * 设置页「主页面显示」、顶栏 AppSwitcher、默认激活 fallback 三处共用本常量。
 */
export const APP_ORDER: AppId[] = [
  "claude",
  "codex",
  "pi",
  "opencode",
  "hermes",
  "openclaw",
  "gemini",
  "claude-desktop",
];

/** 返回生效顺序中第一个可见的应用;全部不可见时回退到 claude。 */
export function getFirstVisibleApp(
  visibleApps: VisibleApps,
  customOrder?: AppId[] | null,
): AppId {
  return resolveAppOrder(customOrder).find((id) => visibleApps[id]) ?? "claude";
}

/**
 * 解析生效的应用顺序:用户自定义顺序(仅保留合法且未丢失的应用)优先,
 * 未出现在自定义顺序中的应用按规范顺序补在末尾。
 */
export function resolveAppOrder(customOrder?: AppId[] | null): AppId[] {
  if (!customOrder || customOrder.length === 0) return [...APP_ORDER];
  const valid = customOrder.filter((id) => APP_ORDER.includes(id));
  const missing = APP_ORDER.filter((id) => !valid.includes(id));
  return [...valid, ...missing];
}

/**
 * 将某个应用从 from 移到 to,返回新顺序。索引非法时返回原顺序。
 * 供「主页面显示」拖拽结束时直接落盘使用。
 */
export function moveApp(order: AppId[], from: number, to: number): AppId[] {
  if (from < 0 || to < 0 || from >= order.length || to >= order.length) {
    return order;
  }
  if (from === to) return order;
  const next = [...order];
  const [moved] = next.splice(from, 1);
  next.splice(to, 0, moved);
  return next;
}
