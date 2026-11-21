import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";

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

vi.mock("sonner", () => ({
  toast: { success: vi.fn(), error: vi.fn() },
}));

const mockedPi = vi.mocked(piApi, true);

const baseProps = {
  providerBaseUrl: "https://a.example/v1",
  providerApiKey: "sk-1",
  providerApi: "openai-completions",
  onChange: vi.fn(),
};

describe("179 请求头贯穿测试与拉取", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    mockedPi.checkModel.mockResolvedValue({
      status: "operational",
      success: true,
      message: "ok",
    });
    mockedPi.fetchModels.mockResolvedValue([{ id: "m1" }]);
  });

  it("模型测试发送未保存的供应商头，不被草稿后续变化影响", async () => {
    const providerHeaders = {
      "User-Agent": "codex_cli_rs/1.2.4 (compatible; pi-agent/latest)",
      Accept: "application/json, text/event-stream",
    };
    const { rerender } = render(
      <PiModelsEditor
        {...baseProps}
        providerHeaders={providerHeaders}
        models={[{ id: "m1" }]}
      />,
    );

    fireEvent.click(screen.getAllByLabelText("pi.test.run")[0]);
    await waitFor(() => expect(mockedPi.checkModel).toHaveBeenCalled());

    // 草稿随后变化不影响已发出的在途请求参数快照
    rerender(
      <PiModelsEditor
        {...baseProps}
        providerHeaders={{ "User-Agent": "changed" }}
        models={[{ id: "m1" }]}
      />,
    );

    expect(mockedPi.checkModel.mock.calls[0][0]).toMatchObject({
      headers: providerHeaders,
      apiType: "openai-completions",
      apiKey: "sk-1",
      baseUrl: "https://a.example/v1",
    });
  });

  it("模型级请求头按大小写不敏感覆盖供应商同名头，并保留其他供应商头", async () => {
    render(
      <PiModelsEditor
        {...baseProps}
        providerHeaders={{
          "User-Agent": "provider-agent",
          "X-Keep": "kept",
          Accept: "application/json",
        }}
        models={[
          {
            id: "m1",
            headers: { "user-agent": "model-agent", "X-Model": "1" },
          },
        ]}
      />,
    );

    fireEvent.click(screen.getAllByLabelText("pi.test.run")[0]);
    await waitFor(() => expect(mockedPi.checkModel).toHaveBeenCalled());

    const headers = mockedPi.checkModel.mock.calls[0][0].headers as Record<
      string,
      string
    >;
    expect(headers["User-Agent"]).toBe("model-agent");
    expect(
      Object.keys(headers).filter((k) => k.toLowerCase() === "user-agent"),
    ).toHaveLength(1);
    expect(headers["X-Keep"]).toBe("kept");
    expect(headers.Accept).toBe("application/json");
    expect(headers["X-Model"]).toBe("1");
  });

  it("拉取模型使用供应商当前头，不借用某个模型的头", async () => {
    render(
      <PiModelsEditor
        {...baseProps}
        providerHeaders={{ "X-Relay": "on" }}
        models={[{ id: "m1", headers: { "X-Model": "should-not-leak" } }]}
      />,
    );

    // 获取模型列表按钮位于「添加模型」输入行内，需先展开该行
    fireEvent.click(screen.getByText("pi.model.add"));
    fireEvent.click(await screen.findByText("pi.model.fetch"));
    await waitFor(() => expect(mockedPi.fetchModels).toHaveBeenCalled());

    expect(mockedPi.fetchModels).toHaveBeenCalledWith(
      "https://a.example/v1",
      "sk-1",
      "openai-completions",
      { "X-Relay": "on" },
    );
  });

  it("没有自定义头时保持原调用语义", async () => {
    render(<PiModelsEditor {...baseProps} models={[{ id: "m2" }]} />);

    fireEvent.click(screen.getAllByLabelText("pi.test.run")[0]);
    await waitFor(() => expect(mockedPi.checkModel).toHaveBeenCalled());
    expect(mockedPi.checkModel.mock.calls[0][0].headers).toEqual({});

    fireEvent.click(screen.getByText("pi.model.add"));
    fireEvent.click(await screen.findByText("pi.model.fetch"));
    await waitFor(() => expect(mockedPi.fetchModels).toHaveBeenCalled());
    expect(mockedPi.fetchModels.mock.calls[0][3]).toBeUndefined();
  });
});
