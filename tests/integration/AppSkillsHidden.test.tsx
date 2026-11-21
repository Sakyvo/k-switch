import { Suspense } from "react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";

import { ThemeProvider } from "@/components/theme-provider";
import {
  LAST_APP_STORAGE_KEY,
  LAST_VIEW_STORAGE_KEY,
  THEME_STORAGE_KEY,
} from "@/config/liteIdentity";
import { resetProviderState } from "../msw/state";
import App from "@/App";

vi.mock("@tauri-apps/api/app", () => ({
  getVersion: () => Promise.resolve("1.0.0"),
}));

vi.mock("sonner", () => ({
  toast: { success: vi.fn(), error: vi.fn() },
}));

const renderApp = () =>
  render(
    <QueryClientProvider
      client={
        new QueryClient({ defaultOptions: { queries: { retry: false } } })
      }
    >
      <ThemeProvider defaultTheme="system" storageKey={THEME_STORAGE_KEY}>
        <Suspense fallback={<div data-testid="loading">loading</div>}>
          <App />
        </Suspense>
      </ThemeProvider>
    </QueryClientProvider>,
  );

describe("Skills 管理全局隐藏（077）", () => {
  beforeEach(() => {
    resetProviderState();
  });

  it("pi 模式下没有 Skills 按钮", async () => {
    localStorage.setItem(LAST_APP_STORAGE_KEY, "pi");
    localStorage.setItem(LAST_VIEW_STORAGE_KEY, "providers");
    renderApp();

    await screen.findByText("胖猫商店");
    expect(screen.queryByTitle("skills.manage")).not.toBeInTheDocument();
  });

  it("claude 模式下也没有 Skills 按钮（原 hasSkillsSupport 分支）", async () => {
    localStorage.setItem(LAST_APP_STORAGE_KEY, "claude");
    localStorage.setItem(LAST_VIEW_STORAGE_KEY, "providers");
    renderApp();

    await waitFor(() =>
      expect(screen.queryByTitle("skills.manage")).not.toBeInTheDocument(),
    );
  });

  it("持久化的 skills 视图状态回落到 providers", async () => {
    localStorage.setItem(LAST_APP_STORAGE_KEY, "claude");
    localStorage.setItem(LAST_VIEW_STORAGE_KEY, "skills");
    renderApp();

    // 若还停在 skills 视图，标题会是 skills.title；这里应回落到主页
    await waitFor(() =>
      expect(screen.queryByText("skills.title")).not.toBeInTheDocument(),
    );
    expect(screen.queryByTitle("skills.manage")).not.toBeInTheDocument();
  });
});
