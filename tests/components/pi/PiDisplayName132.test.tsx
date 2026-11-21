import { describe, it, expect } from "vitest";
import { readFileSync } from "node:fs";

const editor = readFileSync("src/components/pi/PiModelsEditor.tsx", "utf8");
const panel = readFileSync("src/components/pi/PiProviderFormPanel.tsx", "utf8");
const zh = JSON.parse(readFileSync("src/i18n/locales/zh.json", "utf8"));

describe("132 pi model display name + form trim", () => {
  it("模型行首输入框是模型原名(id),第二输入框(name)已从行首移除", () => {
    const rowHead = editor.slice(
      editor.indexOf('aria-label={t("pi.model.id")}'),
    );
    // 行首区域内不再有 name 输入框(name 输入在高级设置区)
    const beforeAdvanced = rowHead.slice(
      0,
      rowHead.indexOf('className="h-7 w-7'),
    );
    expect(beforeAdvanced).not.toContain('t("pi.model.name")');
  });

  it("显示名移入展开高级设置底部,空值跟随原名", () => {
    expect(editor).toContain('t("pi.model.displayName")');
    expect(zh.pi.model.displayName).toBe("显示名");
    expect(zh.pi.model.displayNameFallback).toBe("留空跟随模型原名");
    // name 字段仍然保留在模型对象上(已有数据不丢失)
    expect(editor).toContain("name: e.target.value");
  });

  it("扩展 JSON 编辑器已移除,未知字段经 ref 透传", () => {
    expect(panel).not.toContain('t("pi.form.extraJson")');
    expect(panel).toContain("extraRestRef.current");
    expect(editor).toContain('t("pi.model.extraJson")'); // 模型级扩展 JSON 仍在
  });
});
