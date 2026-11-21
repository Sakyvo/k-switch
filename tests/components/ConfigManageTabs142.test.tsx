import { describe, it, expect } from "vitest";
import { readFileSync } from "node:fs";

const read = (p: string) => readFileSync(p, "utf8");
const area = read("src/components/providers/forms/ConfigSectionsEntryArea.tsx");
const claudeEd = read(
  "src/components/providers/forms/ClaudeLayeredConfigEditor.tsx",
);
const codexEd = read("src/components/providers/forms/CodexConfigEditor.tsx");
const geminiEd = read("src/components/providers/forms/GeminiConfigEditor.tsx");
const commonEd = read("src/components/providers/forms/CommonConfigEditor.tsx");
const codexFields = read("src/components/providers/forms/CodexFormFields.tsx");

describe("142 配置管理统一入口与 Tabs", () => {
  it("主页只有单一配置管理按钮,不再渲染三条入口", () => {
    expect(area).toContain("config-manage-entry");
    expect(area).not.toContain("config-section-entry-");
  });

  it("子页为单一 FullScreenPanel + 顶部 Tabs(返回由面板壳承担)", () => {
    expect(area).toContain("TabsList");
    for (const v of [
      'value="routing"',
      'value="common"',
      'value="effective"',
    ]) {
      expect(area).toContain(v);
    }
    // 路由编辑器常驻挂载(保持 ref/保存链路),用 hidden 切换
    expect(area).toMatch(/forceMount|hidden/);
  });

  it("每个 Tab 只渲染自己的内容:编辑器支持 sections 且去重", () => {
    for (const ed of [claudeEd, codexEd, geminiEd]) {
      expect(ed).toContain("sections");
    }
    // effective 不再是占位文字,接入 EffectiveConfigPreview
    expect(area).toContain("EffectiveConfigPreview");
    expect(area).not.toMatch(/\{section === "effective" && \(\s*<p/);
  });

  it("codex 模型映射在模型名称之前(互换)", () => {
    const mappingIdx = codexFields.indexOf("onModelMappingsChange &&");
    const nameIdx = codexFields.indexOf('htmlFor="codexModelName"');
    expect(mappingIdx).toBeGreaterThan(-1);
    expect(nameIdx).toBeGreaterThan(-1);
    expect(mappingIdx).toBeLessThan(nameIdx);
  });

  // 170 的图标与顶栏归属由 ProviderConfigHeader.test.tsx 覆盖。
});

describe("143 移除供应商配置快捷控件", () => {
  it("CommonConfigEditor 不再渲染快捷 checkbox 行", () => {
    expect(commonEd).not.toContain('type="checkbox"');
    for (const key of [
      "hideAttribution",
      "teammates",
      "enableToolSearch",
      "effortMax",
      "disableAutoUpgrade",
    ]) {
      expect(commonEd).not.toContain(`handleToggle("${key}"`);
    }
  });
});

describe("144 有效配置主文件预览", () => {
  it("有效配置由当前路由拆分 + 通用片段合并生成", () => {
    expect(area).toContain("splitProviderConfigText");
    // EffectiveConfigPreview 经 effectiveFiles 合并生成主文件
    const preview = read(
      "src/components/providers/forms/EffectiveConfigPreview.tsx",
    );
    expect(preview).toContain("effectiveFiles");
    expect(area).toContain("<EffectiveConfigPreview");
  });

  it("空输入显示原因说明而非空白", () => {
    expect(area).toMatch(/effectiveEmpty|空态|没有可生成/);
  });
});

describe("145 文件级快照脏检", () => {
  it("进入子页后等 hydration 建快照,Tab 切换不重置", () => {
    expect(area).toContain("snapshotRef");
    expect(area).toContain("hydrated");
  });

  it("放弃恢复进入快照", () => {
    expect(area).toContain("onRoutingChange(snapshot.routing)");
  });
});
