import { render, screen, waitFor, within } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { DirectorySettings } from "@/components/settings/DirectorySettings";
import type { ResolvedDirectories } from "@/hooks/useDirectorySettings";

vi.mock("react-i18next", () => ({
  useTranslation: () => ({
    t: (key: string) => key,
  }),
}));

const settingsApiMock = vi.hoisted(() => ({
  directoryExists: vi.fn().mockResolvedValue(true),
  openDirectoryPath: vi.fn().mockResolvedValue(undefined),
}));

vi.mock("@/lib/api", () => ({
  settingsApi: settingsApiMock,
}));

vi.mock("sonner", () => ({
  toast: { success: vi.fn(), error: vi.fn() },
}));

const copyTextMock = vi.hoisted(() => vi.fn().mockResolvedValue(undefined));
vi.mock("@/lib/clipboard", () => ({
  copyText: (...args: unknown[]) => copyTextMock(...args),
}));

const resolvedDirs: ResolvedDirectories = {
  appConfig: "K:/data",
  claude: "/claude",
  codex: "/codex",
  gemini: "/gemini",
  pi: "C:/Users/demo/.pi/agent",
  opencode: "/opencode",
  openclaw: "/openclaw",
  hermes: "/hermes",
};

function renderPanel() {
  return render(
    <DirectorySettings
      resolvedDirs={resolvedDirs}
      onOpenAppConfig={vi.fn().mockResolvedValue(undefined)}
    />,
  );
}

describe("DirectorySettings 目录页（106）", () => {
  it("pi 行位于 gemini 与 opencode 之间", async () => {
    renderPanel();
    await waitFor(() => {
      expect(settingsApiMock.directoryExists).toHaveBeenCalled();
    });

    const labels = Array.from(
      document.querySelectorAll("p.text-xs.font-medium"),
    ).map((el) => el.textContent);
    const geminiIdx = labels.indexOf("settings.geminiConfigDir");
    const piIdx = labels.indexOf("settings.piConfigDir");
    const opencodeIdx = labels.indexOf("settings.opencodeConfigDir");
    expect(geminiIdx).toBeGreaterThan(-1);
    expect(piIdx).toBe(geminiIdx + 1);
    expect(opencodeIdx).toBe(piIdx + 1);
  });

  it("每行只有 folder 打开与 copy 复制两个按钮，无浏览/重置", async () => {
    renderPanel();
    await waitFor(() => {
      expect(screen.getByDisplayValue("C:/Users/demo/.pi/agent")).toBeTruthy();
    });

    const piInput = screen.getByDisplayValue("C:/Users/demo/.pi/agent");
    const row = piInput.closest("div.space-y-1\\.5")!;
    const buttons = within(row as HTMLElement).getAllByRole("button");
    expect(buttons).toHaveLength(2);
    const input = piInput as HTMLInputElement;
    expect(input.readOnly).toBe(true);
  });

  it("不存在的目录不显示（pi 返回不存在时隐藏该行）", async () => {
    settingsApiMock.directoryExists.mockImplementation(async (path: string) =>
      path === "C:/Users/demo/.pi/agent" ? false : true,
    );
    renderPanel();
    await waitFor(() => {
      expect(settingsApiMock.directoryExists).toHaveBeenCalled();
    });
    await waitFor(() => {
      expect(screen.queryByDisplayValue("C:/Users/demo/.pi/agent")).toBeNull();
    });
    // 其他行仍在
    expect(screen.getByDisplayValue("/claude")).toBeTruthy();
    settingsApiMock.directoryExists.mockResolvedValue(true);
  });

  it("copy 按钮复制路径", async () => {
    copyTextMock.mockClear();
    renderPanel();
    await waitFor(() => {
      expect(screen.getByDisplayValue("/claude")).toBeTruthy();
    });
    const claudeInput = screen.getByDisplayValue("/claude");
    const row = claudeInput.closest("div.space-y-1\\.5")!;
    const copyBtn = within(row as HTMLElement).getAllByRole("button")[1];
    copyBtn.click();
    await waitFor(() => {
      expect(copyTextMock).toHaveBeenCalledWith("/claude");
    });
  });
});
