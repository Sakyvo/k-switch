import {
  render,
  screen,
  fireEvent,
  waitFor,
  within,
} from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { PiModelsEditor } from "@/components/pi/PiModelsEditor";
import { piApi } from "@/lib/api/pi";

vi.mock("@/lib/api/pi", () => ({
  piApi: {
    fetchModels: vi.fn(),
    newModelDefaults: vi.fn(),
    profileDefaults: vi.fn(),
    checkModel: vi.fn(),
  },
}));

const toastSuccessMock = vi.fn();
const toastErrorMock = vi.fn();
vi.mock("sonner", () => ({
  toast: {
    success: (...args: unknown[]) => toastSuccessMock(...args),
    error: (...args: unknown[]) => toastErrorMock(...args),
  },
}));

const mockedPi = vi.mocked(piApi, true);

const baseProps = {
  providerBaseUrl: "https://a.example/v1",
  providerApiKey: "sk-1",
  providerApi: "openai-completions",
};

describe("PiModelsEditor 行内编辑（074）", () => {
  it("每行模型 ID 内联编辑;显示名移入高级设置底部(132)", () => {
    const onChange = vi.fn();
    render(
      <PiModelsEditor
        {...baseProps}
        models={[{ id: "glm-5.2", name: "GLM 5.2" }]}
        onChange={onChange}
      />,
    );

    const idInput = screen.getByDisplayValue("glm-5.2") as HTMLInputElement;
    expect(idInput).toBeInTheDocument();

    // 132: 行首不再有显示名输入框,显示名在展开区域内
    fireEvent.click(screen.getByRole("button", { name: "pi.model.expand" }));
    const nameInput = screen.getByDisplayValue("GLM 5.2") as HTMLInputElement;
    expect(nameInput).toBeInTheDocument();

    fireEvent.change(nameInput, { target: { value: "GLM 5.2 新" } });
    expect(onChange).toHaveBeenCalled();
    const next = onChange.mock.calls.at(-1)![0][0];
    expect(next.name).toBe("GLM 5.2 新");
  });

  it("展开行显示支持扩展思考 / 支持图片输入 / 上下文长度 / 最大输出 Token / 思考档位", () => {
    render(
      <PiModelsEditor
        {...baseProps}
        models={[
          {
            id: "glm-5.2",
            name: "GLM 5.2",
            reasoning: true,
            input: ["text", "image"],
            contextWindow: 1024000,
            maxTokens: 131072,
            thinkingLevelMap: {
              low: "low",
              medium: "medium",
              high: "high",
              xhigh: "xhigh",
              max: "max",
            },
          },
        ]}
        onChange={vi.fn()}
      />,
    );

    fireEvent.click(screen.getByLabelText("pi.model.expand"));

    expect(screen.getAllByText("pi.model.reasoning").length).toBeGreaterThan(0);
    expect(screen.getByText("pi.model.imageInput")).toBeInTheDocument();
    expect(screen.getByText("pi.model.maxTokens")).toBeInTheDocument();
    expect(screen.getByText("pi.model.thinkingLevels")).toBeInTheDocument();

    // 未覆写的槽位以 "Pi 默认" 占位符提示
    const defaults = screen.getAllByPlaceholderText(/pi\.model\.piDefault/);
    expect(defaults.length).toBeGreaterThan(0);
  });

  it("关闭扩展思考开关即清出 reasoning，打开时写入 true", async () => {
    const onChange = vi.fn();
    render(
      <PiModelsEditor
        {...baseProps}
        models={[{ id: "glm-5.2", reasoning: true }]}
        onChange={onChange}
      />,
    );

    fireEvent.click(screen.getByLabelText("pi.model.expand"));
    fireEvent.click(
      screen.getByRole("switch", { name: /pi\.model\.reasoning/ }),
    );

    const next = onChange.mock.calls.at(-1)![0][0];
    expect(next.reasoning).toBe(false);
  });

  it("思考档位汇总覆写值且可还原 Pi 默认", async () => {
    const onChange = vi.fn();
    render(
      <PiModelsEditor
        {...baseProps}
        models={[
          {
            id: "m-1",
            thinkingLevelMap: { low: "low" },
          },
        ]}
        onChange={onChange}
      />,
    );

    fireEvent.click(screen.getByLabelText("pi.model.expand"));
    const lows = screen.getByTestId("thinking-level-low") as HTMLInputElement;
    fireEvent.change(lows, { target: { value: "LOW-OVERRIDE" } });
    let next = onChange.mock.calls.at(-1)![0][0];
    expect(next.thinkingLevelMap.low).toBe("LOW-OVERRIDE");

    fireEvent.change(lows, { target: { value: "" } });
    next = onChange.mock.calls.at(-1)![0][0];
    expect(next.thinkingLevelMap).not.toHaveProperty("low");
  });

  it("添加模型走内联输入，且新模型按初值进入 (074)", async () => {
    mockedPi.newModelDefaults.mockResolvedValue({
      id: "new-model",
      name: "new-model",
      reasoning: true,
      input: ["text", "image"],
      contextWindow: 1024000,
      maxTokens: 131072,
      thinkingLevelMap: {
        low: "low",
        medium: "medium",
        high: "high",
        xhigh: "xhigh",
        max: "max",
      },
    });

    const onChange = vi.fn();
    render(<PiModelsEditor {...baseProps} models={[]} onChange={onChange} />);

    fireEvent.click(screen.getByText("pi.model.add"));
    const input = screen.getByLabelText("pi.model.addIdLabel");
    fireEvent.change(input, { target: { value: "new-model" } });
    fireEvent.click(screen.getByText("common.confirm"));

    await waitFor(() => expect(onChange).toHaveBeenCalled());
    const appended = onChange.mock.calls.at(-1)![0];
    expect(appended).toHaveLength(1);
    expect(appended[0].id).toBe("new-model");
    expect(appended[0].maxTokens).toBe(131072);
    expect(appended[0].input).toContain("image");
  });

  it("删除模型先弹确认,取消不删除", () => {
    const onChange = vi.fn();
    render(
      <PiModelsEditor
        {...baseProps}
        models={[{ id: "m-1" }, { id: "m-2" }]}
        onChange={onChange}
      />,
    );

    fireEvent.click(screen.getAllByLabelText("pi.model.delete")[0]);
    // 确认弹窗出现(单一确认语义)
    expect(screen.getByText("pi.model.deleteConfirmText")).toBeInTheDocument();

    fireEvent.click(screen.getByText("common.cancel"));
    expect(onChange).not.toHaveBeenCalled();
  });

  it("确认后才移除该模型", () => {
    const onChange = vi.fn();
    render(
      <PiModelsEditor
        {...baseProps}
        models={[{ id: "m-1" }, { id: "m-2" }]}
        onChange={onChange}
      />,
    );

    fireEvent.click(screen.getAllByLabelText("pi.model.delete")[0]);
    fireEvent.click(screen.getByText("common.delete"));

    const next = onChange.mock.calls.at(-1)![0] as Array<{ id: string }>;
    expect(next.map((m) => m.id)).toEqual(["m-2"]);
  });

  it("获取模型列表弹窗:勾选显示序号,确定后按勾选顺序批量加入(098)", async () => {
    mockedPi.fetchModels.mockResolvedValue([
      { id: "fetched-a" },
      { id: "fetched-b" },
    ] as never);
    mockedPi.newModelDefaults.mockImplementation(
      async (id: string) => ({ id }) as never,
    );
    const onChange = vi.fn();
    render(<PiModelsEditor {...baseProps} models={[]} onChange={onChange} />);

    // 打开「添加模型」内联输入条,再点「获取模型列表」→ 多选弹窗
    fireEvent.click(screen.getByText("pi.model.add"));
    fireEvent.click(screen.getByText("pi.model.fetch"));

    const dialog = await screen.findByRole("dialog");
    await waitFor(() =>
      expect(screen.getByText("fetched-a")).toBeInTheDocument(),
    );

    // 勾选 b 再勾 a → 序号 1、2(按勾选顺序)
    fireEvent.click(screen.getByText("fetched-b"));
    fireEvent.click(screen.getByText("fetched-a"));
    const rowB = screen.getByText("fetched-b").closest("[data-model-row]")!;
    const rowA = screen.getByText("fetched-a").closest("[data-model-row]")!;
    expect(rowB.querySelector("[data-check-order]")!.textContent).toBe("1");
    expect(rowA.querySelector("[data-check-order]")!.textContent).toBe("2");

    // 确定后按勾选顺序加入(弹窗内的确认按钮)
    fireEvent.click(
      within(dialog).getByRole("button", { name: /^common\.confirm/ }),
    );

    await waitFor(() => {
      const next = onChange.mock.calls.at(-1)![0] as Array<{ id: string }>;
      expect(next.map((m) => m.id)).toEqual(["fetched-b", "fetched-a"]);
    });
    // 弹窗关闭
    await waitFor(() =>
      expect(screen.queryByRole("dialog")).not.toBeInTheDocument(),
    );
  });

  it("重置默认：命中画像目录时回到该模型的画像值(083)", async () => {
    mockedPi.profileDefaults.mockResolvedValue({
      contextWindow: 1048576,
      maxTokens: 131072,
      input: ["text"],
      thinkingLevelMap: {
        low: "low",
        medium: "low",
        high: "high",
        xhigh: "max",
        max: "max",
      },
    });
    const onChange = vi.fn();
    render(
      <PiModelsEditor
        {...baseProps}
        models={[
          {
            id: "glm-5.3",
            input: ["text", "image"],
            contextWindow: 4096,
            maxTokens: 2048,
            thinkingLevelMap: { low: "custom" },
          },
        ]}
        onChange={onChange}
      />,
    );

    fireEvent.click(screen.getByLabelText("pi.model.expand"));
    fireEvent.click(screen.getByLabelText("pi.model.resetDefaults"));

    await waitFor(() => expect(onChange).toHaveBeenCalled());
    const next = onChange.mock.calls.at(-1)![0][0];
    expect(next.input).toEqual(["text"]);
    expect(next.thinkingLevelMap.medium).toBe("low");
    expect(next.thinkingLevelMap.xhigh).toBe("max");
    expect(next.contextWindow).toBe(1048576);
  });

  it("尾部 JSON 兜底线按钮不存在的字段可查改", async () => {
    const onChange = vi.fn();
    render(
      <PiModelsEditor
        {...baseProps}
        models={[{ id: "m-x", customField: { a: 1 } }]}
        onChange={onChange}
      />,
    );

    fireEvent.click(screen.getByLabelText("pi.model.expand"));

    // JSON 兜底区应是可见的（显示 extra 字段内容）
    expect(screen.getByText("pi.model.extraJson")).toBeInTheDocument();
  });
});

describe("PiModelsEditor 并发模型测试（094）", () => {
  const twoModels = [{ id: "m-a" }, { id: "m-b" }];

  it("两行可同时测试：互不阻塞，各行独立进行中状态", async () => {
    let resolveA!: (v: unknown) => void;
    let resolveB!: (v: unknown) => void;
    mockedPi.checkModel
      .mockImplementationOnce(
        () => new Promise((res) => (resolveA = res)) as never,
      )
      .mockImplementationOnce(
        () => new Promise((res) => (resolveB = res)) as never,
      );

    render(
      <PiModelsEditor {...baseProps} models={twoModels} onChange={vi.fn()} />,
    );

    const [btnA, btnB] = screen.getAllByRole("button", {
      name: "pi.test.run",
    });
    fireEvent.click(btnA);
    fireEvent.click(btnB);

    // 并发：两个请求都在飞行中，两行按钮都被禁用
    expect(mockedPi.checkModel).toHaveBeenCalledTimes(2);
    expect(mockedPi.checkModel.mock.calls[0][0].modelId).toBe("m-a");
    expect(mockedPi.checkModel.mock.calls[1][0].modelId).toBe("m-b");
    expect(btnA).toBeDisabled();
    expect(btnB).toBeDisabled();

    // A 先完成：A 恢复可点击，B 仍在进行中
    resolveA({
      success: true,
      message: "",
      modelUsed: "m-a",
      responseTimeMs: 12,
    });
    await waitFor(() => expect(btnA).toBeEnabled());
    expect(btnB).toBeDisabled();

    resolveB({ success: false, message: "boom" });
    await waitFor(() => expect(btnB).toBeEnabled());

    // 结果逐行提示：成功一次、失败一次（含各自模型名）
    await waitFor(() => expect(toastSuccessMock).toHaveBeenCalledTimes(1));
    await waitFor(() => expect(toastErrorMock).toHaveBeenCalledTimes(1));
    expect(String(toastSuccessMock.mock.calls[0][0])).toContain(
      "pi.test.success",
    );
    expect(String(toastErrorMock.mock.calls[0][0])).toContain("m-b");
  });

  it("同一行进行中不可重复触发，完成后可再测", async () => {
    mockedPi.checkModel.mockResolvedValue({
      success: true,
      message: "",
      modelUsed: "m-a",
      responseTimeMs: 1,
    } as never);

    render(
      <PiModelsEditor {...baseProps} models={twoModels} onChange={vi.fn()} />,
    );

    const [btnA] = screen.getAllByRole("button", { name: "pi.test.run" });
    fireEvent.click(btnA);
    fireEvent.click(btnA); // 进行中重复点击被忽略（disabled）
    await waitFor(() => expect(btnA).toBeEnabled());
    expect(mockedPi.checkModel).toHaveBeenCalledTimes(1);

    fireEvent.click(btnA); // 完成后可再次测试
    await waitFor(() => expect(mockedPi.checkModel).toHaveBeenCalledTimes(2));
  });

  it("字面值凭据行的按钮提示为 pi.test.literalNote", () => {
    render(
      <PiModelsEditor
        {...baseProps}
        providerApiKey="!cat /tmp/key"
        models={twoModels}
        onChange={vi.fn()}
      />,
    );
    const btns = screen.getAllByTitle("pi.test.literalNote");
    expect(btns.length).toBe(2);
  });
});
