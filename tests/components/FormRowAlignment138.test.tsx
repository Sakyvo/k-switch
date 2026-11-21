import { describe, it, expect } from "vitest";
import { readFileSync } from "node:fs";

const claude = readFileSync(
  "src/components/providers/forms/ClaudeFormFields.tsx",
  "utf8",
);
const codex = readFileSync(
  "src/components/providers/forms/CodexFormFields.tsx",
  "utf8",
);
const endpoint = readFileSync(
  "src/components/providers/forms/shared/EndpointField.tsx",
  "utf8",
);
const apiKey = readFileSync(
  "src/components/providers/forms/ApiKeyInput.tsx",
  "utf8",
);
const piModels = readFileSync("src/components/pi/PiModelsEditor.tsx", "utf8");

describe("138/139 pi 表头对齐 + claude/codex 字段行统一", () => {
  it("138: EndpointField 与 PiModelsEditor 的表头行统一 h-9 行高", () => {
    expect(endpoint).toContain("flex h-9 flex-wrap items-center");
    expect(piModels).toContain("flex h-9 items-center justify-between");
  });

  it("139/141: claude/codex 提示改为灯泡 tooltip，不再有黑条", () => {
    // 141: 提示从字段组内黑条改为「管理与测速」左侧灯泡的 hover tooltip
    expect(claude).toContain("hintInTooltip");
    expect(codex).toContain("hintInTooltip");
    expect(claude).not.toContain("hintNode");
    expect(codex).not.toContain("hintNode");
    expect(claude).not.toContain("bg-gray-950");
    expect(codex).not.toContain("bg-gray-950");
  });

  it("139: ApiKeyInput 与 EndpointField 输入高度统一为 h-9", () => {
    expect(apiKey).toContain("h-9");
    expect(apiKey).not.toMatch(/px-3 py-2 pr-10/);
  });
});
