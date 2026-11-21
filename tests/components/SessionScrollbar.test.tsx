import { readFileSync } from "node:fs";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";

import { SessionManagerPage } from "@/components/sessions/SessionManagerPage";
import { TooltipProvider } from "@/components/ui/tooltip";
import type { SessionMessage, SessionMeta } from "@/types";
import { setSessionFixtures } from "../msw/state";

const SOURCE_PATH = "C:\\Users\\u\\.pi\\agent\\sessions\\--K--Proj--\\a.jsonl";
const PROJECT_DIR = "K:\\Projects\\dev\\k-switch";

const read = (path: string) => readFileSync(path, "utf8");

describe("会话详情滚动条（159）", () => {
  beforeEach(() => {
    Element.prototype.scrollIntoView = vi.fn();

    const session: SessionMeta = {
      providerId: "pi",
      sessionId: "01a09e6b",
      title: "滚动条用例",
      summary: "滚动条用例",
      projectDir: PROJECT_DIR,
      createdAt: 1,
      lastActiveAt: 30,
      sourcePath: SOURCE_PATH,
      resumeCommand: `pi --session '${SOURCE_PATH}'`,
    };
    const messages: Record<string, SessionMessage[]> = {
      [`pi:${SOURCE_PATH}`]: [
        { role: "user", content: "第一条", ts: 30 },
        { role: "assistant", content: "回复", ts: 31 },
      ],
    };
    setSessionFixtures([session], messages);
  });

  it("index.css 定义了常显细滚动条工具类", () => {
    const css = read("src/index.css");
    expect(css).toContain(".scrollbar-thin");
    // 需要同时覆盖标准属性与 WebKit 伪元素
    expect(css).toContain("scrollbar-width");
  });

  it("右栏消息滚动容器应用了该工具类", async () => {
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

    await screen.findByRole("heading", { name: /滚动条用例/ });

    const scroller = document.querySelector(".overflow-y-auto.scrollbar-thin");
    expect(scroller).not.toBeNull();
  });

  it("DeepLinkImportDialog 复用同一个类，不再内联滚动条样式", () => {
    const src = read("src/components/DeepLinkImportDialog.tsx");
    expect(src).toContain("scrollbar-thin");
    expect(src).not.toContain("[&::-webkit-scrollbar]:w-1.5");
  });
});
