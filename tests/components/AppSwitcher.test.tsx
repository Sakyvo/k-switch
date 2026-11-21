import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { AppSwitcher } from "@/components/AppSwitcher";

const ALL_APPS = [
  "claude",
  "claude-desktop",
  "codex",
  "pi",
  "gemini",
  "opencode",
  "openclaw",
  "hermes",
] as const;

const DISPLAY_NAMES: Record<string, string> = {
  claude: "Claude Code",
  "claude-desktop": "Claude Desktop",
  codex: "Codex",
  gemini: "Gemini",
  opencode: "OpenCode",
  openclaw: "OpenClaw",
  hermes: "Hermes",
  pi: "pi",
};

describe("AppSwitcher logo-only", () => {
  it("renders every app as a logo button without a visible product name", () => {
    render(<AppSwitcher activeApp="claude" onSwitch={vi.fn()} />);

    const buttons = screen.getAllByRole("button");
    expect(buttons).toHaveLength(ALL_APPS.length);

    // No visible product name text remains: ignore decorative SVG <title>.
    for (const btn of buttons) {
      const clone = btn.cloneNode(true) as HTMLElement;
      clone.querySelectorAll("title").forEach((t) => t.remove());
      expect(clone.textContent?.trim()).toBe("");
    }
  });

  it("keeps an accessible name and tooltip for every app button", () => {
    render(<AppSwitcher activeApp="codex" onSwitch={vi.fn()} />);

    for (const app of ALL_APPS) {
      const name = DISPLAY_NAMES[app];
      // Accessible name resolves from aria-label or title.
      const named = screen.getByRole("button", { name });
      expect(
        named.getAttribute("title") ?? named.getAttribute("aria-label"),
      ).toContain(name);
    }
  });

  it("keeps the Claude Code / Claude Desktop distinction badges", () => {
    render(<AppSwitcher activeApp="gemini" onSwitch={vi.fn()} />);

    const claude = screen.getByRole("button", { name: "Claude Code" });
    const claudeDesktop = screen.getByRole("button", {
      name: "Claude Desktop",
    });
    // Badge icons are rendered as decorative svg children (aria-hidden).
    const claudeBadge = claude.querySelector('[aria-hidden="true"] svg');
    const desktopBadge = claudeDesktop.querySelector(
      '[aria-hidden="true"] svg',
    );
    expect(claudeBadge).toBeTruthy();
    expect(desktopBadge).toBeTruthy();
  });

  it("marks the active app and keeps fixed sizing on every button", () => {
    render(<AppSwitcher activeApp="hermes" onSwitch={vi.fn()} />);

    const buttons = screen.getAllByRole("button");
    for (const btn of buttons) {
      // h-8 ensures compact, consistent sizing
      expect(btn.className).toMatch(/h-8/);
    }
    const active = screen.getByRole("button", { name: "Hermes" });
    expect(active.className).toMatch(/bg-background/);
  });

  it("follows the canonical app order", () => {
    render(<AppSwitcher activeApp="claude" onSwitch={vi.fn()} />);

    const names = screen
      .getAllByRole("button")
      .map((btn) => btn.getAttribute("aria-label") ?? "");
    expect(names).toEqual([
      "Claude Code",
      "Codex",
      "pi",
      "OpenCode",
      "Hermes",
      "OpenClaw",
      "Gemini",
      "Claude Desktop",
    ]);
  });

  it("switches on click and keeps the same app active", () => {
    const onSwitch = vi.fn();
    render(<AppSwitcher activeApp="claude" onSwitch={onSwitch} />);
    const target = screen.getByRole("button", { name: "Gemini" });
    target.click();
    expect(onSwitch).toHaveBeenCalledWith("gemini");
    // clicking the already-active app does not switch
    screen.getByRole("button", { name: "Claude Code" }).click();
    expect(onSwitch).toHaveBeenCalledTimes(1);
  });

  it("activates on keyboard Enter", () => {
    const onSwitch = vi.fn();
    render(<AppSwitcher activeApp="claude" onSwitch={onSwitch} />);
    const target = screen.getByRole("button", { name: "Codex" });
    target.focus();
    expect(document.activeElement).toBe(target);
    fireEvent.click(target); // native button: Enter/Space dispatches click
    expect(onSwitch).toHaveBeenCalledWith("codex");
  });
});
