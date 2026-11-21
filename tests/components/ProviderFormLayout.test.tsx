import { readFileSync } from "node:fs";
import { resolve } from "node:path";

import { describe, expect, it } from "vitest";

const read = (p: string) => readFileSync(resolve(p), "utf8");

const TWO_COL = "min-[1000px]:grid-cols-2";

describe("表单净化与双列（110→120）", () => {
  it("ProviderForm 不再包裹玻璃卡纸容器", () => {
    const src = read("src/components/providers/forms/ProviderForm.tsx");
    expect(src).not.toContain("glass rounded-xl p-6 border border-white/10");
    expect(src).toContain('className="space-y-6"');
  });

  it("表单字段区在 1000px 断点双列（ProviderForm 包裹容器）", () => {
    const src = read("src/components/providers/forms/ProviderForm.tsx");
    expect(src).toContain(`grid-cols-1 gap-6 ${TWO_COL}`);
  });

  it("pi 表单在 1000px 断点双列", () => {
    const pi = read("src/components/pi/PiProviderFormPanel.tsx");
    expect(pi).toContain(TWO_COL);
    expect(pi).not.toContain("lg:grid-cols-2");
  });

  it("设置页高级区在 1000px 断点双列", () => {
    const settings = read("src/components/settings/SettingsPage.tsx");
    expect(settings).toContain("min-[1000px]:grid min-[1000px]:grid-cols-2");
  });

  it("供应商列表保持单列卡片流（不引入双列）", () => {
    const list = read("src/components/providers/ProviderList.tsx");
    expect(list).not.toContain(TWO_COL);
  });

  it("提示词管理与关于页保持单列", () => {
    const prompts = read("src/components/prompts/PromptPanel.tsx");
    const about = read("src/components/settings/AboutSection.tsx");
    expect(prompts).not.toContain(TWO_COL);
    expect(about).not.toContain(TWO_COL);
  });

  it("全库不再有依赖 xl(1280) 的表单/设置双列断点", () => {
    const files = [
      "src/components/providers/forms/ProviderForm.tsx",
      "src/components/settings/SettingsPage.tsx",
      "src/components/pi/PiProviderFormPanel.tsx",
    ];
    for (const f of files) {
      expect(read(f), f).not.toContain("xl:grid-cols-2");
    }
  });
});
