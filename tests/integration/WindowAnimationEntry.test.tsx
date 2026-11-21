import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";

import App from "@/App";
import { ThemeProvider } from "@/components/theme-provider";
import { THEME_STORAGE_KEY } from "@/config/liteIdentity";

vi.mock("@/lib/api", () => ({
  providersApi: {
    getCustomEndpoints: vi.fn().mockResolvedValue({}),
    getAll: vi.fn().mockResolvedValue({}),
    onSwitched: vi.fn(),
    onWindowMaximizedChanged: vi.fn(),
    getCurrent: vi.fn().mockResolvedValue(null),
    checkProviderName: vi.fn().mockResolvedValue({ exists: false }),
    getLiveProvider: vi.fn().mockResolvedValue(null),
  },
  settingsApi: {
    getSettings: vi.fn().mockResolvedValue({ pageAnimations: false }),
    saveSettings: vi.fn().mockResolvedValue(undefined),
    getDataDir: vi.fn().mockResolvedValue("K:\data"),
    getConfigDirs: vi.fn().mockResolvedValue({}),
    getMetadata: vi.fn().mockResolvedValue({}),
  },
  proxyApi: {},
  vscodeApi: {},
  mcpApi: {
    getAll: vi.fn().mockResolvedValue([]),
    discoverVariants: vi.fn().mockResolvedValue([]),
  },
  skillsApi: {},
  piApi: { getModelsSnapshot: vi.fn().mockResolvedValue({ providers: [] }) },
}));

vi.mock("@/hooks/useStreamCheck", () => ({
  useStreamCheck: () => ({
    checkingIds: new Set<string>(),
    startCheck: vi.fn(),
    stopCheck: vi.fn(),
  }),
}));

describe("103 窗口与动画开关", () => {
  it("点击品牌区设置图标进入设置(125:品牌文字已移除)", async () => {
    const client = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    });
    render(
      <QueryClientProvider client={client}>
        <ThemeProvider defaultTheme="system" storageKey={THEME_STORAGE_KEY}>
          <App />
        </ThemeProvider>
      </QueryClientProvider>,
    );

    // 品牌区只留设置图标按钮
    const brand = await screen.findByRole("button", {
      name: "common.settings",
    });
    expect(brand).toBeInTheDocument();

    // 点击图标后应跳转到设置视图
    fireEvent.click(brand);
    await waitFor(() => {
      expect(screen.getByText("settings.title")).toBeInTheDocument();
    });
  });
});
