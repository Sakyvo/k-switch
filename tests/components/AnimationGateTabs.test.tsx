import { describe, it, expect } from "vitest";
import { readFileSync } from "node:fs";

describe("128 animation gate covers settings tabs & nested motion", () => {
  const page = readFileSync("src/components/settings/SettingsPage.tsx", "utf8");
  const win = readFileSync(
    "src/components/settings/WindowSettings.tsx",
    "utf8",
  );
  const proxy = readFileSync(
    "src/components/settings/ProxyTabContent.tsx",
    "utf8",
  );

  it("SettingsPage 传递 settingsTransitionDuration 给 WindowSettings 与 ProxyTabContent", () => {
    expect(page).toMatch(/<WindowSettings[\s\S]*?transitionDuration=\{/);
    expect(page).toMatch(/<ProxyTabContent[\s\S]*?transitionDuration=\{/);
  });

  it("WindowSettings/ProxyTabContent 内嵌 motion 不再写死 duration", () => {
    expect(win).not.toContain("duration: 0.3");
    expect(proxy).not.toContain("duration: 0.3");
    expect(win).toContain("transitionDuration");
    expect(proxy).toContain("transitionDuration");
  });

  it("关闭动画时 settingsTransitionDuration 走统一门控（关闭或 0.00 归零）", () => {
    // 188：时长统一由 pageTransitionDuration 计算，开关与倍率共同门控
    expect(page).toContain("pageTransitionDuration(");
    expect(page).toContain("pageAnimations !== false");
  });
});
