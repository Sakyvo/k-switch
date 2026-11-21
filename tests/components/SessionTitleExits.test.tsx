import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";

import { SessionItem } from "@/components/sessions/SessionItem";
import { SessionManagerPage } from "@/components/sessions/SessionManagerPage";
import { TooltipProvider } from "@/components/ui/tooltip";
import type { SessionMessage, SessionMeta } from "@/types";
import { setSessionFixtures } from "../msw/state";

const SOURCE_PATH = "C:\\Users\\u\\.pi\\agent\\sessions\\--K--Proj--\\a.jsonl";
const PROJECT_DIR = "K:\\Projects\\dev\\k-switch";
const RAW_TITLE = "**FPS优化方案** ---- 积极调用";
const RAW_FIRST_MESSAGE = "## 背景\n\n- 第一点\n\n```ts\nconst a = 1;\n```";

const renderPage = () =>
  render(
    <QueryClientProvider
      client={
        new QueryClient({ defaultOptions: { queries: { retry: false } } })
      }
    >
      <TooltipProvider>
        <SessionManagerPage appId="pi" />
      </TooltipProvider>
    </QueryClientProvider>,
  );

const sessionFixture: SessionMeta = {
  providerId: "pi",
  sessionId: "01a09e6b",
  title: RAW_TITLE,
  summary: RAW_TITLE,
  projectDir: PROJECT_DIR,
  createdAt: 1,
  lastActiveAt: 30,
  sourcePath: SOURCE_PATH,
  resumeCommand: `pi --session '${SOURCE_PATH}'`,
};

describe("标题行内渲染的三个出口（158）", () => {
  beforeEach(() => {
    Element.prototype.scrollIntoView = vi.fn();

    // 目录要求 >2 条用户消息才显示
    const messages: Record<string, SessionMessage[]> = {
      [`pi:${SOURCE_PATH}`]: [
        { role: "user", content: RAW_FIRST_MESSAGE, ts: 30 },
        { role: "assistant", content: "好的", ts: 31 },
        { role: "user", content: "> 第二条", ts: 32 },
        { role: "assistant", content: "嗯", ts: 33 },
        { role: "user", content: "第三条", ts: 34 },
      ],
    };
    setSessionFixtures([sessionFixture], messages);
  });

  it("左栏会话项标题清洗块级标记并渲染行内样式", () => {
    const { container } = render(
      <TooltipProvider>
        <SessionItem
          session={sessionFixture}
          isSelected={false}
          selectionMode={false}
          isChecked={false}
          onSelect={() => {}}
          onToggleChecked={() => {}}
        />
      </TooltipProvider>,
    );

    const title = container.querySelector(".line-clamp-2");
    expect(title?.querySelector("strong")).not.toBeNull();
    expect(title?.textContent).toContain("FPS优化方案");
    expect(title?.textContent).not.toContain("**");
    expect(title?.textContent).not.toContain("----");
  });

  it("右栏详情标题与左栏共用同一出口", async () => {
    renderPage();

    const heading = await screen.findByRole("heading", { name: /FPS优化方案/ });
    expect(heading.querySelector("strong")).not.toBeNull();
    expect(heading.textContent).not.toContain("**");
    expect(heading.textContent).not.toContain("----");
  });

  it("右侧目录预览同样清洗标记", async () => {
    renderPage();

    await screen.findByRole("heading", { name: /FPS优化方案/ });

    const previews = () =>
      Array.from(document.querySelectorAll(".line-clamp-2.leading-snug"));

    await waitFor(() => expect(previews().length).toBeGreaterThan(0), {
      timeout: 3000,
    });

    const first = previews()[0];
    expect(first.textContent).toContain("背景");
    expect(first.textContent).toContain("第一点");
    expect(first.textContent).not.toContain("##");
    expect(first.textContent).not.toContain("```");
  });
});
