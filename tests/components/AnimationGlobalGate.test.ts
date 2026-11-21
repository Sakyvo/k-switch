import { describe, expect, it } from "vitest";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

const read = (p: string) => readFileSync(resolve(p), "utf8");

describe("124 动画开关全局门控", () => {
  it("index.css 含 html.animations-off 抑制规则(0s 时长全局生效)", () => {
    const css = read("src/index.css");
    expect(css).toContain("html.animations-off");
    expect(css).toContain("animation-duration: 0s");
    expect(css).toContain("transition-duration: 0s");
  });

  it("色彩淡入豁免: transition-colors 保留时长", () => {
    const css = read("src/index.css");
    const gate = css.slice(css.indexOf("html.animations-off"));
    expect(gate).toContain(".transition-colors");
  });

  it("加载指示豁免: animate-spin / animate-pulse 恢复原时长", () => {
    const css = read("src/index.css");
    const gate = css.slice(css.indexOf("html.animations-off"));
    expect(gate).toContain(".animate-spin");
    expect(gate).toContain("animation-duration: 1s");
    expect(gate).toContain(".animate-pulse");
    expect(gate).toContain("animation-duration: 2s");
  });

  it("门控由 App 挂载,读取 pageAnimations 设置", () => {
    const app = read("src/App.tsx");
    expect(app).toContain("usePageAnimationsGate");
    const hook = read("src/hooks/usePageAnimationsGate.ts");
    expect(hook).toContain("pageAnimations !== false");
  });
});
