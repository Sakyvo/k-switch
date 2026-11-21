import {
  render,
  screen,
  fireEvent,
  waitFor,
  within,
} from "@testing-library/react";
import { describe, expect, it, vi, beforeEach } from "vitest";

import { PiModelsEditor } from "@/components/pi/PiModelsEditor";
import { piApi } from "@/lib/api/pi";

vi.mock("@/lib/api/pi", () => ({
  piApi: {
    fetchModels: vi.fn(),
    newModelDefaults: vi.fn(),
  },
}));

const mockedPi = vi.mocked(piApi, true);

const baseProps = {
  providerBaseUrl: "https://a.example/v1",
  providerApiKey: "sk-1",
  providerApi: "openai-completions",
};

describe("获取模型列表统一弹窗(098)", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    mockedPi.fetchModels.mockResolvedValue([
      { id: "glm-5.2" },
      { id: "m7" },
    ] as never);
    mockedPi.newModelDefaults.mockImplementation(
      async (id: string) =>
        ({
          id,
          contextWindow: 1048576,
          maxTokens: 131072,
          input: ["text"],
          reasoning: false,
        }) as never,
    );
  });

  it("点添加模型,输入条右侧出「获取模型列表」按钮;点击打开弹窗", async () => {
    render(<PiModelsEditor {...baseProps} models={[]} onChange={vi.fn()} />);
    fireEvent.click(screen.getByText("pi.model.add"));
    expect(screen.getByLabelText("pi.model.addIdLabel")).toBeInTheDocument();
    const fetchBtn = await screen.findAllByText("pi.model.fetch");
    expect(fetchBtn.length).toBeGreaterThan(0);

    fireEvent.click(screen.getByText("pi.model.fetch"));
    expect(await screen.findByRole("dialog")).toBeInTheDocument();
    expect(screen.getByText("common.selectModelTitle")).toBeInTheDocument();
  });

  it("多选勾选显示序号,确定后按勾选顺序加入;弹窗关闭", async () => {
    const onChange = vi.fn();
    render(<PiModelsEditor {...baseProps} models={[]} onChange={onChange} />);
    fireEvent.click(screen.getByText("pi.model.add"));
    fireEvent.click(screen.getByText("pi.model.fetch"));

    const dialog = await screen.findByRole("dialog");
    await screen.findByText("glm-5.2");

    fireEvent.click(screen.getByText("glm-5.2"));
    fireEvent.click(screen.getByText("m7"));
    const rowG = screen.getByText("glm-5.2").closest("[data-model-row]")!;
    const rowM = screen.getByText("m7").closest("[data-model-row]")!;
    expect(rowG.querySelector("[data-check-order]")!.textContent).toBe("1");
    expect(rowM.querySelector("[data-check-order]")!.textContent).toBe("2");

    fireEvent.click(
      within(dialog).getByRole("button", { name: /^common\.confirm/ }),
    );

    await waitFor(() => expect(onChange).toHaveBeenCalled());
    const next = onChange.mock.calls.at(-1)![0] as Array<{ id: string }>;
    expect(next.map((m) => m.id)).toEqual(["glm-5.2", "m7"]);

    await waitFor(() =>
      expect(screen.queryByRole("dialog")).not.toBeInTheDocument(),
    );
  });

  it("取消仅关闭弹窗,不加入;手动输入不受影响", async () => {
    const onChange = vi.fn();
    render(<PiModelsEditor {...baseProps} models={[]} onChange={onChange} />);
    fireEvent.click(screen.getByText("pi.model.add"));
    fireEvent.click(screen.getByText("pi.model.fetch"));
    const dialog = await screen.findByRole("dialog");
    await screen.findByText("glm-5.2");

    fireEvent.click(screen.getByText("glm-5.2"));
    fireEvent.click(
      within(dialog).getByRole("button", { name: "common.cancel" }),
    );

    await waitFor(() =>
      expect(screen.queryByRole("dialog")).not.toBeInTheDocument(),
    );
    expect(onChange).not.toHaveBeenCalled();

    // 手动输入依然起作用
    const input = screen.getByLabelText("pi.model.addIdLabel");
    fireEvent.change(input, { target: { value: "manual-x" } });
    expect((input as HTMLInputElement).value).toBe("manual-x");
  });
});
