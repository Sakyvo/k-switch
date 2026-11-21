import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";

import { SessionManagerPage } from "@/components/sessions/SessionManagerPage";
import { sessionsApi } from "@/lib/api/sessions";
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

const SOURCE_PATH = "C:\\Users\\u\\.pi\\agent\\sessions\\--K--Proj--\\a.jsonl";
const PROJECT_DIR = "K:\\Projects\\dev\\k-switch";
const RESUME_COMMAND = `pi --session '${SOURCE_PATH}'`;

const writeTextMock = vi.fn().mockResolvedValue(undefined);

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

describe("会话文件夹导航（154）", () => {
  beforeEach(() => {
    toastSuccessMock.mockReset();
    toastErrorMock.mockReset();
    Element.prototype.scrollIntoView = vi.fn();
    writeTextMock.mockClear();
    Object.assign(navigator, { clipboard: { writeText: writeTextMock } });

    vi.restoreAllMocks();
    vi.spyOn(sessionsApi, "openProjectDirectory").mockResolvedValue(true);

    const sessions: SessionMeta[] = [
      {
        providerId: "pi",
        sessionId: "01a09e6b",
        title: "会话标题",
        summary: "会话标题",
        projectDir: PROJECT_DIR,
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

  it("左栏时间行显示项目文件夹名", async () => {
    renderPage();

    await screen.findByRole("heading", { name: "会话标题" });

    // 左栏会话项是一个 <button>，其中应包含文件夹名
    const listItem = screen
      .getAllByText("会话标题")
      .map((node) => node.closest("button"))
      .find((button) => button !== null);

    expect(listItem?.textContent).toContain("k-switch");
  });

  it("点击文件夹打开目录而不是复制路径", async () => {
    renderPage();

    await screen.findByRole("heading", { name: "会话标题" });

    const folderButton = await screen.findByRole("button", {
      name: /打开.*文件夹|打开目录|open.*folder/i,
    });
    fireEvent.click(folderButton);

    await waitFor(() =>
      expect(sessionsApi.openProjectDirectory).toHaveBeenCalledWith(
        PROJECT_DIR,
      ),
    );
    expect(writeTextMock).not.toHaveBeenCalledWith(PROJECT_DIR);
  });

  it("复制路径仍是独立动作", async () => {
    renderPage();

    await screen.findByRole("heading", { name: "会话标题" });

    const copyButton = await screen.findByRole("button", {
      name: /复制路径|copy.*path/i,
    });
    fireEvent.click(copyButton);

    await waitFor(() =>
      expect(writeTextMock).toHaveBeenCalledWith(PROJECT_DIR),
    );
  });

  it("打开失败时提示错误并保留复制路径", async () => {
    vi.spyOn(sessionsApi, "openProjectDirectory").mockRejectedValue(
      new Error("目录不存在"),
    );
    renderPage();

    await screen.findByRole("heading", { name: "会话标题" });

    const folderButton = await screen.findByRole("button", {
      name: /打开.*文件夹|打开目录|open.*folder/i,
    });
    fireEvent.click(folderButton);

    await waitFor(() => expect(toastErrorMock).toHaveBeenCalled());
    expect(
      screen.getByRole("button", { name: /复制路径|copy.*path/i }),
    ).toBeInTheDocument();
  });
});
