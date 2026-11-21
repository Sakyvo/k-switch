import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { PiModelsEditor } from "@/components/pi/PiModelsEditor";

// 本文件只测未命中画像的旧重置行为；命中路径见 PiModelsEditor.test.tsx(083)
vi.mock("@/lib/api/pi", () => ({
  piApi: { profileDefaults: vi.fn().mockResolvedValue(null) },
}));

function renderEditor(
  models: Record<string, unknown>[],
  onChange = (_m: Record<string, unknown>[]) => {},
) {
  return render(
    <PiModelsEditor
      models={models}
      onChange={onChange}
      providerBaseUrl="https://x/v1"
      providerApiKey="sk-x"
      providerApi="openai-completions"
    />,
  );
}

describe("PiModelsEditor 行与操作图标", () => {
  it("编辑/展开图标为 Pencil,测试为 TestTube,展开后为 ChevronDown", () => {
    renderEditor([{ id: "m1" }]);
    const expandBtn = screen.getByRole("button", {
      name: "pi.model.expand",
    });
    expect(expandBtn.querySelector(".lucide-pencil")).not.toBeNull();

    const testBtn = screen.getByRole("button", { name: /pi\.test/ });
    expect(testBtn.querySelector("[class*='test-tube']")).not.toBeNull();
    expect(testBtn.querySelector(".lucide-play")).toBeNull();

    fireEvent.click(expandBtn);
    const collapseBtn = screen.getByRole("button", {
      name: "pi.model.collapse",
    });
    expect(collapseBtn.querySelector(".lucide-chevron-down")).not.toBeNull();
  });

  it("删除模型走二次确认 Dialog;确认后从列表移除", () => {
    const onChange = vi.fn();
    renderEditor([{ id: "m1" }], onChange);
    fireEvent.click(screen.getByRole("button", { name: "pi.model.delete" }));
    expect(onChange).not.toHaveBeenCalled();
    expect(screen.getByText("pi.deleteTitle")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "common.delete" }));
    expect(onChange).toHaveBeenCalledWith([]);
  });

  it("取消确认不会从列表移除", () => {
    const onChange = vi.fn();
    renderEditor([{ id: "m1" }], onChange);
    fireEvent.click(
      screen.getAllByRole("button", { name: "pi.model.delete" })[0],
    );
    expect(screen.getByText("pi.deleteTitle")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "common.cancel" }));
    expect(onChange).not.toHaveBeenCalled();
  });
});

describe("PiModelsEditor 重置模型设置", () => {
  it("重随后字段显示默认生效值(1048576 / 131072),思考档位键清除", async () => {
    const onChange = vi.fn();
    renderEditor(
      [
        {
          id: "m1",
          contextWindow: 131072,
          maxTokens: 1024,
          thinkingLevelMap: { low: "low" },
          input: ["text"],
          reasoning: true,
        },
      ],
      onChange,
    );
    fireEvent.click(screen.getByRole("button", { name: "pi.model.expand" }));
    fireEvent.click(
      screen.getByRole("button", { name: /pi\.model\.resetDefaults/ }),
    );
    await waitFor(() => expect(onChange).toHaveBeenCalledTimes(1));
    const next = onChange.mock.calls[0][0] as Record<string, unknown>[];
    // 写入默认生效值(仅在表单层,不直接写盘;仅保存时由 PiProviderFormPanel 拼回)
    expect(next[0].contextWindow).toBe(1048576);
    expect(next[0].maxTokens).toBe(131072);
    expect(next[0]).not.toHaveProperty("thinkingLevelMap");
    // 未命中画像：旧行为不动 input
    expect(next[0].input).toEqual(["text"]);
    expect(next[0]).toMatchObject({ id: "m1", reasoning: true });
  });

  it("测试按钮图标为 45° 倾斜的 TestTubeDiagonal", () => {
    renderEditor([{ id: "m1" }]);
    const testBtn = screen.getByRole("button", { name: /pi\.test/ });
    expect(testBtn.querySelector(".lucide-test-tube-diagonal")).not.toBeNull();
    expect(testBtn.querySelector(".lucide-test-tube")).toBeNull();
  });
});
