import { fireEvent, render, screen } from "@testing-library/react";
import type { ReactNode } from "react";
import { describe, expect, it, vi } from "vitest";

import {
  SessionTocDialog,
  SessionTocSidebar,
} from "@/components/sessions/SessionToc";
import { TooltipProvider } from "@/components/ui/tooltip";

const items = Array.from({ length: 6 }, (_, index) => ({
  index: index * 2,
  preview: `第 ${index + 1} 条用户发言` as ReactNode,
  ts: 1000 + index,
}));

const renderSidebar = () =>
  render(
    <TooltipProvider>
      <SessionTocSidebar items={items} onItemClick={vi.fn()} />
    </TooltipProvider>,
  );

const renderDialog = () =>
  render(
    <TooltipProvider>
      <SessionTocDialog
        items={items}
        onItemClick={vi.fn()}
        open
        onOpenChange={vi.fn()}
      />
    </TooltipProvider>,
  );

/** 弹窗内容渲染到 portal，需在 document 上查找 */
const dialogScroller = () =>
  Array.from(document.querySelectorAll("div")).find(
    (node) =>
      node.className.includes("overflow-y-auto") &&
      node.className.includes("max-h-[calc(70vh-80px)]"),
  );

const listContainers = () =>
  Array.from(document.querySelectorAll("div")).filter((node) =>
    node.className.includes("divide-y"),
  );

describe("对话目录弹窗滚动条（164）", () => {
  it("弹窗滚动容器带常显细滚动条", () => {
    renderDialog();

    const scroller = dialogScroller();
    expect(scroller).toBeDefined();
    expect(scroller?.className).toContain("scrollbar-thin");
  });

  it("侧栏滚动区不改成常显细滚动条", () => {
    renderSidebar();

    const withThin = Array.from(document.querySelectorAll("*")).filter((node) =>
      node.className?.toString().includes?.("scrollbar-thin"),
    );
    expect(withThin).toHaveLength(0);
  });
});

describe("对话目录关闭按钮", () => {
  it("使用标题栏式简易叉号，不带圆形焦点环", () => {
    renderDialog();

    const close = screen.getByRole("button", { name: "common.close" });
    const classes = close.className.split(/\s+/);

    expect(classes).toContain("h-7");
    expect(classes).toContain("w-7");
    expect(close.className).not.toContain("rounded-full");
    expect(close.className).not.toContain("focus:ring-2");
    expect(close.querySelector("svg")).not.toBeNull();
  });

  it("点击后关闭弹窗", () => {
    const onOpenChange = vi.fn();
    render(
      <TooltipProvider>
        <SessionTocDialog
          items={items}
          onItemClick={vi.fn()}
          open
          onOpenChange={onOpenChange}
        />
      </TooltipProvider>,
    );

    fireEvent.click(screen.getByRole("button", { name: "common.close" }));
    expect(onOpenChange).toHaveBeenCalledWith(false);
  });
});

describe("对话目录项分割线（165）", () => {
  it("弹窗列表项之间有淡灰分割线", () => {
    renderDialog();

    const containers = listContainers();
    expect(containers.length).toBeGreaterThan(0);

    const list = containers.find((node) => node.className.includes("p-3"));
    expect(list).toBeDefined();
    expect(list?.className).toContain("divide-border/60");
    expect(list?.className).not.toMatch(/space-y-/);
  });

  it("侧栏列表项之间同样有淡灰分割线", () => {
    renderSidebar();

    const containers = listContainers();
    expect(containers.length).toBeGreaterThan(0);

    const list = containers[0];
    expect(list.className).toContain("divide-border/60");
    expect(list.className).not.toMatch(/space-y-/);
  });

  it("分割线在弹窗与侧栏两处渲染中都存在", () => {
    const { unmount } = renderSidebar();
    const sidebarLists = listContainers().length;
    unmount();

    renderDialog();
    const dialogLists = listContainers().length;

    expect(sidebarLists).toBe(1);
    expect(dialogLists).toBe(1);
  });

  it("目录项内边距统一为 py-2，且保留序号与两行截断", () => {
    renderDialog();

    const buttons = screen
      .getAllByRole("button")
      .filter((node) => node.textContent?.includes("第 1 条用户发言"));

    expect(buttons.length).toBeGreaterThan(0);
    const item = buttons[0];
    const classes = item.className.split(/\s+/);
    expect(classes).toContain("py-2");
    expect(item.className).toContain("rounded-lg");
    expect(item.textContent).toContain("1");
    expect(item.querySelector(".line-clamp-2")).not.toBeNull();
  });
});
