import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { SessionBlockList } from "@/components/sessions/SessionBlocks";
import { renderMarkdown } from "@/components/sessions/SessionMarkdown";
import { SessionMessageItem } from "@/components/sessions/SessionMessageItem";
import type { SessionMessage } from "@/types";

vi.mock("@/lib/api", () => ({
  settingsApi: { openExternal: vi.fn().mockResolvedValue(undefined) },
}));

describe("会话可读渲染（153）", () => {
  it("Markdown 标题、代码块与列表渲染成结构而不是原始字符", () => {
    const { container } = render(
      <div>
        {renderMarkdown(
          "## 小结\n\n- 第一点\n- 第二点\n\n```ts\nconst a = 1;\n```",
        )}
      </div>,
    );

    expect(screen.getByText("小结")).toBeInTheDocument();
    expect(screen.getByText("第一点")).toBeInTheDocument();
    expect(container.querySelector("pre code")?.textContent).toBe(
      "const a = 1;",
    );
    expect(screen.queryByText(/```/)).toBeNull();
  });

  it("原始 HTML 不会变成 DOM 元素", () => {
    const { container } = render(
      <div>{renderMarkdown('<script>alert("x")</script>')}</div>,
    );

    expect(container.querySelector("script")).toBeNull();
    expect(container.textContent).toContain('<script>alert("x")</script>');
  });

  it("非 http(s) 链接保持纯文本不可点击", () => {
    const { container } = render(
      <div>{renderMarkdown("[点我](javascript:alert(1))")}</div>,
    );
    expect(container.querySelector("a")).toBeNull();
  });

  it("工具调用与结果合并成一条可折叠步骤", () => {
    render(
      <SessionBlockList
        blocks={[
          { type: "toolCall", id: "c1", name: "bash", target: "ls -la" },
          {
            type: "toolResult",
            callId: "c1",
            name: "bash",
            text: "total 4",
            failed: false,
          },
        ]}
        fallback=""
      />,
    );

    // 摘要展示动作与目标
    expect(screen.getByText("bash")).toBeInTheDocument();
    expect(screen.getByText("ls -la")).toBeInTheDocument();
    // 默认折叠，输出不可见
    expect(screen.queryByText("total 4")).toBeNull();
  });

  it("失败步骤默认展开", () => {
    render(
      <SessionBlockList
        blocks={[
          { type: "toolCall", id: "c1", name: "bash", target: "boom" },
          {
            type: "toolResult",
            callId: "c1",
            text: "command failed",
            failed: true,
          },
        ]}
        fallback=""
      />,
    );

    expect(screen.getByText("command failed")).toBeInTheDocument();
  });

  it("命令事件显示命令本体并可按需查看输出", () => {
    render(
      <SessionBlockList
        blocks={[
          { type: "command", label: "/effort high", output: "Set to high" },
        ]}
        fallback=""
      />,
    );

    expect(screen.getByText("/effort high")).toBeInTheDocument();
    fireEvent.click(screen.getByText("/effort high"));
    expect(screen.getByText("Set to high")).toBeInTheDocument();
  });

  it("无路径图片降级为可用占位而不是暴露 base64", () => {
    render(
      <SessionBlockList
        blocks={[{ type: "image", mediaType: "image/png" }]}
        fallback=""
      />,
    );

    expect(
      screen.getByText(/图片不可用|Image unavailable/),
    ).toBeInTheDocument();
  });

  it("注入内容默认隐藏，开关打开后可查看原文", () => {
    const injected: SessionMessage = {
      role: "system",
      content: "AGENTS.md 很长的注入内容",
      ts: 1,
      injected: true,
    };

    const { rerender } = render(
      <SessionMessageItem
        message={injected}
        isActive={false}
        showInjected={false}
        onCopy={vi.fn()}
      />,
    );
    expect(screen.queryByText(/AGENTS\.md 很长的注入内容/)).toBeNull();

    rerender(
      <SessionMessageItem
        message={injected}
        isActive={false}
        showInjected
        onCopy={vi.fn()}
      />,
    );
    expect(screen.getByText(/上下文注入|Injected context/)).toBeInTheDocument();
    fireEvent.click(screen.getByText(/上下文注入|Injected context/));
    expect(screen.getByText(/AGENTS\.md 很长的注入内容/)).toBeInTheDocument();
  });
});
