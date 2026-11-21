import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { CommonConfigProfiles } from "@/components/providers/forms/CommonConfigProfiles";
import { providersApi } from "@/lib/api/providers";
import type { CommonConfigProfile } from "@/types";

vi.mock("sonner", () => ({
  toast: { success: vi.fn(), error: vi.fn(), info: vi.fn() },
}));

const profiles: CommonConfigProfile[] = [
  {
    id: "codex-default",
    appType: "codex",
    name: "default",
    content: 'model = "global-live"',
    isDefault: true,
    kind: "global",
    createdAt: 0,
    updatedAt: 0,
  },
  {
    id: "codex-provider-default",
    appType: "codex",
    name: "default",
    content: "request_max_retries = 6",
    isDefault: true,
    kind: "provider",
    createdAt: 0,
    updatedAt: 0,
  },
];

const renderManager = async () => {
  vi.spyOn(providersApi, "getCommonConfigProfiles").mockResolvedValue(profiles);
  render(
    <CommonConfigProfiles
      appId="codex"
      profileId={null}
      onProfileIdChange={vi.fn()}
      settingsConfig="{}"
    />,
  );
  fireEvent.click(
    await screen.findByRole("button", { name: /commonConfigProfiles\.manage/ }),
  );
  // 弹窗打开且全局 default 内容可见(CodeMirror 内容渲染在 DOM)
  await screen.findByText(/global-live/);
};

describe("CommonConfigProfiles modal kind switch", () => {
  it("shows the provider default when entered from the provider manager", async () => {
    vi.spyOn(providersApi, "getCommonConfigProfiles").mockResolvedValue(
      profiles,
    );
    render(
      <CommonConfigProfiles
        appId="codex"
        kind="provider"
        profileId={null}
        onProfileIdChange={vi.fn()}
        settingsConfig="{}"
      />,
    );
    fireEvent.click(
      await screen.findByRole("button", {
        name: /commonConfigProfiles\.manage/,
      }),
    );

    await screen.findByText(/request_max_retries/);
    expect(screen.queryByText(/global-live/)).toBeNull();

    // 切回全局也能看到全局内容
    fireEvent.click(screen.getByText("全局"));
    await waitFor(() => {
      expect(screen.getByText(/global-live/)).toBeTruthy();
    });
    expect(screen.queryByText(/request_max_retries/)).toBeNull();
  });

  it("shows the global default when entered from the global manager", async () => {
    await renderManager();
    expect(screen.getByText(/global-live/)).toBeTruthy();
    expect(screen.queryByText(/request_max_retries/)).toBeNull();
  });

  it("switches to the provider default when clicking the provider tab", async () => {
    await renderManager();

    fireEvent.click(screen.getByText("供应商"));

    await waitFor(() => {
      expect(screen.getByText(/request_max_retries/)).toBeTruthy();
    });
    expect(screen.queryByText(/global-live/)).toBeNull();
  });

  it("switches back to the global default when clicking the global tab", async () => {
    await renderManager();

    fireEvent.click(screen.getByText("供应商"));
    await screen.findByText(/request_max_retries/);

    fireEvent.click(screen.getByText("全局"));
    await waitFor(() => {
      expect(screen.getByText(/global-live/)).toBeTruthy();
    });
    expect(screen.queryByText(/request_max_retries/)).toBeNull();
  });
});
