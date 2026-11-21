import { readFileSync } from "node:fs";
import { resolve } from "node:path";

import { describe, expect, it } from "vitest";

const read = (p: string) => readFileSync(resolve(p), "utf8");

describe("113 Claude 表单三段：先按钮化（后续子页迭代）", () => {
  it("编辑器不再输出“通用配置”独立段落标题（并入管理档案通道）", () => {
    const src = read(
      "src/components/providers/forms/ClaudeLayeredConfigEditor.tsx",
    );
    // 通用配置标题由外部按钮行统一承担，编辑器内不再重复标题
    expect(src).not.toContain('t("layeredConfig.commonSection"');
  });

  it("编辑器仍在同一渲染树内保留路由配置与有效配置预览", () => {
    const src = read(
      "src/components/providers/forms/ClaudeLayeredConfigEditor.tsx",
    );
    expect(src).toContain('t("layeredConfig.routingSection"');
    expect(src).toContain("<EffectiveConfigPreview");
  });
});
