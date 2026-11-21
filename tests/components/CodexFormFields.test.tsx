import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { useState } from "react";
import { describe, expect, it, vi } from "vitest";
import { CodexFormFields } from "@/components/providers/forms/CodexFormFields";
import type { CodexMenuMapping } from "@/types";

const fetchModelsMock = vi.hoisted(() => vi.fn());
vi.mock("@/lib/api/model-fetch", async () => {
  const actual = await vi.importActual<typeof import("@/lib/api/model-fetch")>(
    "@/lib/api/model-fetch",
  );
  return { ...actual, fetchModelsForConfig: fetchModelsMock };
});

function MappingHarness() {
  const [mappings, setMappings] = useState<CodexMenuMapping[]>([
    { displayName: "gpt-6-astra", model: "grok-4.5" },
    { displayName: "gpt-6-sol", model: "grok-4.3" },
  ]);

  return (
    <CodexFormFields
      codexApiKey="secret"
      onApiKeyChange={vi.fn()}
      category="custom"
      shouldShowApiKeyLink={false}
      websiteUrl=""
      shouldShowSpeedTest={false}
      codexBaseUrl="https://example.com/v1"
      onBaseUrlChange={vi.fn()}
      isFullUrl={false}
      onFullUrlChange={vi.fn()}
      isEndpointModalOpen={false}
      onEndpointModalToggle={vi.fn()}
      autoSelect={false}
      onAutoSelectChange={vi.fn()}
      shouldShowModelField={false}
      speedTestEndpoints={[]}
      modelMappings={mappings}
      onModelMappingsChange={setMappings}
    />
  );
}

describe("CodexFormFields menu mappings", () => {
  it("adds, orders, edits, and removes provider-scoped mappings", () => {
    render(<MappingHarness />);

    expect(screen.getAllByLabelText("显示模型")[0]).toHaveValue("gpt-6-astra");
    expect(screen.getAllByLabelText("实际模型")[0]).toHaveValue("grok-4.5");

    fireEvent.click(screen.getByRole("button", { name: "上移 gpt-6-sol" }));
    expect(screen.getAllByLabelText("显示模型")[0]).toHaveValue("gpt-6-sol");

    fireEvent.change(screen.getAllByLabelText("显示模型")[0], {
      target: { value: "gpt-6-astra-fast" },
    });
    expect(screen.getAllByLabelText("显示模型")[0]).toHaveValue(
      "gpt-6-astra-fast",
    );

    fireEvent.click(screen.getByRole("button", { name: "删除 gpt-6-astra" }));
    expect(screen.getAllByLabelText("显示模型")).toHaveLength(1);

    fireEvent.click(screen.getByRole("button", { name: "添加映射" }));
    expect(screen.getAllByLabelText("显示模型")).toHaveLength(2);
    expect(screen.getByText(/重启 Codex/)).toBeInTheDocument();
    expect(screen.getByText(/codex -m/)).toBeInTheDocument();
  });
});

describe("CodexFormFields global default model", () => {
  const renderFields = (onGlobalDefaultModelChange = vi.fn()) =>
    render(
      <CodexFormFields
        codexApiKey="secret"
        onApiKeyChange={vi.fn()}
        category="custom"
        shouldShowApiKeyLink={false}
        websiteUrl=""
        shouldShowSpeedTest={false}
        codexBaseUrl="https://example.com/v1"
        onBaseUrlChange={vi.fn()}
        isFullUrl={false}
        onFullUrlChange={vi.fn()}
        isEndpointModalOpen={false}
        onEndpointModalToggle={vi.fn()}
        autoSelect={false}
        onAutoSelectChange={vi.fn()}
        modelName=""
        onModelNameChange={vi.fn()}
        globalDefaultModel="gpt-6-astra"
        onGlobalDefaultModelChange={onGlobalDefaultModelChange}
        speedTestEndpoints={[]}
      />,
    );

  it("shows an editable saved value without a model placeholder (150)", () => {
    renderFields();

    expect(screen.getByLabelText("默认兜底模型")).not.toHaveAttribute(
      "placeholder",
      "默认: gpt-6-astra",
    );
    expect(screen.getByLabelText("全局默认模型")).toHaveValue("gpt-6-astra");
    expect(screen.queryByRole("listbox")).not.toBeInTheDocument();
  });

  it("presents candidates in an in-app list that can be picked to save", async () => {
    const save = vi.fn(async (model: string) => model.trim());
    renderFields(save);

    fireEvent.click(screen.getByLabelText("显示候选模型"));

    expect(
      screen.getAllByRole("option").map((option) => option.textContent),
    ).toEqual([
      "gpt-6-astra",
      "gpt-6.1-sol",
      "gpt-6-sol",
      "gpt-6-luna",
      "gpt-5.6-sol",
    ]);

    fireEvent.click(screen.getByRole("option", { name: "gpt-6.1-sol" }));

    await waitFor(() => expect(save).toHaveBeenCalledWith("gpt-6.1-sol"));
    await waitFor(() =>
      expect(screen.getByLabelText("全局默认模型")).toHaveValue("gpt-6.1-sol"),
    );
    expect(screen.queryByRole("option")).not.toBeInTheDocument();
  });

  it("commits fixed choices immediately and manual values on blur or Enter", async () => {
    const save = vi.fn(async (model: string) => model.trim());
    renderFields(save);
    const input = screen.getByLabelText("全局默认模型");

    fireEvent.change(input, { target: { value: "gpt-6-sol" } });
    await waitFor(() => expect(save).toHaveBeenCalledWith("gpt-6-sol"));

    fireEvent.change(input, { target: { value: "custom-upstream-model" } });
    fireEvent.blur(input);
    await waitFor(() =>
      expect(save).toHaveBeenCalledWith("custom-upstream-model"),
    );

    fireEvent.change(input, { target: { value: "keyboard-model" } });
    fireEvent.keyDown(input, { key: "Enter" });
    await waitFor(() => expect(save).toHaveBeenCalledWith("keyboard-model"));
  });

  it("restores the saved value on Escape, blank input, and save failure", async () => {
    const save = vi.fn<(model: string) => Promise<string>>();
    renderFields(save);
    const input = screen.getByLabelText("全局默认模型");

    fireEvent.change(input, { target: { value: "discarded-model" } });
    fireEvent.keyDown(input, { key: "Escape" });
    expect(input).toHaveValue("gpt-6-astra");
    expect(save).not.toHaveBeenCalled();

    fireEvent.change(input, { target: { value: "   " } });
    fireEvent.blur(input);
    await waitFor(() => expect(input).toHaveValue("gpt-6-astra"));
    expect(save).not.toHaveBeenCalled();

    save.mockRejectedValueOnce(new Error("synthetic save failure"));
    fireEvent.change(input, { target: { value: "failed-model" } });
    fireEvent.blur(input);
    await waitFor(() => expect(save).toHaveBeenCalledWith("failed-model"));
    await waitFor(() => expect(input).toHaveValue("gpt-6-astra"));
  });

  it("全局默认模型候选菜单:点击菜单外任意处即收起（不提交草稿）", () => {
    const save = vi.fn<(model: string) => Promise<string>>();
    renderFields(save);

    fireEvent.click(screen.getByLabelText("显示候选模型"));
    expect(screen.getByRole("listbox")).toBeInTheDocument();

    fireEvent.mouseDown(document.body);
    expect(screen.queryByRole("listbox")).toBeNull();
    expect(save).not.toHaveBeenCalled();

    // 点击候选仍能正常选中并收起（回归）
    fireEvent.click(screen.getByLabelText("显示候选模型"));
    fireEvent.click(screen.getByRole("option", { name: "gpt-6-luna" }));
    expect(screen.queryByRole("listbox")).toBeNull();
  });
});

describe("CodexFormFields 获取模型列表直出弹窗（352）", () => {
  const harnessProps = {
    codexApiKey: "secret",
    onApiKeyChange: vi.fn(),
    category: "custom" as const,
    shouldShowApiKeyLink: false,
    websiteUrl: "",
    shouldShowSpeedTest: false,
    codexBaseUrl: "https://example.com/v1",
    onBaseUrlChange: vi.fn(),
    isFullUrl: false,
    onFullUrlChange: vi.fn(),
    isEndpointModalOpen: false,
    onEndpointModalToggle: vi.fn(),
    autoSelect: false,
    onAutoSelectChange: vi.fn(),
    speedTestEndpoints: [],
  };

  function ModelFetchHarness({
    onModelNameChange,
  }: {
    onModelNameChange: (v: string) => void;
  }) {
    const [modelName, setModelName] = useState("");
    return (
      <CodexFormFields
        {...harnessProps}
        modelName={modelName}
        onModelNameChange={(v) => {
          setModelName(v);
          onModelNameChange(v);
        }}
        globalDefaultModel="gpt-6-astra"
        onGlobalDefaultModelChange={vi.fn(async (m: string) => m)}
      />
    );
  }

  it("点「获取模型列表」立即出弹窗；拉取完成后可选中回填，且输入行不再有展开按钮", async () => {
    let resolveFetch!: (v: { id: string }[]) => void;
    fetchModelsMock.mockReturnValue(
      new Promise((resolve) => (resolveFetch = resolve)),
    );
    const onModelNameChange = vi.fn();
    render(<ModelFetchHarness onModelNameChange={onModelNameChange} />);

    fireEvent.click(
      screen.getByRole("button", { name: "providerForm.fetchModels" }),
    );

    // 未等待拉取完成即出弹窗（加载中状态）
    expect(await screen.findByRole("dialog")).toBeInTheDocument();
    expect(fetchModelsMock).toHaveBeenCalledTimes(1);

    resolveFetch([{ id: "gpt-6.1-sol" }, { id: "kimi-k3" }]);
    const idInput = screen.getByLabelText("默认兜底模型");

    fireEvent.click(await screen.findByText("kimi-k3"));
    expect(onModelNameChange).toHaveBeenCalledWith("kimi-k3");
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(idInput).toHaveValue("kimi-k3");

    // 拉取完成后输入行仍无展开按钮（title 为获取模型列表的图标钮已移除）
    expect(screen.queryAllByTitle("providerForm.fetchModels")).toHaveLength(0);
  });

  it("拉取结果为空：不开空弹窗，仅提示", async () => {
    fetchModelsMock.mockResolvedValue([]);
    render(<ModelFetchHarness onModelNameChange={vi.fn()} />);

    fireEvent.click(
      screen.getByRole("button", { name: "providerForm.fetchModels" }),
    );

    await waitFor(() => expect(fetchModelsMock).toHaveBeenCalledTimes(1));
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(screen.queryByText("kimi-k3")).toBeNull();
  });
});
