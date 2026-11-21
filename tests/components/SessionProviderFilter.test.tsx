import { renderHook } from "@testing-library/react";
import { describe, expect, it } from "vitest";

import { getSessionProviderFilters } from "@/components/sessions/utils";
import { hasIcon, isUrlIcon } from "@/icons/extracted";
import { useSessionSearch } from "@/hooks/useSessionSearch";
import { APP_ORDER } from "@/lib/appOrder";
import type { SessionMeta } from "@/types";

const session = (providerId: string, sessionId: string): SessionMeta => ({
  providerId,
  sessionId,
  title: `${providerId} 会话`,
  projectDir: "K:\\Projects\\dev\\k-switch",
  createdAt: 1,
});

describe("getSessionProviderFilters", () => {
  it("按 APP_ORDER 派生并排除无会话能力的 claude-desktop", () => {
    const ids = getSessionProviderFilters().map((item) => item.id);

    expect(ids).toEqual(APP_ORDER.filter((id) => id !== "claude-desktop"));
  });

  it("包含 pi 与 hermes", () => {
    const ids = getSessionProviderFilters().map((item) => item.id);

    expect(ids).toContain("pi");
    expect(ids).toContain("hermes");
  });

  it("不包含 claude-desktop", () => {
    const ids = getSessionProviderFilters().map((item) => item.id);

    expect(ids).not.toContain("claude-desktop");
  });

  it("每项都有可显示的名称", () => {
    for (const item of getSessionProviderFilters()) {
      expect(item.label.trim().length).toBeGreaterThan(0);
    }
  });

  it("pi 与 hermes 都有可用图标资源", () => {
    for (const id of ["pi", "hermes"]) {
      expect(hasIcon(id) || isUrlIcon(id)).toBe(true);
    }
  });

  it("选中 pi 时列表只剩 pi 会话", () => {
    const sessions = [
      session("pi", "a"),
      session("codex", "b"),
      session("hermes", "c"),
    ];

    const { result } = renderHook(() =>
      useSessionSearch({ sessions, providerFilter: "pi" }),
    );

    expect(result.current.search("").map((s) => s.providerId)).toEqual(["pi"]);
  });
});
