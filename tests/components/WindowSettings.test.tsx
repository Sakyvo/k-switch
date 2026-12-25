import { fireEvent, render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { WindowSettings } from "@/components/settings/WindowSettings";
import type { SettingsFormState } from "@/hooks/useSettings";

const platform = vi.hoisted(() => ({ linux: false }));

vi.mock("react-i18next", () => ({
  useTranslation: () => ({ t: (key: string) => key }),
}));

vi.mock("@/lib/platform", () => ({
  isLinux: () => platform.linux,
}));

const settings = {
  showInTray: true,
  trayMenuOnLeftClick: true,
  minimizeToTrayOnClose: true,
  language: "zh",
} as SettingsFormState;

describe("WindowSettings tray left-click preference", () => {
  beforeEach(() => {
    platform.linux = false;
  });

  it("shows the enabled preference and persists a disabled selection", () => {
    const onChange = vi.fn();

    render(<WindowSettings settings={settings} onChange={onChange} />);

    const control = screen.getByRole("switch", {
      name: "settings.trayMenuOnLeftClick",
    });
    expect(control).toBeChecked();

    fireEvent.click(control);

    expect(onChange).toHaveBeenCalledWith({ trayMenuOnLeftClick: false });
  });

  it("uses a pure-black thumb for the dark-mode minimize-to-tray switch", () => {
    render(<WindowSettings settings={settings} onChange={vi.fn()} />);

    const control = screen.getByRole("switch", {
      name: "settings.minimizeToTray",
    });
    expect(control.querySelector("span")).toHaveClass("dark:bg-black");
  });

  it("hides the unsupported preference on Linux", () => {
    platform.linux = true;

    render(<WindowSettings settings={settings} onChange={vi.fn()} />);

    expect(
      screen.queryByRole("switch", {
        name: "settings.trayMenuOnLeftClick",
      }),
    ).not.toBeInTheDocument();
  });
});
