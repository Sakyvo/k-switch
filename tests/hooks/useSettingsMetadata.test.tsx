import { renderHook, act } from "@testing-library/react";
import { describe, it, expect, beforeEach, vi } from "vitest";
import { useSettingsMetadata } from "@/hooks/useSettingsMetadata";

const getDataDirMock = vi.hoisted(() => vi.fn());
const getDataDirFallbackReasonMock = vi.hoisted(() => vi.fn());

vi.mock("@/lib/api", () => ({
  settingsApi: {
    getDataDir: (...args: unknown[]) => getDataDirMock(...args),
    getDataDirFallbackReason: (...args: unknown[]) =>
      getDataDirFallbackReasonMock(...args),
  },
}));

describe("useSettingsMetadata", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it("loads data dir and fallback reason", async () => {
    getDataDirMock.mockResolvedValue("K:/apps/k-switch/data");
    getDataDirFallbackReasonMock.mockResolvedValue(null);

    const { result } = renderHook(() => useSettingsMetadata());

    expect(result.current.isLoading).toBe(true);
    expect(result.current.dataDir).toBeNull();

    await act(async () => {
      await Promise.resolve();
    });

    expect(result.current.dataDir).toBe("K:/apps/k-switch/data");
    expect(result.current.dataDirFallbackReason).toBeNull();
    expect(result.current.isLoading).toBe(false);
  });

  it("surfaces fallback reason when the program-relative dir is unwritable", async () => {
    getDataDirMock.mockResolvedValue("C:/Users/me/.k-switch");
    getDataDirFallbackReasonMock.mockResolvedValue("数据目录不可写");

    const { result } = renderHook(() => useSettingsMetadata());

    await act(async () => {
      await Promise.resolve();
    });

    expect(result.current.dataDir).toBe("C:/Users/me/.k-switch");
    expect(result.current.dataDirFallbackReason).toBe("数据目录不可写");
  });

  it("handles errors from settingsApi and proceeds", async () => {
    getDataDirMock.mockRejectedValue(new Error("network failure"));
    getDataDirFallbackReasonMock.mockRejectedValue(
      new Error("network failure"),
    );

    const { result } = renderHook(() => useSettingsMetadata());

    await act(async () => {
      await Promise.resolve();
    });

    expect(result.current.dataDir).toBeNull();
    expect(result.current.isLoading).toBe(false);
  });

  it("allows updating restart flag via setters", async () => {
    getDataDirMock.mockResolvedValue(null);
    getDataDirFallbackReasonMock.mockResolvedValue(null);

    const { result } = renderHook(() => useSettingsMetadata());

    await act(async () => {
      await Promise.resolve();
    });

    await act(async () => {
      result.current.setRequiresRestart(true);
      await Promise.resolve();
    });

    expect(result.current.requiresRestart).toBe(true);

    await act(async () => {
      result.current.acknowledgeRestart();
      await Promise.resolve();
    });

    expect(result.current.requiresRestart).toBe(false);
  });
});
