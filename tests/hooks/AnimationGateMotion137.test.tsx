import { describe, it, expect } from "vitest";
import { readFileSync } from "node:fs";

const gate = readFileSync("src/hooks/usePageAnimationsGate.ts", "utf8");

describe("137 动画门控盖住 Framer Motion", () => {
  it("门控 hook 设置 MotionGlobalConfig.skipAnimations", () => {
    expect(gate).toContain("MotionGlobalConfig");
    expect(gate).toContain("skipAnimations");
    expect(gate).toMatch(/skipAnimations = true/);
    expect(gate).toMatch(/skipAnimations = false/);
  });

  it("CSS 门控规则与加载类豁免保持不变", () => {
    const css = readFileSync("src/index.css", "utf8");
    expect(css).toContain("html.animations-off");
    expect(css).toContain(".animate-spin");
    expect(css).toContain(".animate-pulse");
  });
});
