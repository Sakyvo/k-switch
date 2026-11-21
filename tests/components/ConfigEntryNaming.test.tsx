import { describe, it, expect } from "vitest";
import { readFileSync } from "node:fs";

describe("130 config entry dedup & naming", () => {
  const zh = readFileSync("src/i18n/locales/zh.json", "utf8");
  const form = readFileSync(
    "src/components/providers/forms/ProviderForm.tsx",
    "utf8",
  );

  it("三条入口第一项更名「供应商配置」", () => {
    const block = zh.slice(zh.indexOf('"layeredConfig"'));
    expect(block).toContain('"routingSection": "供应商配置"');
    expect(block).toContain('"routingSubpage": "供应商配置"');
    expect(zh).not.toContain('"routingSection": "供应商路由配置"');
    expect(zh).not.toContain('"routingSubpage": "供应商路由配置"');
  });

  it("Claude 表单不再渲染旧通用配置档案行；Codex 不再有重复档案行", () => {
    // Claude 分支（默认 fallback 分支）只保留 ConfigSectionsEntryArea
    const claudeBranch = form.slice(
      form.indexOf(
        ") : (\n              <>\n                <CommonConfigProfiles",
      ),
    );
    expect(claudeBranch).not.toContain("<CommonConfigProfiles");
  });

  it("Codex 旧档案重复块已移除，只保留按钮入口", () => {
    const codexStart = form.indexOf('{appId === "codex" ? (');
    const geminiStart = form.indexOf(': appId === "gemini" ? (');
    const codexBranch = form.slice(codexStart, geminiStart);
    expect(codexBranch).not.toContain("<CommonConfigProfiles");
    expect(codexBranch).not.toContain("<ConfigSectionsEntryArea");
    // 入口位置由 ProviderConfigHeader.test.tsx 验证。
  });
});
