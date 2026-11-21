import { describe, it, expect } from "vitest";
import { readFileSync } from "node:fs";

const read = (p: string) => readFileSync(p, "utf8");

describe("140 剩余蓝色操作按钮与选中型控件收口", () => {
  it("设置导入导出主按钮为 primary", () => {
    const s = read("src/components/settings/ImportExportSection.tsx");
    expect(s).not.toContain("bg-blue-500 hover:bg-blue-600");
    expect(s).toContain("bg-primary");
  });

  it("供应商预设选中态为 primary", () => {
    const s = read("src/components/providers/forms/ProviderPresetSelector.tsx");
    expect(s).not.toContain("bg-blue-500 text-white");
  });

  it("侧栏 app 按钮与选中态为 primary", () => {
    const s = read("src/config/appConfig.tsx");
    expect(s).not.toContain("bg-blue-500/10");
    expect(s).not.toContain("text-blue-600");
  });

  it("MCP 向导 checkbox accent 与 textarea 焦点环为 primary", () => {
    const s = read("src/components/mcp/McpWizardModal.tsx");
    expect(s).not.toContain("accent-blue-500");
    expect(s).not.toContain("focus:ring-blue-500/20");
  });

  it("ui input/textarea 与 ApiKeyInput 焦点环为 primary", () => {
    for (const p of [
      "src/components/ui/input.tsx",
      "src/components/ui/textarea.tsx",
      "src/components/providers/forms/ApiKeyInput.tsx",
    ]) {
      expect(read(p), p).not.toContain("focus:ring-blue-500/20");
    }
  });

  it("会话管理器操作按钮为 primary", () => {
    const s = read("src/components/sessions/SessionManagerPage.tsx");
    expect(s).not.toContain("bg-blue-50 text-blue-600");
  });

  it("Skills 面板按钮 hover 为 primary", () => {
    const s = read("src/components/skills/UnifiedSkillsPanel.tsx");
    expect(s).not.toContain("hover:text-blue-500");
  });

  it("端点测速选中指示为 primary", () => {
    const s = read("src/components/providers/forms/EndpointSpeedTest.tsx");
    expect(s).not.toContain("bg-blue-500 dark:bg-blue-400");
  });

  it("Hermes/OpenClaw 选中态为 primary", () => {
    expect(
      read("src/components/providers/forms/HermesFormFields.tsx"),
    ).not.toContain("bg-blue-500/15 text-blue-600");
    expect(
      read("src/components/providers/forms/OpenClawFormFields.tsx"),
    ).not.toContain("bg-blue-500/15 text-blue-600");
  });

  it("设置页/窗口行为/确认弹窗图标为 primary", () => {
    for (const p of [
      "src/components/settings/SettingsPage.tsx",
      "src/components/settings/WindowSettings.tsx",
      "src/components/ConfirmDialog.tsx",
    ]) {
      expect(read(p), p).not.toContain("text-blue-500");
    }
  });

  it("JsonEditor 格式化按钮 hover 为 primary", () => {
    const s = read("src/components/JsonEditor.tsx");
    expect(s).not.toContain("hover:text-blue-600");
  });

  it("信息提示面板改为中性色(Codex/Gemini 通用配置模态、Gemini 表单、Skills 确认、代理 Alert)", () => {
    for (const p of [
      "src/components/providers/forms/CodexCommonConfigModal.tsx",
      "src/components/providers/forms/GeminiCommonConfigModal.tsx",
      "src/components/providers/forms/GeminiFormFields.tsx",
      "src/components/deeplink/SkillConfirmation.tsx",
      "src/components/proxy/FailoverQueueManager.tsx",
      "src/components/proxy/AutoFailoverConfigPanel.tsx",
    ]) {
      const s = read(p);
      expect(s, p).not.toContain("border-blue-500/40 bg-blue-500/10");
      expect(s, p).not.toContain("bg-blue-50");
      expect(s, p).not.toContain("text-blue-600");
    }
  });

  it("边界保留: URL/模型链接、会话消息、日志级别色不动", () => {
    expect(read("src/components/providers/ProviderCard.tsx")).toContain(
      "text-blue-500",
    );
    expect(read("src/components/ui/button.tsx")).toContain(
      'link: "text-blue-500',
    );
    expect(read("src/components/settings/LogConfigPanel.tsx")).toContain(
      "text-blue-500",
    );
  });
});
