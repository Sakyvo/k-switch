import { describe, it, expect } from "vitest";
import { readFileSync } from "node:fs";

describe("127 tray quick-show semantics (reversed)", () => {
  const win = readFileSync(
    "src/components/settings/WindowSettings.tsx",
    "utf8",
  );
  const setting = readFileSync("src/i18n/locales/zh.json", "utf8");
  const hook = readFileSync("src/hooks/useSettingsForm.ts", "utf8");

  it("前端回退默认值与后端一致（开启 = 快速显示）", () => {
    expect(hook).toContain(
      "trayMenuOnLeftClick: data.trayMenuOnLeftClick ?? true",
    );
    expect(hook).toContain(
      "trayMenuOnLeftClick: serverData.trayMenuOnLeftClick ?? true",
    );
    expect(hook).not.toContain("trayMenuOnLeftClick: false,");
  });

  it("文案描述新语义：开启左键开主窗口、关闭显菜单", () => {
    expect(setting).toContain(
      "开启后左键点击托盘图标直接打开主窗口；关闭则左键显示菜单",
    );
    expect(setting).not.toContain("左键点击托盘图标直接打开菜单");
  });

  it("设置行开关绑定保持 trayMenuOnLeftClick 字段", () => {
    expect(win).toContain("settings.trayMenuOnLeftClick");
    expect(win).toContain("checked={settings.trayMenuOnLeftClick}");
  });
});
