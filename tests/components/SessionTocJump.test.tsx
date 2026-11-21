import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";

import { SessionManagerPage } from "@/components/sessions/SessionManagerPage";
import { estimateMessageSize } from "@/components/sessions/utils";
import { TooltipProvider } from "@/components/ui/tooltip";
import type { SessionMessage, SessionMeta } from "@/types";
import { setSessionFixtures } from "../msw/state";

/** 目录落点（索引 2）会被渲染出来，便于断言高亮 */
const TARGET_INDEX = 2;

const virtualizerMock = vi.hoisted(() => ({
  scrollToIndex: vi.fn(),
  getVirtualItems: () => [] as unknown[],
  getTotalSize: () => 0,
  measureElement: vi.fn(),
}));

vi.mock("@tanstack/react-virtual", () => ({
  useVirtualizer: () => virtualizerMock,
}));

const SOURCE_PATH =
  "C:\\Users\\u\\.pi\\agent\\sessions\\--K--Proj--\\jump.jsonl";

const sessionFixture: SessionMeta = {
  providerId: "pi",
  sessionId: "01a09e6b",
  title: "跳转用例",
  summary: "跳转用例",
  projectDir: "K:\\Projects\\dev\\k-switch",
  createdAt: 1,
  lastActiveAt: 30,
  sourcePath: SOURCE_PATH,
  resumeCommand: `pi --session '${SOURCE_PATH}'`,
};

const messagesFixture: SessionMessage[] = [
  { role: "user", content: "第一条", ts: 30 },
  { role: "assistant", content: "回复一", ts: 31 },
  { role: "user", content: "第二条", ts: 32 },
  { role: "assistant", content: "回复二", ts: 33 },
  { role: "user", content: "第三条", ts: 34 },
];

/** 目录侧栏的按钮靠 `leading-snug` 预览节点标识，避开消息正文里的同名文本 */
const findTocButton = async (text: string): Promise<HTMLButtonElement> => {
  const button = await vi.waitFor(() => {
    const found = Array.from(document.querySelectorAll("button")).find(
      (candidate) =>
        candidate.querySelector(".leading-snug") !== null &&
        (candidate.textContent ?? "").includes(text),
    );
    if (!found) throw new Error(`TOC item not found: ${text}`);
    return found as HTMLButtonElement;
  });

  return button;
};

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

describe("estimateMessageSize", () => {
  it("随 content 长度增长", () => {
    const short = estimateMessageSize({ role: "user", content: "短" });
    const long = estimateMessageSize({
      role: "user",
      content: "长".repeat(2000),
    });

    expect(long).toBeGreaterThan(short);
  });

  it("计入 blocks：含工具结果的消息估值明显偏大", () => {
    const content = "x".repeat(100);
    const plain = estimateMessageSize({ role: "assistant", content });
    const withToolResult = estimateMessageSize({
      role: "assistant",
      content,
      blocks: [{ type: "toolResult", text: "x", failed: false }],
    });

    expect(withToolResult).toBeGreaterThan(plain + 100);
  });

  it("多个块继续叠加", () => {
    const one = estimateMessageSize({
      role: "assistant",
      content: "",
      blocks: [{ type: "toolResult", text: "x", failed: false }],
    });
    const three = estimateMessageSize({
      role: "assistant",
      content: "",
      blocks: [
        { type: "toolResult", text: "x", failed: false },
        { type: "toolResult", text: "y", failed: false },
        { type: "toolResult", text: "z", failed: true },
      ],
    });

    expect(three).toBeGreaterThan(one);
  });

  it("有下限与上限，避免极端值", () => {
    expect(
      estimateMessageSize({ role: "user", content: "" }),
    ).toBeGreaterThanOrEqual(48);
    expect(
      estimateMessageSize({ role: "user", content: "x".repeat(100000) }),
    ).toBeLessThanOrEqual(900);
  });
});

describe("对话目录跳转", () => {
  beforeEach(() => {
    Element.prototype.scrollIntoView = vi.fn();
    virtualizerMock.scrollToIndex.mockClear();
    virtualizerMock.getVirtualItems = () => [
      { key: TARGET_INDEX, index: TARGET_INDEX, start: 0, size: 100, lane: 0 },
    ];

    setSessionFixtures([sessionFixture], {
      [`pi:${SOURCE_PATH}`]: messagesFixture,
    });
  });

  it("点击目录项使用瞬时定位与顶部对齐", async () => {
    renderPage();

    await screen.findByRole("heading", { name: /跳转用例/ });

    fireEvent.click(await findTocButton("第二条"));

    expect(virtualizerMock.scrollToIndex).toHaveBeenCalledWith(TARGET_INDEX, {
      align: "start",
      behavior: "auto",
    });
  });

  it("点击目录项后落点高亮出现", async () => {
    renderPage();

    await screen.findByRole("heading", { name: /跳转用例/ });

    expect(document.querySelector(".ring-2")).toBeNull();

    fireEvent.click(await findTocButton("第二条"));

    await waitFor(() => {
      expect(document.querySelector(".ring-2")).not.toBeNull();
    });
  });
});
