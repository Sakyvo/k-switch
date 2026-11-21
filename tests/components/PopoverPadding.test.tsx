import { readFileSync } from "node:fs";

import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { WindowSettings } from "@/components/settings/WindowSettings";
import type { SettingsFormState } from "@/hooks/useSettings";

vi.mock("react-i18next", () => ({
  useTranslation: () => ({ t: (key: string) => key }),
}));

const settings = {
  launchOnStartup: false,
  silentStartup: false,
  minimizeToTrayOnClose: true,
  pageAnimations: true,
  pageAnimationSpeed: 1,
  trayMenuOnLeftClick: true,
} as unknown as SettingsFormState;

/**
 * 弹窗内容不得贴边：PopoverContent 必须自带默认内边距，
 * 列表型内容由实例显式 p-0 覆盖时，内层容器自行负责留白。
 */
describe("弹窗内边距（防贴边回归）", () => {
  it("PopoverContent 原语的基础样式含默认内边距", () => {
    const src = readFileSync("src/components/ui/popover.tsx", "utf8");
    const base = /"rounded-md border bg-popover ([^"]*)"/.exec(src);
    expect(base, "未能读取 PopoverContent 基础样式").not.toBeNull();
    expect(base![1]).toContain("p-3");
  });

  it("动画速率弹窗的对话框节点带内边距", () => {
    render(<WindowSettings settings={settings} onChange={vi.fn()} />);
    fireEvent.click(
      screen.getByRole("button", { name: "settings.pageAnimationSpeed" }),
    );

    const dialog = screen.getByRole("dialog");
    expect(dialog.className).toContain("p-3");
  });
});
