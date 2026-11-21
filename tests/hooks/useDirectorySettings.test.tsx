import { renderHook, act, waitFor } from "@testing-library/react";
import { describe, it, expect, beforeEach, vi } from "vitest";
import { useDirectorySettings } from "@/hooks/useDirectorySettings";
import type { SettingsFormState } from "@/hooks/useSettingsForm";

const getDataDirMock = vi.hoisted(() => vi.fn());
const getDataDirFallbackReasonMock = vi.hoisted(() => vi.fn());
const getConfigDirMock = vi.hoisted(() => vi.fn());
const getPiConfigDirMock = vi.hoisted(() => vi.fn());
const selectConfigDirectoryMock = vi.hoisted(() => vi.fn());
const openDirectoryPathMock = vi.hoisted(() => vi.fn());
const homeDirMock = vi.hoisted(() => vi.fn<() => Promise<string>>());
const joinMock = vi.hoisted(() =>
  vi.fn(async (...segments: string[]) => segments.join("/")),
);
const toastErrorMock = vi.hoisted(() => vi.fn());

vi.mock("@/lib/api", () => ({
  settingsApi: {
    getDataDir: getDataDirMock,
    getDataDirFallbackReason: getDataDirFallbackReasonMock,
    getConfigDir: getConfigDirMock,
    getPiConfigDir: getPiConfigDirMock,
    selectConfigDirectory: selectConfigDirectoryMock,
    openDirectoryPath: openDirectoryPathMock,
  },
}));

vi.mock("@tauri-apps/api/path", () => ({
  homeDir: homeDirMock,
  join: joinMock,
}));

vi.mock("sonner", () => ({
  toast: {
    error: (...args: unknown[]) => toastErrorMock(...args),
  },
}));

vi.mock("react-i18next", () => ({
  useTranslation: () => ({
    t: (key: string, options?: Record<string, unknown>) =>
      (options?.defaultValue as string) ?? key,
  }),
}));

const createSettings = (
  overrides: Partial<SettingsFormState> = {},
): SettingsFormState => ({
  showInTray: true,
  trayMenuOnLeftClick: true,
  pageAnimations: true,
  pageAnimationSpeed: 1,
  piProfilesAutoUpdate: true,
  minimizeToTrayOnClose: true,
  claudeConfigDir: "/claude/custom",
  codexConfigDir: "/codex/custom",
  language: "zh",
  ...overrides,
});

describe("useDirectorySettings", () => {
  const onUpdateSettings = vi.fn();

  beforeEach(() => {
    vi.clearAllMocks();

    homeDirMock.mockResolvedValue("/home/mock");
    joinMock.mockImplementation(async (...segments: string[]) =>
      segments.join("/"),
    );

    getPiConfigDirMock.mockResolvedValue("/home/mock/.pi/agent");
    getDataDirMock.mockResolvedValue(null);
    getDataDirFallbackReasonMock.mockResolvedValue(null);
    getConfigDirMock.mockImplementation(async (app: string) => {
      if (app === "claude") return "/remote/claude";
      if (app === "codex") return "/remote/codex";
      if (app === "gemini") return "/remote/gemini";
      if (app === "opencode") return "/remote/opencode";
      if (app === "openclaw") return "/remote/openclaw";
      return "/remote/hermes";
    });
    selectConfigDirectoryMock.mockReset();
    openDirectoryPathMock.mockReset();
    openDirectoryPathMock.mockResolvedValue(undefined);
  });

  it("102: resolvedDirs.pi 来自 getPiConfigDir 且失败时为空", async () => {
    const { result } = renderHook(() =>
      useDirectorySettings({ settings: createSettings(), onUpdateSettings }),
    );
    await waitFor(() => expect(result.current.isLoading).toBe(false));
    expect(result.current.resolvedDirs.pi).toBe("/home/mock/.pi/agent");

    await act(async () => {
      await result.current.openPiDirectory();
    });
    expect(openDirectoryPathMock).toHaveBeenCalledWith("/home/mock/.pi/agent");
  });

  it("102: getPiConfigDir 拒绝时 pi 为空且 openPiDirectory 报空路径", async () => {
    getPiConfigDirMock.mockRejectedValue(new Error("boom"));
    const { result } = renderHook(() =>
      useDirectorySettings({ settings: createSettings(), onUpdateSettings }),
    );
    await waitFor(() => expect(result.current.isLoading).toBe(false));
    expect(result.current.resolvedDirs.pi).toBe("");

    await act(async () => {
      await result.current.openPiDirectory();
    });
    expect(toastErrorMock).toHaveBeenCalled();
    expect(openDirectoryPathMock).not.toHaveBeenCalled();
  });

  it("uses the fallback home data directory when no program-relative dir is reported", async () => {
    const { result } = renderHook(() =>
      useDirectorySettings({ settings: createSettings(), onUpdateSettings }),
    );

    await waitFor(() => expect(result.current.isLoading).toBe(false));

    expect(result.current.resolvedDirs.appConfig).toBe("/home/mock/.k-switch");
  });

  it("resolves a program-relative data directory", async () => {
    getDataDirMock.mockResolvedValue("  K:/apps/k-switch/data  ");

    const { result } = renderHook(() =>
      useDirectorySettings({ settings: createSettings(), onUpdateSettings }),
    );

    await waitFor(() => expect(result.current.isLoading).toBe(false));

    expect(result.current.resolvedDirs).toEqual({
      appConfig: "K:/apps/k-switch/data",
      claude: "/remote/claude",
      codex: "/remote/codex",
      gemini: "/remote/gemini",
      pi: "/home/mock/.pi/agent",
      opencode: "/remote/opencode",
      openclaw: "/remote/openclaw",
      hermes: "/remote/hermes",
    });
  });

  it("updates claude directory when browsing succeeds", async () => {
    selectConfigDirectoryMock.mockResolvedValue("/picked/claude");

    const { result } = renderHook(() =>
      useDirectorySettings({
        settings: createSettings({ claudeConfigDir: undefined }),
        onUpdateSettings,
      }),
    );

    await waitFor(() => expect(result.current.isLoading).toBe(false));

    await act(async () => {
      await result.current.browseDirectory("claude");
    });

    expect(selectConfigDirectoryMock).toHaveBeenCalledWith("/remote/claude");
    expect(onUpdateSettings).toHaveBeenCalledWith({
      claudeConfigDir: "/picked/claude",
    });
    expect(result.current.resolvedDirs.claude).toBe("/picked/claude");
  });

  it("reports error when directory selection fails", async () => {
    selectConfigDirectoryMock.mockResolvedValue(null);

    const { result } = renderHook(() =>
      useDirectorySettings({ settings: createSettings(), onUpdateSettings }),
    );
    await waitFor(() => expect(result.current.isLoading).toBe(false));

    await act(async () => {
      await result.current.browseDirectory("codex");
    });

    expect(result.current.resolvedDirs.codex).toBe("/remote/codex");
    expect(onUpdateSettings).not.toHaveBeenCalledWith({
      codexConfigDir: expect.anything(),
    });
    expect(selectConfigDirectoryMock).toHaveBeenCalled();

    selectConfigDirectoryMock.mockRejectedValue(new Error("dialog failed"));
    toastErrorMock.mockClear();

    await act(async () => {
      await result.current.browseDirectory("codex");
    });

    expect(toastErrorMock).toHaveBeenCalled();
  });

  it("warns when directory selection promise rejects", async () => {
    selectConfigDirectoryMock.mockRejectedValue(new Error("dialog failed"));

    const { result } = renderHook(() =>
      useDirectorySettings({ settings: createSettings(), onUpdateSettings }),
    );
    await waitFor(() => expect(result.current.isLoading).toBe(false));

    await act(async () => {
      await result.current.browseDirectory("codex");
    });

    expect(toastErrorMock).toHaveBeenCalled();
    expect(onUpdateSettings).not.toHaveBeenCalledWith({
      codexConfigDir: expect.anything(),
    });
  });

  it("opens the data directory by its resolved value", async () => {
    const { result } = renderHook(() =>
      useDirectorySettings({
        settings: createSettings(),
        onUpdateSettings,
      }),
    );
    await waitFor(() => expect(result.current.isLoading).toBe(false));

    await act(async () => {
      await result.current.openAppConfigDir();
    });

    expect(openDirectoryPathMock).toHaveBeenCalledWith(
      result.current.resolvedDirs.appConfig,
    );
  });

  it("resets directories to computed defaults", async () => {
    const { result } = renderHook(() =>
      useDirectorySettings({
        settings: createSettings({
          claudeConfigDir: "/custom/claude",
          codexConfigDir: "/custom/codex",
        }),
        onUpdateSettings,
      }),
    );
    await waitFor(() => expect(result.current.isLoading).toBe(false));

    await act(async () => {
      await result.current.resetDirectory("claude");
      await result.current.resetDirectory("codex");
    });

    expect(onUpdateSettings).toHaveBeenCalledWith({
      claudeConfigDir: undefined,
    });
    expect(onUpdateSettings).toHaveBeenCalledWith({
      codexConfigDir: undefined,
    });
    expect(result.current.resolvedDirs.claude).toBe("/home/mock/.claude");
    expect(result.current.resolvedDirs.codex).toBe("/home/mock/.codex");
    expect(result.current.resolvedDirs.appConfig).toBe("/home/mock/.k-switch");
  });

  it("updates openclaw directory when browsing succeeds", async () => {
    selectConfigDirectoryMock.mockResolvedValue("/picked/openclaw");

    const { result } = renderHook(() =>
      useDirectorySettings({
        settings: createSettings({ openclawConfigDir: undefined }),
        onUpdateSettings,
      }),
    );

    await waitFor(() => expect(result.current.isLoading).toBe(false));

    await act(async () => {
      await result.current.browseDirectory("openclaw");
    });

    expect(selectConfigDirectoryMock).toHaveBeenCalledWith("/remote/openclaw");
    expect(onUpdateSettings).toHaveBeenCalledWith({
      openclawConfigDir: "/picked/openclaw",
    });
    expect(result.current.resolvedDirs.openclaw).toBe("/picked/openclaw");
  });

  it("resetAllDirectories applies provided resolved values", async () => {
    const { result } = renderHook(() =>
      useDirectorySettings({ settings: createSettings(), onUpdateSettings }),
    );
    await waitFor(() => expect(result.current.isLoading).toBe(false));

    act(() => {
      result.current.resetAllDirectories({
        claude: "/server/claude",
        codex: "/server/codex",
        gemini: "/server/gemini",
        opencode: "/server/opencode",
        openclaw: "/server/openclaw",
      });
    });

    expect(result.current.resolvedDirs.claude).toBe("/server/claude");
    expect(result.current.resolvedDirs.codex).toBe("/server/codex");
    expect(result.current.resolvedDirs.gemini).toBe("/server/gemini");
    expect(result.current.resolvedDirs.opencode).toBe("/server/opencode");
    expect(result.current.resolvedDirs.openclaw).toBe("/server/openclaw");
  });

  // ===== 打开文件夹动作 =====
  it("opens the displayed override path for a directory row", async () => {
    // 用户覆盖值优先于 resolved 默认值。
    const { result } = renderHook(() =>
      useDirectorySettings({
        settings: createSettings({ claudeConfigDir: "/claude/custom" }),
        onUpdateSettings,
      }),
    );
    await waitFor(() => expect(result.current.isLoading).toBe(false));

    await act(async () => {
      await result.current.openDirectory("claude");
    });

    expect(openDirectoryPathMock).toHaveBeenCalledWith("/claude/custom");
  });

  it("falls back to the resolved default path when no override is set", async () => {
    // 无覆盖时打开 resolved 默认路径。
    const { result } = renderHook(() =>
      useDirectorySettings({
        settings: createSettings({ codexConfigDir: undefined }),
        onUpdateSettings,
      }),
    );
    await waitFor(() => expect(result.current.isLoading).toBe(false));

    await act(async () => {
      await result.current.openDirectory("codex");
    });

    expect(openDirectoryPathMock).toHaveBeenCalledWith("/remote/codex");
  });

  it("does not persist an unsaved draft path when opening", async () => {
    // 一个尚未保存的草稿路径：不会走进 onUpdateSettings。
    const { result } = renderHook(() =>
      useDirectorySettings({
        settings: createSettings({ opencodeConfigDir: undefined }),
        onUpdateSettings,
      }),
    );
    await waitFor(() => expect(result.current.isLoading).toBe(false));

    await act(async () => {
      await result.current.openDirectory("opencode");
    });

    // 打开 opencode 的 resolved 默认值，且 onUpdateSettings 从未被调用。
    expect(openDirectoryPathMock).toHaveBeenCalledWith("/remote/opencode");
    expect(onUpdateSettings).not.toHaveBeenCalled();
  });

  it("reports an open failure without changing the path", async () => {
    openDirectoryPathMock.mockRejectedValue(new Error("open failed"));
    const { result } = renderHook(() =>
      useDirectorySettings({
        settings: createSettings({ geminiConfigDir: "/gemini/custom" }),
        onUpdateSettings,
      }),
    );
    await waitFor(() => expect(result.current.isLoading).toBe(false));

    await act(async () => {
      await result.current.openDirectory("gemini");
    });

    // 出错时仅提示，不改动路径。
    expect(openDirectoryPathMock).toHaveBeenCalledWith("/gemini/custom");
    expect(toastErrorMock).toHaveBeenCalled();
    expect(onUpdateSettings).not.toHaveBeenCalled();
  });

  it("opens the app config directory by its displayed value", async () => {
    const { result } = renderHook(() =>
      useDirectorySettings({ settings: createSettings(), onUpdateSettings }),
    );
    await waitFor(() => expect(result.current.isLoading).toBe(false));
    const appConfigDisplay = result.current.resolvedDirs.appConfig;

    await act(async () => {
      await result.current.openAppConfigDir();
    });

    expect(openDirectoryPathMock).toHaveBeenCalledWith(appConfigDisplay);
  });
});
