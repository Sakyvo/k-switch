import { render, screen, fireEvent } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { PiModelsEditor } from "@/components/pi/PiModelsEditor";

vi.mock("@/lib/api/pi", () => ({
  piApi: {
    fetchModels: vi.fn(),
    newModelDefaults: vi.fn(),
  },
}));

const baseProps = {
  providerBaseUrl: "https://a.example/v1",
  providerApiKey: "sk-1",
  providerApi: "openai-completions",
};

describe("PiModelsEditor 弹窗层级(082)", () => {
  it("删除确认弹窗在 FullScreenPanel(z-60)之上,避免 pointer-events 全锁死", () => {
    render(
      <PiModelsEditor
        {...baseProps}
        models={[{ id: "glm-5.2" }]}
        onChange={vi.fn()}
      />,
    );

    fireEvent.click(screen.getByLabelText("pi.model.delete"));

    const dialog = screen.getByRole("dialog");
    expect(dialog.className).toContain("z-[110]");
  });

  it("获取模型列表已改为统一弹窗(098)", async () => {
    const { piApi } = await import("@/lib/api/pi");
    vi.mocked(piApi.fetchModels).mockResolvedValue([
      { id: "glm-5.2" },
    ] as never);
    render(<PiModelsEditor {...baseProps} models={[]} onChange={vi.fn()} />);

    // 下拉触发按钮在「添加模型」输入条内互见,点击后打开 modal 弹窗
    fireEvent.click(screen.getByText("pi.model.add"));
    fireEvent.click(screen.getByText("pi.model.fetch"));

    const dialog = await screen.findByRole("dialog");
    // 弹窗层级高于 FullScreenPanel(z-60)
    expect(dialog.className).toContain("z-[110]");
  });
});
