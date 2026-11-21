import { Suspense } from "react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import {
  render,
  screen,
  waitFor,
  fireEvent,
  within,
} from "@testing-library/react";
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

describe("Claude/Codex 复制确认(092)", () => {
  beforeEach(() => {
    resetProviderState();
  });

  it("点复制先出现确认弹窗,取消不产生新供应商", async () => {
    localStorage.setItem(LAST_APP_STORAGE_KEY, "claude");
    localStorage.setItem(LAST_VIEW_STORAGE_KEY, "providers");
    renderApp();

    await screen.findByText("Claude Default");

    fireEvent.click(screen.getAllByTitle("provider.duplicate")[0]);

    // 出现确认弹窗(单一确认语义,使用仓库共享 ConfirmDialog)
    const dialog = await screen.findByRole("dialog");
    expect(dialog).toBeInTheDocument();

    // 取消后弹窗消失,且未生成 copy 供应商
    fireEvent.click(screen.getByText("common.cancel"));
    await waitFor(() =>
      expect(screen.queryByRole("dialog")).not.toBeInTheDocument(),
    );
    expect(screen.queryByText(/copy/)).not.toBeInTheDocument();
  });

  it("确认后才生成带 copy 后缀的供应商", async () => {
    localStorage.setItem(LAST_APP_STORAGE_KEY, "claude");
    localStorage.setItem(LAST_VIEW_STORAGE_KEY, "providers");
    renderApp();

    await screen.findByText("Claude Default");

    fireEvent.click(screen.getAllByTitle("provider.duplicate")[0]);
    const dialog = await screen.findByRole("dialog");
    const confirm = await within(dialog).findByRole("button", {
      name: /common\.confirm|common\.duplicate/,
    });
    fireEvent.click(confirm);

    await waitFor(() =>
      expect(screen.getByText("Claude Default copy")).toBeInTheDocument(),
    );
  });
});
