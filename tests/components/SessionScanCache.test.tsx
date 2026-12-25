import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import {
  act,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { SessionManagerPage } from "@/components/sessions/SessionManagerPage";
import { sessionsApi } from "@/lib/api/sessions";
import type { SessionMeta } from "@/types";
import { emitTauriEvent } from "../msw/tauriMocks";

vi.mock("sonner", () => ({
  toast: { success: vi.fn(), error: vi.fn() },
}));

vi.mock("@/components/sessions/SessionToc", () => ({
  SessionTocSidebar: () => null,
  SessionTocDialog: () => null,
}));

const session = (sessionId: string, title: string): SessionMeta => ({
  providerId: "codex",
  sessionId,
  title,
  summary: `${title} summary`,
  projectDir: "/mock/codex",
  createdAt: 2,
  lastActiveAt: 20,
  sourcePath: `/mock/codex/${sessionId}.jsonl`,
  resumeCommand: `codex resume ${sessionId}`,
});

const renderPage = () => {
  const client = new QueryClient({
    defaultOptions: {
      queries: { retry: false },
      mutations: { retry: false },
    },
  });

  return render(
    <QueryClientProvider client={client}>
      <SessionManagerPage appId="codex" />
    </QueryClientProvider>,
  );
};

const clickRefresh = () => {
  const button = Array.from(screen.getAllByRole("button")).find((element) =>
    element.querySelector(".lucide-refresh-cw"),
  );
  if (!button) {
    throw new Error("Refresh button not found");
  }
  fireEvent.click(button);
};

describe("SessionManagerPage scan cache wiring", () => {
  beforeEach(() => {
    Element.prototype.scrollIntoView = vi.fn();
    vi.restoreAllMocks();
  });

  it("refresh button forces a rescan instead of reusing the cache", async () => {
    const list = vi
      .spyOn(sessionsApi, "list")
      .mockResolvedValue([session("codex-session-1", "Alpha Session")]);

    renderPage();
    await screen.findByRole("heading", { name: "Alpha Session" });

    list.mockClear();
    clickRefresh();

    await waitFor(() => expect(list).toHaveBeenCalledWith(true));
  });

  it("background scan event silently replaces the list", async () => {
    const list = vi
      .spyOn(sessionsApi, "list")
      .mockResolvedValue([session("codex-session-1", "Alpha Session")]);

    renderPage();
    await screen.findByRole("heading", { name: "Alpha Session" });

    list.mockResolvedValue([
      session("codex-session-1", "Alpha Session"),
      session("codex-session-2", "Beta Session"),
    ]);
    await act(async () => {
      emitTauriEvent("sessions-updated", null);
    });

    const betaRows = await screen.findAllByText("Beta Session");
    expect(betaRows.length).toBeGreaterThan(0);
  });

  it("window focus does not rescan the session list", async () => {
    const list = vi
      .spyOn(sessionsApi, "list")
      .mockResolvedValue([session("codex-session-1", "Alpha Session")]);

    renderPage();
    await screen.findByRole("heading", { name: "Alpha Session" });

    list.mockClear();
    await act(async () => {
      window.dispatchEvent(new Event("focus"));
      document.dispatchEvent(new Event("visibilitychange"));
      window.dispatchEvent(new Event("visibilitychange"));
    });

    expect(list).not.toHaveBeenCalled();
  });

  it("keeps the refresh control visually still while rescanning", async () => {
    const list = vi
      .spyOn(sessionsApi, "list")
      .mockResolvedValue([session("codex-session-1", "Alpha Session")]);

    renderPage();
    await screen.findByRole("heading", { name: "Alpha Session" });

    let resolveScan: (value: SessionMeta[]) => void = () => {};
    list.mockReturnValue(
      new Promise<SessionMeta[]>((resolve) => {
        resolveScan = resolve;
      }),
    );

    clickRefresh();

    const button = Array.from(screen.getAllByRole("button")).find((element) =>
      element.querySelector(".lucide-refresh-cw"),
    );
    const icon = button?.querySelector(".lucide-refresh-cw");
    expect(icon?.getAttribute("class") ?? "").not.toContain("animate-spin");

    await act(async () => {
      resolveScan([session("codex-session-1", "Alpha Session")]);
    });
  });
});
