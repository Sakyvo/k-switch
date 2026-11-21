import { describe, it, expect } from "vitest";
import { readFileSync } from "node:fs";

const read = (p: string) => readFileSync(p, "utf8");
const claude = read("src/components/providers/forms/ClaudeFormFields.tsx");
const area = read("src/components/providers/forms/ConfigSectionsEntryArea.tsx");
const zh = JSON.parse(read("src/i18n/locales/zh.json"));

describe("147 Claude 表单双列排版与模型映射独立", () => {
  it("高级选项折叠区仅含 API 格式与认证字段,模型映射移出", () => {
    const open = claude.indexOf("<CollapsibleContent");
    const close = claude.indexOf("</CollapsibleContent>");
    const inside = claude.slice(open, close);
    expect(inside).toContain("API 格式");
    expect(inside).toContain("认证字段");
    expect(inside).not.toContain("modelMappingLabel");
    expect(inside).not.toContain("fallbackModelLabel");
  });

  it("模型角色 badge 文字水平/垂直居中", () => {
    expect(claude).toContain("flex h-9 items-center justify-center rounded-md");
  });

  it("1M 仅保留表头,行内 checkbox 不再带 1M 文本", () => {
    expect(claude).not.toContain("modelOneMLabel");
    expect(claude).toContain("modelOneMHeader");
  });

  it("实际请求模型 更名为 实际请求", () => {
    expect(zh.providerForm.requestModelLabel).toBe("实际请求");
  });

  it("默认兜底模型不再有 placeholder 与下方说明", () => {
    expect(claude).not.toContain("fallbackModelHint");
    expect(zh.providerForm).not.toHaveProperty("fallbackModelHint");
  });

  // 170 的顶栏入口行为由 ProviderConfigHeader.test.tsx 覆盖。
});

describe("148 Codex 表单字段命名与布局", () => {
  it("模型名称更名为默认兜底模型", () => {
    expect(zh.codexConfig.modelName).toBe("默认兜底模型");
    expect(zh.codexConfig).not.toHaveProperty("modelNameHint");
  });
});

describe("149 配置管理入口单列 + 子页 Tab 全宽", () => {
  it("主页入口不再跨整行,为右列单列宽度", () => {
    expect(area).not.toContain("col-span-full");
    expect(area).not.toContain("w-72");
  });

  it("子页三个 Tab 等宽占满内容区", () => {
    expect(area).toContain("TabsList");
    expect(area).toMatch(/w-full/);
    expect(area).toMatch(/flex-1/);
  });
});

describe("150 具体模型 placeholder 清理", () => {
  it("用户可见的具体模型名 placeholder 全部移除", () => {
    expect(zh.codexConfig).not.toHaveProperty("modelNamePlaceholder");
    expect(zh.providerForm).not.toHaveProperty("modelNamePlaceholder");
    expect(zh.hermes.form).not.toHaveProperty("modelNamePlaceholder");
    expect(zh.hermes.form).not.toHaveProperty("modelIdPlaceholder");
    expect(zh.openclaw).not.toHaveProperty("modelNamePlaceholder");
  });
});
