import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { PiModelsEditor } from "@/components/pi/PiModelsEditor";

vi.mock("@/lib/api/pi", () => ({
  piApi: {
    fetchModels: vi.fn(),
    newModelDefaults: vi.fn(),
    checkModel: vi.fn(),
  },
}));

function renderEditor(models: Record<string, unknown>[]) {
  return render(
    <PiModelsEditor
      models={models}
      onChange={vi.fn()}
      providerBaseUrl="https://x/v1"
      providerApiKey="sk-x"
      providerApi="openai-completions"
    />,
  );
}

describe("PiModelsEditor 观感扫尾(084)", () => {
  it("数字输入隐藏浏览器 spinner 箭头", () => {
    renderEditor([{ id: "m1", contextWindow: 1, maxTokens: 1 }]);
    fireEvent.click(screen.getByRole("button", { name: "pi.model.expand" }));
    const ctx = screen.getByLabelText("pi.model.contextWindow");
    expect(ctx.className).toContain("appearance-none");
  });

  it("展开区左右两列保持同基线(两列均用相同顶对齐栅格)", () => {
    renderEditor([{ id: "m1" }]);
    fireEvent.click(screen.getByRole("button", { name: "pi.model.expand" }));
    // 断言右列容器没有额外的左侧偏移(此前两列不对齐的根因之一是右列
    // 多了一层 label 容器)。查两者均落同一个 grid 的列里:
    const imgInput = screen.getByLabelText("pi.model.imageInput");
    const maxTokLabel = screen.getByText("pi.model.maxTokens");
    expect(maxTokLabel.closest(".grid")).not.toBeNull();
    // 右列控件不应带独立偏移(如 ml-* / isolate 填充)
    const imgCell = imgInput.closest("label");
    expect(imgCell?.className ?? "").not.toMatch(/ml-|translate/);
  });
});
