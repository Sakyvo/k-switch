import { describe, it, expect } from "vitest";
import { readFileSync } from "node:fs";

const panel = readFileSync("src/components/common/FullScreenPanel.tsx", "utf8");
const pi = readFileSync("src/components/pi/PiProviderFormPanel.tsx", "utf8");
const form = readFileSync(
  "src/components/providers/forms/ProviderForm.tsx",
  "utf8",
);

describe("129 unified fullscreen content width & column alignment", () => {
  it("FullScreenPanel 内容区统一居中 max-w-6xl，子组件不再各自 max-w", () => {
    expect(panel).toContain("mx-auto w-full max-w-6xl px-6 py-6 space-y-6");
    expect(pi).not.toContain("max-w-5xl");
  });

  it("Claude/Codex 表单顶部无额外全宽撑满容器（沿用面板统一宽度）", () => {
    expect(form).not.toMatch(/className="[^"]*max-w-(7xl|full)/);
  });

  it("pi 双列宽 grid 保持 min-[1000px] 语义不变", () => {
    expect(pi).toContain("min-[1000px]:grid-cols-2");
  });
});
