import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { WindowSettings } from "@/components/settings/WindowSettings";
import type { SettingsFormState } from "@/hooks/useSettings";

vi.mock("react-i18next", () => ({
  useTranslation: () => ({ t: (key: string) => key }),
}));

const baseSettings = {
  launchOnStartup: false,
  silentStartup: false,
  minimizeToTrayOnClose: true,
  pageAnimations: true,
  pageAnimationSpeed: 1,
  trayMenuOnLeftClick: true,
} as unknown as SettingsFormState;

const renderSettings = (
  overrides: Partial<SettingsFormState> = {},
): { onChange: ReturnType<typeof vi.fn> } => {
  const onChange = vi.fn();
  render(
    <WindowSettings
      settings={{ ...baseSettings, ...overrides } as SettingsFormState}
      onChange={onChange}
    />,
  );
  return { onChange };
};

const gear = () =>
  screen.queryByRole("button", {
    name: "settings.pageAnimationSpeed",
  });

const openPopover = () => {
  fireEvent.click(gear()!);
};

describe("动画速率：齿轮入口（188）", () => {
  it("动画开启时齿轮可见，关闭时隐藏", () => {
    renderSettings({ pageAnimations: true });
    expect(gear()).toBeInTheDocument();

    expect(
      screen.getByRole("switch", { name: "settings.pageAnimations" }),
    ).toBeInTheDocument();
  });

  it("动画关闭时不渲染齿轮", () => {
    renderSettings({ pageAnimations: false });
    expect(gear()).not.toBeInTheDocument();
  });
});

describe("动画速率弹窗：四项结构（188）", () => {
  it("只有标题、0.00 = off、输入框与五颗预设", () => {
    renderSettings({ pageAnimationSpeed: 1 });
    openPopover();

    // 1) 标题
    expect(screen.getByText("settings.pageAnimationSpeed")).toBeInTheDocument();
    // 2) 关闭说明，仅此一行文字
    expect(screen.getByText("settings.pageAnimationSpeedOff")).toBeVisible();
    // 3) 输入框
    const input = screen.getByLabelText(
      "settings.pageAnimationSpeedValue",
    ) as HTMLInputElement;
    expect(input.value).toBe("1.00");
    // 4) 五颗预设，等宽一行
    const presets = ["0.33", "0.75", "1.00", "1.50", "0.00"];
    for (const preset of presets) {
      expect(
        screen.getByRole("button", {
          name: `settings.pageAnimationSpeedPreset ${preset}`,
        }),
      ).toBeInTheDocument();
    }
    expect(
      screen.getAllByRole("button", { name: /pageAnimationSpeedPreset/ }),
    ).toHaveLength(presets.length);

    // 无滑块、无废弃文案
    expect(screen.queryByRole("slider")).not.toBeInTheDocument();
    expect(
      screen.queryByText("settings.pageAnimationSpeedHint"),
    ).not.toBeInTheDocument();
    expect(
      screen.queryByText("settings.pageAnimationSpeedReset"),
    ).not.toBeInTheDocument();
  });

  it("预设按钮写入对应值", () => {
    const { onChange } = renderSettings({ pageAnimationSpeed: 1 });
    openPopover();

    fireEvent.click(
      screen.getByRole("button", {
        name: "settings.pageAnimationSpeedPreset 0.75",
      }),
    );
    expect(onChange).toHaveBeenCalledWith({ pageAnimationSpeed: 0.75 });
  });

  it("0.00 同时关闭页面动画", () => {
    const { onChange } = renderSettings({ pageAnimationSpeed: 1 });
    openPopover();

    fireEvent.click(
      screen.getByRole("button", {
        name: "settings.pageAnimationSpeedPreset 0.00",
      }),
    );
    expect(onChange).toHaveBeenCalledWith({
      pageAnimationSpeed: 0,
      pageAnimations: false,
    });
  });

  it("输入 0 与点 0.00 预设等价", () => {
    const { onChange } = renderSettings({ pageAnimationSpeed: 1 });
    openPopover();

    const input = screen.getByLabelText("settings.pageAnimationSpeedValue");
    fireEvent.change(input, { target: { value: "0" } });
    fireEvent.blur(input);

    expect(onChange).toHaveBeenCalledWith({
      pageAnimationSpeed: 0,
      pageAnimations: false,
    });
  });

  it("输入非法值时回落 1.00，不写入超界值", () => {
    const { onChange } = renderSettings({ pageAnimationSpeed: 1 });
    openPopover();

    const input = screen.getByLabelText("settings.pageAnimationSpeedValue");
    fireEvent.change(input, { target: { value: "99" } });
    fireEvent.blur(input);

    expect(onChange).toHaveBeenCalledWith({ pageAnimationSpeed: 1 });
  });

  it("提交后输入框显示两位小数", () => {
    renderSettings({ pageAnimationSpeed: 1 });
    openPopover();

    const input = screen.getByLabelText(
      "settings.pageAnimationSpeedValue",
    ) as HTMLInputElement;
    fireEvent.change(input, { target: { value: "2.5" } });
    fireEvent.blur(input);

    expect(input.value).toBe("2.50");
  });

  it("重新打开动画时恢复上次非零倍率", () => {
    const { onChange } = renderSettings({
      pageAnimations: false,
      pageAnimationSpeed: 0,
    });

    fireEvent.click(
      screen.getByRole("switch", { name: "settings.pageAnimations" }),
    );

    expect(onChange).toHaveBeenCalledWith({
      pageAnimations: true,
      pageAnimationSpeed: 1,
    });
  });
});
