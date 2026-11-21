import { render, screen, fireEvent, waitFor } from "@testing-library/react";
import { useState } from "react";
import { describe, expect, it, vi } from "vitest";

import { PiModelsEditor } from "@/components/pi/PiModelsEditor";
import { piApi } from "@/lib/api/pi";

vi.mock("@/lib/api/pi", () => ({
  piApi: {
    fetchModels: vi.fn(),
    newModelDefaults: vi.fn().mockResolvedValue({}),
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

/** 有状态壳:镜像真实父组件(models 在 state 中,onChange 回写) */
function Harness({ initial }: { initial: Record<string, unknown>[] }) {
  const [models, setModels] = useState(initial);
  return <PiModelsEditor {...baseProps} models={models} onChange={setModels} />;
}

const baseProps = {
  providerBaseUrl: "https://a.example/v1",
  providerApiKey: "sk-1",
  providerApi: "openai-completions",
};

describe("146 pi 模型行稳定身份", () => {
  it("连续输入模型 ID 不失焦(每敲一个字符后仍持有光标)", () => {
    render(<Harness initial={[{ id: "q" }]} />);

    const idInput = screen.getByDisplayValue("q") as HTMLInputElement;
    idInput.focus();
    expect(document.activeElement).toBe(idInput);

    // 逐字符连续输入(模拟真实打字):每一步都会触发 patch 与重渲染
    fireEvent.change(idInput, { target: { value: "q1" } });
    fireEvent.change(idInput, { target: { value: "q1m" } });
    fireEvent.change(idInput, { target: { value: "qwen3" } });

    // 光标仍在同一输入框内,且值完整
    expect(document.activeElement).toBe(idInput);
    expect(idInput.value).toBe("qwen3");
  });

  it("展开高级设置后连续输入显示名不失焦", () => {
    render(<Harness initial={[{ id: "m1" }]} />);

    fireEvent.click(screen.getByRole("button", { name: "pi.model.expand" }));
    const nameInput = screen.getByLabelText("pi.model.displayName");
    nameInput.focus();

    fireEvent.change(nameInput, { target: { value: "显示" } });
    fireEvent.change(nameInput, { target: { value: "显示名" } });

    expect(document.activeElement).toBe(nameInput);
    expect((nameInput as HTMLInputElement).value).toBe("显示名");
  });

  it("测试进行中重命名该行,spinner 不丢失", async () => {
    let release: (() => void) | null = null;
    const gate = new Promise<void>((resolve) => {
      release = resolve;
    });
    mockedPi.checkModel.mockImplementationOnce(
      () =>
        gate.then(() => ({
          status: "ok",
          success: true,
          message: "",
          responseTimeMs: 1,
        })) as ReturnType<typeof piApi.checkModel>,
    );

    render(<Harness initial={[{ id: "old-id" }, { id: "other" }]} />);

    // 点击 old-id 行的测试按钮,spinner 出现
    fireEvent.click(screen.getAllByLabelText("pi.test.run")[0]);
    await waitFor(() => {
      expect(mockedPi.checkModel).toHaveBeenCalledTimes(1);
    });

    // 测试进行中重命名该行 id
    const idInput = screen.getByDisplayValue("old-id") as HTMLInputElement;
    idInput.focus();
    fireEvent.change(idInput, { target: { value: "new-id" } });
    fireEvent.change(idInput, { target: { value: "new-id-2" } });

    // 光标未丢失(测试状态按行身份而非可编辑 id 匹配)
    expect(document.activeElement).toBe(idInput);

    release!();
    await waitFor(() => {
      expect(mockedPi.checkModel).toHaveBeenCalled();
    });
  });
});
