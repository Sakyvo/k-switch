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
const zh = JSON.parse(readFileSync("src/i18n/locales/zh.json", "utf8"));
const en = JSON.parse(readFileSync("src/i18n/locales/en.json", "utf8"));
const ja = JSON.parse(readFileSync("src/i18n/locales/ja.json", "utf8"));

describe("131 claude/codex form labels & layout", () => {
  it("Claude: 实际请求 / 1M 更名,1M 说明已移除", () => {
    expect(zh.providerForm.requestModelLabel).toBe("实际请求");
    expect(zh.providerForm.modelOneMHeader).toBe("1M");
    expect(zh.providerForm.modelMappingHint).not.toContain("1M");
    expect(en.providerForm.requestModelLabel).toBe("Actual Request");
    expect(ja.providerForm.modelOneMHeader).toBe("1M");
  });

  it("Claude: 模型角色列压缩,显示名称/实际请求列变宽", () => {
    expect(claude).toContain("grid-cols-[56px_1fr_1fr_64px]");
    expect(claude).not.toContain("120px_1fr_minmax");
  });

  it("Codex: 标题更名模型映射、外层边缘卡片移除,三语键补齐", () => {
    expect(zh.codexConfig.menuMappingsTitle).toBe("模型映射");
    expect(en.codexConfig.menuMappingsTitle).toBe("Model Mappings");
    expect(ja.codexConfig.menuMappingsTitle).toBe("モデルマッピング");
    expect(codex).toContain('t("codexConfig.menuMappingsTitle"');
    expect(codex).not.toContain(
      "space-y-3 rounded-lg border border-border-default p-4",
    );
    for (const key of [
      "menuMappingsHint",
      "addMenuMapping",
      "mappingDisplayName",
      "mappingActualModel",
    ]) {
      expect(zh.codexConfig[key]).toBeTruthy();
      expect(en.codexConfig[key]).toBeTruthy();
      expect(ja.codexConfig[key]).toBeTruthy();
    }
  });

  it("namespaced locale JSON 保持可解析且键集一致 (parity 安全网)", () => {
    for (const [a, b] of [
      [zh.codexConfig, en.codexConfig],
      [en.codexConfig, ja.codexConfig],
    ]) {
      expect(Object.keys(a).sort()).toEqual(Object.keys(b).sort());
    }
  });
});
