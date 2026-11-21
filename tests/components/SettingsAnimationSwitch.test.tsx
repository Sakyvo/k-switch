import { readFileSync } from "node:fs";
import { resolve } from "node:path";

import { describe, expect, it } from "vitest";

const read = (p: string) => readFileSync(resolve(p), "utf8");

describe("动画开关覆盖设置页（116）", () => {
  it("设置页 Tab 内容动画由 pageAnimations 决定时长", () => {
    const src = read("src/components/settings/SettingsPage.tsx");
    // 三处 motion.div 的 transition 不再写死 0.3
    expect(src).not.toMatch(/transition=\{\{\s*duration:\s*0\.3\s*\}\}/);
    expect(src).toContain("settingsTransitionDuration");
  });

  it("关闭动画时时长归零（App 与设置页同源判定）", () => {
    // 188：两侧统一走 pageTransitionDuration，关闭或 0.00 倍率都归零
    const settings = read("src/components/settings/SettingsPage.tsx");
    expect(settings).toContain("pageTransitionDuration(");
    expect(settings).toContain("pageAnimations !== false");
    const app = read("src/App.tsx");
    expect(app).toContain("pageTransitionDurationFor(");
    expect(app).toContain("pageAnimations !== false");
  });
});
