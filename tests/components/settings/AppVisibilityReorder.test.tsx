import { render, screen, fireEvent, act } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

let capturedDragEnd: ((event: unknown) => void) | null = null;

vi.mock("@dnd-kit/core", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@dnd-kit/core")>();
  return {
    ...actual,
    DndContext: ({
      children,
      onDragEnd,
    }: {
      children: React.ReactNode;
      onDragEnd?: (event: unknown) => void;
    }) => {
      capturedDragEnd = onDragEnd ?? null;
      return <div>{children}</div>;
    },
  };
});

import { AppVisibilitySettings } from "@/components/settings/AppVisibilitySettings";
import { AppSwitcher } from "@/components/AppSwitcher";
import { resolveAppOrder } from "@/lib/appOrder";
import type { SettingsFormState } from "@/hooks/useSettings";

const baseSettings = {
  showInTray: true,
  trayMenuOnLeftClick: true,
  minimizeToTrayOnClose: true,
  enableClaudePluginIntegration: false,
  language: "zh",
} as unknown as SettingsFormState;

const chipOrder = () =>
  screen
    .getAllByRole("button")
    .map((b) => b.getAttribute("aria-label"))
    .filter((label): label is string =>
      Boolean(label?.startsWith("app-chip-")),
    );

describe("主页面显示拖拽排序(093)", () => {
  it("未设置 appOrder 时按规范顺序渲染", () => {
    render(
      <AppVisibilitySettings settings={baseSettings} onChange={vi.fn()} />,
    );

    const order = chipOrder();
    expect(order[0]).toBe("app-chip-apps.claudeCode");
    expect(order[1]).toBe("app-chip-apps.codex");
    expect(order[2]).toBe("app-chip-apps.pi");
  });

  it("已有 appOrder 时按自定义顺序渲染", () => {
    render(
      <AppVisibilitySettings
        settings={
          {
            ...baseSettings,
            appOrder: ["pi", "claude", "codex"],
          } as SettingsFormState
        }
        onChange={vi.fn()}
      />,
    );

    const order = chipOrder();
    expect(order[0]).toBe("app-chip-apps.pi");
    expect(order[1]).toBe("app-chip-apps.claudeCode");
    expect(order[2]).toBe("app-chip-apps.codex");
    // 未出现在自定义顺序中的应用仍按规范顺序补在末尾
    expect(order).toHaveLength(8);
  });

  it("持久化的 appOrder 驱动右上角应用切换器顺序(093)", () => {
    const settings = {
      showInTray: true,
      trayMenuOnLeftClick: true,
      minimizeToTrayOnClose: true,
      enableClaudePluginIntegration: false,
      language: "zh",
      visibleApps: {
        claude: true,
        "claude-desktop": true,
        codex: true,
        gemini: true,
        opencode: true,
        openclaw: true,
        hermes: true,
        pi: true,
      },
      appOrder: ["pi", "claude", "codex"],
    } as unknown as SettingsFormState;

    render(
      <AppSwitcher
        activeApp="pi"
        onSwitch={vi.fn()}
        visibleApps={settings.visibleApps}
        appOrder={resolveAppOrder(settings.appOrder)}
      />,
    );

    const labels = screen
      .getAllByRole("button")
      .map((b) => b.getAttribute("aria-label"));
    expect(labels[0]).toBe("pi");
    expect(labels[1]).toBe("Claude Code");
    expect(labels[2]).toBe("Codex");
  });

  it("点击 chip 仍然切换可见性", () => {
    const onChange = vi.fn();
    render(
      <AppVisibilitySettings settings={baseSettings} onChange={onChange} />,
    );

    fireEvent.click(screen.getByLabelText("app-chip-apps.claudeCode"));
    expect(onChange).toHaveBeenCalledWith({
      visibleApps: expect.objectContaining({ claude: false }),
    });
  });

  it("拖拽结束把新顺序写回设置(立即持久化)", async () => {
    const onChange = vi.fn();
    render(
      <AppVisibilitySettings settings={baseSettings} onChange={onChange} />,
    );

    // jsdom 无法提供 dnd-kit 所需几何信息,这里直接驱动被 DndContext
    // 接上的拖拽结束回调,断言语义:一旦拖动结束就立即写回顺序。
    expect(capturedDragEnd).not.toBeNull();
    await act(async () => {
      capturedDragEnd?.({ active: { id: "claude" }, over: { id: "codex" } });
    });

    expect(onChange).toHaveBeenCalledWith({
      appOrder: [
        "codex",
        "claude",
        "pi",
        "opencode",
        "hermes",
        "openclaw",
        "gemini",
        "claude-desktop",
      ],
    });
  });

  it("拖拽到自身位置时不写任何改动", async () => {
    const onChange = vi.fn();
    render(
      <AppVisibilitySettings settings={baseSettings} onChange={onChange} />,
    );

    await act(async () => {
      capturedDragEnd?.({ active: { id: "pi" }, over: { id: "pi" } });
    });

    expect(onChange).not.toHaveBeenCalled();
  });
});
