import { readFileSync } from "node:fs";
import { resolve } from "node:path";

import { describe, expect, it } from "vitest";

const read = (p: string) => readFileSync(resolve(p), "utf8");

/**
 * 121:三家分层配置编辑器从「内联渲染编辑器」改为「按钮行入口 + FullScreenPanel 子页」。
 * 编辑器组件本体(ClaudeLayeredConfigEditor / CodexConfigEditor / GeminiConfigEditor)
 * 原样复用,只是渲染位置从表单移入子页。
 */
const FORM = "src/components/providers/forms/ProviderForm.tsx";

describe("121 配置三段按钮行入口", () => {
  it("ProviderForm 不再内联渲染三家分层编辑器(组件引用移入子页文件)", () => {
    const src = read(FORM);
    expect(src).not.toContain("<ClaudeLayeredConfigEditor");
    expect(src).not.toContain("<CodexConfigEditor");
    expect(src).not.toContain("<GeminiConfigEditor");
  });

  it("新建 ConfigSectionsEntryArea 组件:三条按钮行 + 子页复用原编辑器", () => {
    const area = read(
      "src/components/providers/forms/ConfigSectionsEntryArea.tsx",
    );
    expect(area).toContain("<FullScreenPanel");
    expect(area).toContain("<ClaudeLayeredConfigEditor");
    expect(area).toContain("<CodexConfigEditor");
    expect(area).toContain("<GeminiConfigEditor");
    // 三条入口(路由配置/通用配置/有效配置)
    expect(area).toContain("layeredConfig.routingSection");
    expect(area).toContain("layeredConfig.commonSection");
    expect(area).toContain("layeredConfig.effectiveSection");
    // 通用配置档案行(直接保存通道)不在此组件内——保持表单里的 CommonConfigProfiles
  });

  it("ProviderForm 渲染 ConfigSectionsEntryArea(在原编辑器位置)", () => {
    const src = read(FORM);
    expect(src).toContain("<ConfigSectionsEntryArea");
  });

  it("编辑器 handle refs 仍可达(子页内渲染时保存链路不断)", () => {
    const area = read(
      "src/components/providers/forms/ConfigSectionsEntryArea.tsx",
    );
    // 子页关闭时编辑器卸载,handle 引用通过 forwardRef 上提到表单
    expect(area).toContain("claudeEditorRef");
    expect(area).toContain("codexEditorRef");
    expect(area).toContain("geminiEditorRef");
  });
});
