import { readFileSync } from "node:fs";
import { resolve } from "node:path";

import { render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { AppVisibilitySettings } from "@/components/settings/AppVisibilitySettings";
import type { SettingsFormState } from "@/hooks/useSettings";

vi.mock("react-i18next", () => ({
  useTranslation: () => ({ t: (key: string) => key }),
}));

const settings = {
  visibleApps: {
    claude: true,
    "claude-desktop": true,
    codex: true,
    gemini: true,
    opencode: true,
    openclaw: true,
    hermes: true,
    pi: true,
  },
} as SettingsFormState;

describe("AppVisibilitySettings canonical order", () => {
  it("renders one button per app in the canonical order, pi exactly once", () => {
    render(<AppVisibilitySettings settings={settings} onChange={vi.fn()} />);

    // 拖拽把手拆分后每个 app 含把手按钮与主体按钮两枚;
    // 用主体专属 aria-label `app-chip-*` 过滤。
    const texts = screen
      .getAllByRole("button")
      .filter((b) =>
        (b.getAttribute("aria-label") ?? "").startsWith("app-chip-"),
      )
      .map((button) => button.textContent ?? "")
      .map((text) => text.slice(Math.max(0, text.indexOf("apps."))));

    expect(texts).toEqual([
      "apps.claudeCode",
      "apps.codex",
      "apps.pi",
      "apps.opencode",
      "apps.hermes",
      "apps.openclaw",
      "apps.gemini",
      "apps.claudeDesktop",
    ]);
  });
});

describe("拖拽期间滚动锁定（117）", () => {
  it("锁定与恢复逻辑存在且绑定到 DndContext 生命周期", () => {
    const src = readFileSync(
      resolve("src/components/settings/AppVisibilitySettings.tsx"),
      "utf8",
    );
    expect(src).toContain("lockScrollDuringDrag(event)");
    expect(src).toContain("unlockScrollAfterDrag()");
    // 恢复必须在 onDragEnd 与 onDragCancel 都调用
    const endBlock = src.slice(src.indexOf("onDragEnd"));
    expect(endBlock.slice(0, 200)).toContain("unlockScrollAfterDrag()");
    expect(src.slice(src.indexOf("onDragCancel")).slice(0, 120)).toContain(
      "unlockScrollAfterDrag()",
    );
  });
});
