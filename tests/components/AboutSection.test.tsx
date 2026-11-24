import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { AboutSection } from "@/components/settings/AboutSection";

const mocks = vi.hoisted(() => ({
  getVersion: vi.fn(),
  getAppConfigPath: vi.fn(),
  getConfigDir: vi.fn(),
  getPiConfigDir: vi.fn(),
  getPiModelProfilesSnapshot: vi.fn(),
  refreshPiModelProfiles: vi.fn(),
  restoreBuiltinPiModelProfiles: vi.fn(),
  openExternal: vi.fn(),
}));

vi.mock("@tauri-apps/api/app", () => ({
  getVersion: mocks.getVersion,
}));

vi.mock("@/lib/platform", () => ({
  isWindows: () => false,
  // 119：入口组件（含 FullScreenPanel 链）会读取平台判定
  isLinux: () => false,
  isMac: () => false,
  DRAG_REGION_ENABLED: false,
  DRAG_REGION_ATTR: {},
  DRAG_REGION_STYLE: {},
}));

vi.mock("@/lib/api", () => ({
  settingsApi: {
    getAppConfigPath: mocks.getAppConfigPath,
    getConfigDir: mocks.getConfigDir,
    getPiConfigDir: mocks.getPiConfigDir,
    getPiModelProfilesSnapshot: mocks.getPiModelProfilesSnapshot,
    refreshPiModelProfiles: mocks.refreshPiModelProfiles,
    restoreBuiltinPiModelProfiles: mocks.restoreBuiltinPiModelProfiles,
    openExternal: mocks.openExternal,
    checkUpdates: vi.fn(),
  },
}));

vi.mock("@/contexts/UpdateContext", () => ({
  useUpdate: () => ({
    hasUpdate: false,
    updateInfo: null,
    updateHandle: null,
    checkUpdate: vi.fn(),
    resetDismiss: vi.fn(),
    isChecking: false,
  }),
}));

vi.mock("@/lib/updater", () => ({
  relaunchApp: vi.fn(),
}));

vi.mock("@/hooks/useSettings", () => ({
  useSettings: () => ({
    settings: { piProfilesAutoUpdate: true },
    updateSettings: vi.fn(),
  }),
}));

describe("AboutSection", () => {
  beforeEach(() => {
    mocks.getVersion.mockResolvedValue("1.0.0");
    mocks.getAppConfigPath.mockResolvedValue(
      "C:\\Users\\tester\\.k-switch\\config.json",
    );
    mocks.getPiConfigDir.mockResolvedValue("C:\\Users\\tester\\.pi\\agent");
    mocks.getPiModelProfilesSnapshot.mockResolvedValue({
      markdown:
        "| keyword | contextWindow | maxTokens | thinking | input |\n| --- | --- | --- | --- | --- |\n| 通用设置 | 1048576 | 131072 | - | - |\n| qwen3.8 | 262144 | - | low=low, medium=medium, high=xhigh, xhigh=xhigh, max=xhigh | - |\n| deepseek-v4-pro | - | 393216 | low=low, medium=low, high=high, xhigh=max, max=max | text |",
      source: "builtin",
      entryCount: 3,
      lastFetchedAt: null,
      error: null,
    });
    mocks.getConfigDir.mockImplementation(async (app: string) => {
      return `C:\\Users\\tester\\.${app}`;
    });
  });

  it("关于页只有 pi 填入表入口按钮，表格在子页渲染（119）", async () => {
    render(
      <AboutSection
        dataDir="K:/apps/k-switch/data"
        dataDirFallbackReason={null}
      />,
    );

    // 主区不再直接铺表，也不再请求 markdown
    expect(screen.queryByText("qwen3.8")).not.toBeInTheDocument();
    expect(mocks.getPiModelProfilesSnapshot).not.toHaveBeenCalled();

    fireEvent.click(screen.getByText("settings.aboutLite.piProfilesOpen"));

    await waitFor(() =>
      expect(mocks.getPiModelProfilesSnapshot).toHaveBeenCalled(),
    );
    expect(await screen.findByText("qwen3.8")).toBeInTheDocument();
    expect(screen.getByText("262144")).toBeInTheDocument();
    expect(screen.getByText("deepseek-v4-pro")).toBeInTheDocument();
    expect(screen.getByText("393216")).toBeInTheDocument();
  });

  it("通用设置行与其余条目之间有分隔线", async () => {
    render(
      <AboutSection
        dataDir="K:/apps/k-switch/data"
        dataDirFallbackReason={null}
      />,
    );

    fireEvent.click(screen.getByText("settings.aboutLite.piProfilesOpen"));

    const defaultRow = (await screen.findByText("通用设置")).closest("tr");
    expect(defaultRow?.className).toContain("border-b-2");

    const firstModelRow = screen.getByText("qwen3.8").closest("tr");
    expect(firstModelRow?.className ?? "").not.toContain("border-b-2");
  });

  it("显示 Lite 运维与归属信息且不提供上游产品操作", async () => {
    render(
      <AboutSection
        dataDir="K:/apps/k-switch/data"
        dataDirFallbackReason={null}
      />,
    );

    expect(
      await screen.findByRole("heading", { name: "K Switch" }),
    ).toBeVisible();
    expect(screen.getByText("1.0.0")).toBeVisible();
    expect(screen.getByText("3.15.0")).toBeVisible();
    expect(screen.getByText("MIT License")).toBeVisible();
    expect(screen.getByText("Copyright (c) 2025 Jason Young")).toBeVisible();

    expect(screen.getByText("Copyright (c) 2025 Jason Young").tagName).toBe(
      "DD",
    );

    // 204：长版权句进值区、短标签占标签列；值统一左对齐自然换行
    const copyrightLabel = screen.getByText("settings.aboutLite.copyright");
    expect(copyrightLabel.tagName).toBe("DT");
    const copyrightValue = copyrightLabel.closest("div")?.querySelector("dd");
    expect(copyrightValue?.textContent).toBe(
      "settings.aboutLite.copyrightNotice",
    );
    expect(copyrightValue?.className).toContain("break-words");
    expect(copyrightValue?.className).not.toContain("sm:text-right");

    for (const value of screen.getAllByText("MIT License")) {
      expect(value.className).not.toContain("sm:text-right");
    }

    // 107：本地路径与环境诊断区块已拔除
    expect(
      screen.queryByText("settings.aboutLite.localPaths"),
    ).not.toBeInTheDocument();
    expect(
      screen.queryByText("settings.aboutLite.environmentDiagnostics"),
    ).not.toBeInTheDocument();

    expect(
      screen.queryByText("settings.officialWebsite"),
    ).not.toBeInTheDocument();
    expect(screen.queryByText("settings.releaseNotes")).not.toBeInTheDocument();
    expect(
      screen.queryByText("settings.checkForUpdates"),
    ).not.toBeInTheDocument();

    // 204：顶部按钮指向 K Switch 自己的仓库，原上游链接下移为归属区可点击行
    fireEvent.click(
      screen.getByRole("button", {
        name: "settings.aboutLite.projectRepository",
      }),
    );
    expect(mocks.openExternal).toHaveBeenCalledWith(
      "https://github.com/Sakyvo/k-switch",
    );

    fireEvent.click(
      screen.getByRole("button", {
        name: "https://github.com/farion1231/cc-switch",
      }),
    );
    expect(mocks.openExternal).toHaveBeenCalledWith(
      "https://github.com/farion1231/cc-switch",
    );
  });
});
