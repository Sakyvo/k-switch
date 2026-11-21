import { Suspense } from "react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen } from "@testing-library/react";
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

describe("pi 模式工具栏（068）", () => {
  beforeEach(() => {
    resetProviderState();
    localStorage.setItem(LAST_APP_STORAGE_KEY, "pi");
    localStorage.setItem(LAST_VIEW_STORAGE_KEY, "providers");
  });

  it("shows the remaining tool entries plus the add button under pi", async () => {
    renderApp();

    // pi 供应商卡片出现 → 页面就位
    await screen.findByText("胖猫商店");

    // 077 起 Skills 入口全局隐藏，其余工具仍可用
    for (const title of [
      "sessionManager.title",
      "mcp.title",
      "prompts.manage",
      "common.add",
    ]) {
      const button = screen.getByTitle(title);
      expect(button).toBeInTheDocument();
      expect(button).not.toBeDisabled();
    }

    expect(screen.queryByTitle("skills.manage")).not.toBeInTheDocument();
  });

  it("renders the pi view inside the same animated scroll shell as other apps (072)", async () => {
    renderApp();

    const card = await screen.findByText("胖猫商店");
    // 其它应用的 ProviderList 也在 .overflow-y-auto 壳内、由 AnimatePresence 包住；
    // pi 必须在同一壳内，才能共享淡入切换。
    expect(card.closest(".overflow-y-auto")).not.toBeNull();
  });

  it("no longer shows the bottom-of-page add button", async () => {
    renderApp();
    await screen.findByText("胖猫商店");

    expect(screen.queryByText("pi.addProvider")).not.toBeInTheDocument();
  });

  it("opens the pi provider form from the toolbar + button", async () => {
    renderApp();
    await screen.findByText("胖猫商店");

    fireEvent.click(screen.getByTitle("common.add"));

    await screen.findByText("pi.form.addTitle");
  });

  it("opens the real session manager under pi (075)", async () => {
    renderApp();
    await screen.findByText("胖猫商店");

    fireEvent.click(screen.getByTitle("sessionManager.title"));

    // 不再是占位:进入会话管理页面（标题拉高）
    await screen.findByText("sessionManager.title");
    expect(
      screen.queryByText("pi.unsupported.sessions"),
    ).not.toBeInTheDocument();
  });

  it("opens the disk-truth pi prompt panel with its three files (089)", async () => {
    renderApp();
    await screen.findByText("胖猫商店");

    fireEvent.click(screen.getByTitle("prompts.manage"));

    // 不再是占位:三文件面板出现
    await screen.findByText("AGENTS.md");
    expect(screen.getByText("SYSTEM.md")).toBeInTheDocument();
    expect(screen.getByText("APPEND_SYSTEM.md")).toBeInTheDocument();
    expect(
      screen.queryByText("pi.unsupported.prompts"),
    ).not.toBeInTheDocument();
  });
});
