import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { FullScreenPanel } from "@/components/common/FullScreenPanel";

describe("FullScreenPanel 关闭按钮(093)", () => {
  it("Escape only closes the active nested panel", () => {
    const closeParent = vi.fn();
    const closeChild = vi.fn();
    const view = render(
      <FullScreenPanel isOpen title="parent" onClose={closeParent}>
        <FullScreenPanel isOpen title="child" onClose={closeChild}>
          child body
        </FullScreenPanel>
      </FullScreenPanel>,
    );
    fireEvent.keyDown(window, { key: "Escape" });
    expect(closeChild).toHaveBeenCalledOnce();
    expect(closeParent).not.toHaveBeenCalled();
    view.unmount();
  });
  it("keeps the body locked while a parent remains open after closing a child", () => {
    const tree = (childOpen: boolean) => (
      <FullScreenPanel isOpen title="parent" onClose={vi.fn()}>
        <FullScreenPanel isOpen={childOpen} title="child" onClose={vi.fn()}>
          body
        </FullScreenPanel>
      </FullScreenPanel>
    );
    const view = render(tree(true));
    view.rerender(tree(false));
    expect(document.body.style.overflow).toBe("hidden");
    view.unmount();
    expect(document.body.style.overflow).toBe("");
  });

  it("默认不渲染右上角 X(未开启的面板不变)", () => {
    render(
      <FullScreenPanel isOpen title="t" onClose={vi.fn()}>
        <div>body</div>
      </FullScreenPanel>,
    );
    expect(screen.queryByRole("button", { name: "common.close" })).toBeNull();
  });

  it("开启参数后渲染 X,并与返回箭头共用同一 onClose 通道", () => {
    const onClose = vi.fn();
    render(
      <FullScreenPanel isOpen title="t" onClose={onClose} showCloseButton>
        <div>body</div>
      </FullScreenPanel>,
    );

    fireEvent.click(screen.getByRole("button", { name: "common.close" }));
    expect(onClose).toHaveBeenCalledTimes(1);

    // 返回箭头(无名按钮)与 X 是同一通道
    const buttons = screen.getAllByRole("button");
    const back = buttons.find(
      (b) => b.getAttribute("aria-label") !== "common.close",
    )!;
    fireEvent.click(back);
    expect(onClose).toHaveBeenCalledTimes(2);
  });
});
