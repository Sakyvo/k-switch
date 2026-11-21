import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";

import { SessionManagerPage } from "@/components/sessions/SessionManagerPage";
import type { SessionMessage, SessionMeta } from "@/types";
import { setSessionFixtures } from "../msw/state";

const toastSuccessMock = vi.fn();
const toastErrorMock = vi.fn();

vi.mock("sonner", () => ({
  toast: {
    success: (...args: unknown[]) => toastSuccessMock(...args),
    error: (...args: unknown[]) => toastErrorMock(...args),
  },
}));

vi.mock("@/components/sessions/SessionToc", () => ({
  SessionTocSidebar: () => null,
  SessionTocDialog: () => null,
}));

const renderPage = () =>
  render(
    <QueryClientProvider
      client={
        new QueryClient({ defaultOptions: { queries: { retry: false } } })
      }
    >
      <SessionManagerPage appId="pi" />
    </QueryClientProvider>,
  );

const SOURCE_PATH =
  "C:\\Users\\u\\.pi\\agent\\sessions\\--K--Projects-dev-k-switch--\\a_01a09e6b.jsonl";
const RESUME_COMMAND = `pi --session '${SOURCE_PATH}'`;

const writeTextMock = vi.fn().mockResolvedValue(undefined);

describe("SessionManagerPage · pi 分支（075）", () => {
  beforeEach(() => {
    toastSuccessMock.mockReset();
    toastErrorMock.mockReset();
    Element.prototype.scrollIntoView = vi.fn();
    writeTextMock.mockClear();
    Object.assign(navigator, {
      clipboard: { writeText: writeTextMock },
    });

    const sessions: SessionMeta[] = [
      {
        providerId: "pi",
        sessionId: "01a09e6b",
        title: "续接 pi 的任务",
        summary: "续接 pi 的任务",
        projectDir: "K:\\Projects\\dev\\k-switch",
        createdAt: 1,
        lastActiveAt: 30,
        sourcePath: SOURCE_PATH,
        resumeCommand: RESUME_COMMAND,
      },
    ];
    const messages: Record<string, SessionMessage[]> = {
      [`pi:${SOURCE_PATH}`]: [
        { role: "user", content: "继续规划", ts: 30 },
        { role: "assistant", content: "好的", ts: 31 },
      ],
    };

    setSessionFixtures(sessions, messages);
  });

  it("列出 pi 会话、显示项目目录与恢复命令", async () => {
    renderPage();

    await screen.findByRole("heading", { name: "续接 pi 的任务" });
    expect(screen.getByText(RESUME_COMMAND)).toBeInTheDocument();
  });

  it("复制恢复命令而不执行任何终端动作", async () => {
    renderPage();

    await screen.findByRole("heading", { name: "续接 pi 的任务" });

    const chip = screen.getByText(RESUME_COMMAND);
    const copyButton = chip.parentElement?.querySelector("button");
    expect(copyButton).toBeTruthy();

    fireEvent.click(copyButton!);
    await waitFor(() =>
      expect(writeTextMock).toHaveBeenCalledWith(RESUME_COMMAND),
    );
  });
});
