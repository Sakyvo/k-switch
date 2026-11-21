import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";

const snapshot = (overrides: Record<string, unknown> = {}) => ({
  markdown:
    "<!-- pi-model-profiles schema=1 updated=2026-12-01 -->\n\n" +
    "| keyword | contextWindow | maxTokens | thinking | input |\n" +
    "| --- | --- | --- | --- | --- |\n" +
    "| 通用设置 | 1048576 | 131072 | - | - |\n" +
    "| remote-model | - | 524288 | - | text |\n",
  source: "remote",
  entryCount: 2,
  lastFetchedAt: "2026-12-01T09:12:33Z",
  error: null,
  ...overrides,
});

const api = {
  getPiModelProfilesSnapshot: vi.fn(),
  refreshPiModelProfiles: vi.fn(),
  restoreBuiltinPiModelProfiles: vi.fn(),
};

const updateSettings = vi.fn();
let autoUpdate = true;

vi.mock("@/lib/api", () => ({ settingsApi: api }));

vi.mock("@/hooks/useSettings", () => ({
  useSettings: () => ({
    settings: { piProfilesAutoUpdate: autoUpdate },
    updateSettings,
  }),
}));

vi.mock("react-i18next", () => ({
  useTranslation: () => ({ t: (key: string) => key }),
}));

vi.mock("@/components/common/FullScreenPanel", () => ({
  FullScreenPanel: ({ children }: { children: React.ReactNode }) => (
    <div>{children}</div>
  ),
}));

const bodyText = () => document.body.textContent ?? "";

const openSubpage = async () => {
  const { PiModelProfilesEntry } = await import(
    "@/components/settings/PiModelProfilesEntry"
  );
  render(<PiModelProfilesEntry />);
  fireEvent.click(screen.getByText("settings.aboutLite.piProfilesOpen"));
  await waitFor(() =>
    expect(screen.getByText("settings.aboutLite.piProfiles")).toBeTruthy(),
  );
};

describe("关于页 pi 填入表：来源状态与更新动作（ADR 0015）", () => {
  beforeEach(() => {
    autoUpdate = true;
    updateSettings.mockClear();
    api.getPiModelProfilesSnapshot.mockReset().mockResolvedValue(snapshot());
    api.refreshPiModelProfiles.mockReset().mockResolvedValue(snapshot());
    api.restoreBuiltinPiModelProfiles
      .mockReset()
      .mockResolvedValue(
        snapshot({ source: "builtin", entryCount: 1, lastFetchedAt: null }),
      );
  });

  it("远端生效时显示来源、条目数与上次更新时间", async () => {
    await openSubpage();
    await waitFor(() =>
      expect(bodyText()).toContain("settings.aboutLite.piProfilesSourceRemote"),
    );
    expect(bodyText()).toContain("settings.aboutLite.piProfilesEntries: 2");
    expect(bodyText()).toContain("settings.aboutLite.piProfilesLastFetched:");
  });

  it("检查失败时降级为一行提示，不阻断表格", async () => {
    api.getPiModelProfilesSnapshot.mockResolvedValue(
      snapshot({ source: "builtin", error: "检查更新失败，沿用本地版本" }),
    );
    await openSubpage();
    expect(
      screen.getByText("settings.aboutLite.piProfilesRefreshFailed"),
    ).toBeTruthy();
    expect(screen.getByText("remote-model")).toBeTruthy();
  });

  it("点检查更新后按返回快照刷新状态", async () => {
    await openSubpage();
    api.refreshPiModelProfiles.mockResolvedValue(
      snapshot({ entryCount: 7, lastFetchedAt: "2026-12-02T00:00:00Z" }),
    );
    fireEvent.click(screen.getByText("settings.aboutLite.piProfilesRefresh"));
    await waitFor(() =>
      expect(bodyText()).toContain("settings.aboutLite.piProfilesEntries: 7"),
    );
    expect(api.refreshPiModelProfiles).toHaveBeenCalledTimes(1);
  });

  it("恢复内置版本后来源变回内置并关闭自动检查", async () => {
    await openSubpage();
    fireEvent.click(
      screen.getByText("settings.aboutLite.piProfilesRestoreBuiltin"),
    );
    await waitFor(() =>
      expect(bodyText()).toContain(
        "settings.aboutLite.piProfilesSourceBuiltin",
      ),
    );
    expect(api.restoreBuiltinPiModelProfiles).toHaveBeenCalledTimes(1);
    expect(updateSettings).toHaveBeenCalledWith({
      piProfilesAutoUpdate: false,
    });
  });

  it("自动检查开关反映设置并可切换", async () => {
    await openSubpage();
    const toggle = screen.getByRole("switch");
    expect(toggle.getAttribute("aria-checked")).toBe("true");
    fireEvent.click(toggle);
    expect(updateSettings).toHaveBeenCalledWith({
      piProfilesAutoUpdate: false,
    });
  });
});
