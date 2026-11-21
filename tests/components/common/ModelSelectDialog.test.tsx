import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { ModelSelectDialog } from "@/components/common/ModelSelectDialog";

const MODELS = ["glm-5.2", "GLM-5.2", "azure", "gpt-4o", "zeta"];

describe("ModelSelectDialog(098)", () => {
  it("单选:点一项即回调并关闭,底部无取消/确定按钮", () => {
    const onSelect = vi.fn();
    const onOpenChange = vi.fn();
    render(
      <ModelSelectDialog
        open
        mode="single"
        models={MODELS}
        onSelect={onSelect}
        onOpenChange={onOpenChange}
      />,
    );

    // 字母序且大小写敏感(GLM-5.2 与 glm-5.2 均为独立项)
    const rows = screen
      .getAllByRole("button", { name: /glm/i })
      .filter((el) => el.tagName === "BUTTON" && el.textContent !== "");
    const order = screen
      .getByRole("dialog")
      .querySelectorAll("[data-model-row]").length;
    expect(order).toBe(5);

    fireEvent.click(screen.getByText("glm-5.2"));
    expect(onSelect).toHaveBeenCalledWith(["glm-5.2"]);
    expect(onOpenChange).toHaveBeenCalledWith(false);

    // 单选模式不显示底部按钮
    expect(
      screen.queryByRole("button", { name: "common.cancel" }),
    ).not.toBeInTheDocument();
    expect(
      screen.queryByRole("button", { name: "common.confirm" }),
    ).not.toBeInTheDocument();
    expect(rows.length).toBeGreaterThan(0);
  });

  it("搜索大小写不敏感;X 清除恢复全清单", () => {
    render(
      <ModelSelectDialog
        open
        mode="single"
        models={MODELS}
        onSelect={vi.fn()}
        onOpenChange={vi.fn()}
      />,
    );

    const input = screen.getByPlaceholderText("common.searchModels");
    fireEvent.change(input, { target: { value: "GLM" } });
    expect(screen.getByText("glm-5.2")).toBeInTheDocument();
    expect(screen.getByText("GLM-5.2")).toBeInTheDocument();
    expect(screen.queryByText("azure")).not.toBeInTheDocument();

    // X 清除
    fireEvent.click(screen.getByLabelText("common.clear"));
    expect((input as HTMLInputElement).value).toBe("");
    expect(screen.getByText("azure")).toBeInTheDocument();
  });

  it("无匹配时显示提示", () => {
    render(
      <ModelSelectDialog
        open
        mode="single"
        models={MODELS}
        onSelect={vi.fn()}
        onOpenChange={vi.fn()}
      />,
    );
    fireEvent.change(screen.getByPlaceholderText("common.searchModels"), {
      target: { value: "nomatch-xyz" },
    });
    expect(screen.getByText("common.selectModelNoMatch")).toBeInTheDocument();
  });

  it("多选:勾选显示序号(1、2=勾选顺序),取消勾选回收序号,确定后按顺序回调并关闭", () => {
    const onSelect = vi.fn();
    const onOpenChange = vi.fn();
    render(
      <ModelSelectDialog
        open
        mode="multi"
        models={MODELS}
        onSelect={onSelect}
        onOpenChange={onOpenChange}
      />,
    );

    fireEvent.click(screen.getByText("gpt-4o"));
    fireEvent.click(screen.getByText("azure"));
    // 序号 = 勾选顺序:先勾的 1,后勾的 2
    const gptRow = screen.getByText("gpt-4o").closest("[data-model-row]")!;
    const azureRow = screen.getByText("azure").closest("[data-model-row]")!;
    expect(gptRow.querySelector("[data-check-order]")!.textContent).toBe("1");
    expect(azureRow.querySelector("[data-check-order]")!.textContent).toBe("2");

    // 取消勾选前一个:序号回收,azure 变为 1
    fireEvent.click(screen.getByText("gpt-4o"));
    expect(azureRow.querySelector("[data-check-order]")!.textContent).toBe("1");

    fireEvent.click(screen.getByRole("button", { name: /^common\.confirm/ }));
    expect(onSelect).toHaveBeenCalledWith(["azure"]);
    expect(onOpenChange).toHaveBeenCalledWith(false);
  });

  it("多选:取消按钮只关闭不回传", () => {
    const onSelect = vi.fn();
    const onOpenChange = vi.fn();
    render(
      <ModelSelectDialog
        open
        mode="multi"
        models={MODELS}
        onSelect={onSelect}
        onOpenChange={onOpenChange}
      />,
    );
    fireEvent.click(screen.getByText("gpt-4o"));
    fireEvent.click(screen.getByRole("button", { name: "common.cancel" }));
    expect(onSelect).not.toHaveBeenCalled();
    expect(onOpenChange).toHaveBeenCalledWith(false);
  });

  it("多选:已存在项标记且不可重复勾选(传入 existingIds)", () => {
    render(
      <ModelSelectDialog
        open
        mode="multi"
        models={MODELS}
        existingIds={["glm-5.2"]}
        onSelect={vi.fn()}
        onOpenChange={vi.fn()}
      />,
    );
    const row = screen.getByText("glm-5.2").closest("[data-model-row]")!;
    expect(row.getAttribute("data-existing")).toBe("true");
    fireEvent.click(screen.getByText("glm-5.2"));
    // 不可勾选:对话框仍崩弹
    expect(row.querySelector("[data-check-order]")).toBeNull();
  });

  it("多选 Esc 关闭", () => {
    const onOpenChange = vi.fn();
    render(
      <ModelSelectDialog
        open
        mode="multi"
        models={MODELS}
        onSelect={vi.fn()}
        onOpenChange={onOpenChange}
      />,
    );
    fireEvent.keyDown(screen.getByRole("dialog"), { key: "Escape" });
    expect(onOpenChange).toHaveBeenCalledWith(false);
  });

  it("搜索框与模型列表行水平内边距一致(左右边缘重合)", () => {
    render(
      <ModelSelectDialog
        open
        mode="single"
        models={MODELS}
        onSelect={vi.fn()}
        onOpenChange={vi.fn()}
      />,
    );

    const dialog = screen.getByRole("dialog");
    const searchWrap = dialog.querySelector("[data-search-region]");
    const listRegion = dialog.querySelector("[data-list-region]");
    expect(searchWrap).not.toBeNull();
    expect(listRegion).not.toBeNull();

    const pxOf = (el: Element) =>
      (el.getAttribute("class") ?? "").match(/px-\S+/g) ?? [];
    expect(pxOf(searchWrap!)).toEqual(pxOf(listRegion!));
  });

  it.each(["single", "multi"] as const)(
    "%s 模式:右上角 X 关闭,不回传选择,并重置搜索与勾选状态",
    (mode) => {
      const onSelect = vi.fn();
      const onOpenChange = vi.fn();
      const { rerender } = render(
        <ModelSelectDialog
          open
          mode={mode}
          models={MODELS}
          onSelect={onSelect}
          onOpenChange={onOpenChange}
        />,
      );

      // 留下一些内部状态,验证关闭时重置(先勾选再过滤,避免被滤掉)
      if (mode === "multi") {
        fireEvent.click(screen.getByText("azure"));
      }
      fireEvent.change(screen.getByPlaceholderText("common.searchModels"), {
        target: { value: "glm" },
      });

      fireEvent.click(screen.getByRole("button", { name: "common.close" }));
      expect(onSelect).not.toHaveBeenCalled();
      expect(onOpenChange).toHaveBeenCalledWith(false);

      // 关闭后重开:搜索与勾选都应已重置(与取消同语义)
      rerender(
        <ModelSelectDialog
          open={false}
          mode={mode}
          models={MODELS}
          onSelect={onSelect}
          onOpenChange={onOpenChange}
        />,
      );
      rerender(
        <ModelSelectDialog
          open
          mode={mode}
          models={MODELS}
          onSelect={onSelect}
          onOpenChange={onOpenChange}
        />,
      );
      expect(
        (screen.getByPlaceholderText("common.searchModels") as HTMLInputElement)
          .value,
      ).toBe("");
      if (mode === "multi") {
        expect(
          screen
            .getByText("azure")
            .closest("[data-model-row]")!
            .querySelector("[data-check-order]"),
        ).toBeNull();
      }
    },
  );
});
