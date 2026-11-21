import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeAll, describe, expect, it, vi } from "vitest";

import { PiProviderFormPanel } from "@/components/pi/PiProviderFormPanel";

beforeAll(() => {
  HTMLElement.prototype.scrollIntoView ??= vi.fn();
  HTMLElement.prototype.hasPointerCapture ??= () => false;
});

const renderPanel = (
  props: Partial<Parameters<typeof PiProviderFormPanel>[0]> = {},
) =>
  render(
    <PiProviderFormPanel
      open
      onOpenChange={() => {}}
      initial={null}
      existingKeys={[]}
      onSave={vi.fn().mockResolvedValue(undefined)}
      {...props}
    />,
  );

async function choose(label: string, option: string) {
  fireEvent.keyDown(screen.getByRole("combobox", { name: label }), {
    key: "Enter",
  });
  fireEvent.click(await screen.findByRole("option", { name: option }));
}

describe("PiProviderFormPanel new-provider defaults", () => {
  it.each([
    [
      "openai-completions",
      {
        supportsDeveloperRole: false,
        supportsStore: false,
        supportsUsageInStreaming: false,
        maxTokensField: "max_tokens",
      },
    ],
    ["openai-responses", { supportsDeveloperRole: false }],
    ["azure-openai-responses", { supportsDeveloperRole: false }],
    ["anthropic-messages", undefined],
    ["google-generative-ai", undefined],
  ])(
    "saves the initial compatibility policy for %s only on explicit save",
    async (api, expected) => {
      const onSave = vi.fn().mockResolvedValue(undefined);
      renderPanel({ onSave });
      fireEvent.change(screen.getByLabelText("pi.form.key"), {
        target: { value: "new-relay" },
      });
      if (api !== "openai-completions")
        await choose("pi.form.api", String(api));
      expect(onSave).not.toHaveBeenCalled();
      fireEvent.click(screen.getByRole("button", { name: "common.save" }));
      await waitFor(() => expect(onSave).toHaveBeenCalled());
      expect(onSave.mock.calls[0][0].config.compat).toEqual(expected);
    },
  );

  it("keeps explicit auto and supported choices when changing API back and forth", async () => {
    const onSave = vi.fn().mockResolvedValue(undefined);
    renderPanel({ onSave });
    fireEvent.change(screen.getByLabelText("pi.form.key"), {
      target: { value: "new-relay" },
    });
    await choose("supportsDeveloperRole", "pi.form.compatAuto");
    await choose("supportsStore", "pi.form.compatSupported");
    await choose("pi.form.api", "anthropic-messages");
    await choose("pi.form.api", "openai-responses");
    expect(
      screen.getByRole("combobox", { name: "supportsDeveloperRole" }),
    ).toHaveTextContent("pi.form.compatAuto");
    await choose("pi.form.api", "openai-completions");
    fireEvent.click(screen.getByRole("button", { name: "common.save" }));
    await waitFor(() => expect(onSave).toHaveBeenCalled());
    expect(onSave.mock.calls[0][0].config.compat).toEqual({
      supportsStore: true,
      supportsUsageInStreaming: false,
      maxTokensField: "max_tokens",
    });
  });

  it("does not introduce compatibility defaults into a copied draft", async () => {
    const onSave = vi.fn().mockResolvedValue(undefined);
    renderPanel({
      initial: {
        key: "copy",
        config: {
          api: "openai-completions",
          models: [{ id: "example", compat: { supportsStore: true } }],
        },
      },
      onSave,
    });
    await choose("pi.form.api", "openai-responses");
    fireEvent.click(screen.getByRole("button", { name: "common.save" }));
    await waitFor(() => expect(onSave).toHaveBeenCalled());
    expect(onSave.mock.calls[0][0].config).not.toHaveProperty("compat");
    expect(onSave.mock.calls[0][0].config.models[0].compat).toEqual({
      supportsStore: true,
    });
  });
});

describe("PiProviderFormPanel compatibility", () => {
  it("reopens saved boolean states, token fields and model overrides without changing them", async () => {
    const onSave = vi.fn().mockResolvedValue(undefined);
    const config = {
      api: "openai-completions",
      compat: {
        supportsDeveloperRole: true,
        supportsStore: false,
        maxTokensField: "max_completion_tokens",
        requiresReasoningContentOnAssistantMessages: true,
      },
      models: [{ id: "example", compat: { supportsDeveloperRole: true } }],
    };
    const view = renderPanel({
      initial: { key: "relay", config },
      originalKey: "relay",
      onSave,
    });
    await choose("supportsDeveloperRole", "pi.form.compatAuto");
    await choose("supportsReasoningEffort", "pi.form.compatSupported");
    fireEvent.click(screen.getByRole("button", { name: "common.save" }));
    await waitFor(() => expect(onSave).toHaveBeenCalled());
    const saved = JSON.parse(JSON.stringify(onSave.mock.calls[0][0]));
    expect(saved.config.compat).toEqual({
      supportsStore: false,
      supportsReasoningEffort: true,
      maxTokensField: "max_completion_tokens",
      requiresReasoningContentOnAssistantMessages: true,
    });
    expect(saved.config.models).toEqual(config.models);
    view.unmount();
    renderPanel({ initial: saved, originalKey: "relay" });
    expect(
      screen.getByRole("combobox", { name: "supportsDeveloperRole" }),
    ).toHaveTextContent("pi.form.compatAuto");
    expect(
      screen.getByRole("combobox", { name: "supportsStore" }),
    ).toHaveTextContent("pi.form.compatUnsupported");
    expect(
      screen.getByRole("combobox", { name: "supportsReasoningEffort" }),
    ).toHaveTextContent("pi.form.compatSupported");
    expect(
      screen.getByRole("combobox", { name: "maxTokensField" }),
    ).toHaveTextContent("max_completion_tokens");
  });

  it.each(["azure-openai-responses", "google-generative-ai"])(
    "filters compatibility for %s",
    (api) => {
      renderPanel({
        initial: { key: "relay", config: { api } },
        originalKey: "relay",
      });
      if (api === "azure-openai-responses")
        expect(
          screen.getByRole("combobox", { name: "supportsDeveloperRole" }),
        ).toBeInTheDocument();
      else expect(screen.queryByText("pi.form.compat")).not.toBeInTheDocument();
      expect(
        screen.queryByRole("combobox", { name: "supportsStore" }),
      ).not.toBeInTheDocument();
    },
  );

  it("makes the compatibility explanation available on keyboard focus", async () => {
    renderPanel();
    fireEvent.focus(screen.getByText("supportsStore", { selector: "label" }));
    expect(await screen.findByRole("tooltip")).toHaveTextContent(
      "pi.form.compatHints.supportsStore",
    );
  });
  it("round-trips the token field and hides inapplicable keys without dropping them", async () => {
    const onSave = vi.fn().mockResolvedValue(undefined);
    renderPanel({
      initial: {
        key: "relay",
        config: {
          api: "openai-completions",
          compat: { supportsStore: true },
          models: [],
        },
      },
      originalKey: "relay",
      onSave,
    });
    await choose("maxTokensField", "max_tokens");
    await choose("pi.form.api", "openai-responses");
    expect(
      screen.getByRole("combobox", { name: "supportsDeveloperRole" }),
    ).toHaveTextContent("pi.form.compatAuto");
    expect(
      screen.queryByRole("combobox", { name: "supportsStore" }),
    ).not.toBeInTheDocument();
    await choose("pi.form.api", "anthropic-messages");
    expect(screen.queryByText("pi.form.compat")).not.toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "common.save" }));
    await waitFor(() => expect(onSave).toHaveBeenCalled());
    expect(onSave.mock.calls[0][0].config.compat).toEqual({
      supportsStore: true,
      maxTokensField: "max_tokens",
    });
  });

  it("shows unsupported stored values as preserved and only deletes them on explicit auto", async () => {
    const onSave = vi.fn().mockResolvedValue(undefined);
    renderPanel({
      initial: {
        key: "relay",
        config: {
          api: "openai-completions",
          compat: { maxTokensField: "future_tokens", supportsStore: null },
        },
      },
      originalKey: "relay",
      onSave,
    });
    expect(
      screen.getByRole("combobox", { name: "maxTokensField" }),
    ).toHaveTextContent("pi.form.compatPreserved");
    expect(
      screen.getByRole("combobox", { name: "supportsStore" }),
    ).toHaveTextContent("pi.form.compatPreserved");
    await choose("maxTokensField", "pi.form.compatAuto");
    fireEvent.click(screen.getByRole("button", { name: "common.save" }));
    await waitFor(() => expect(onSave).toHaveBeenCalled());
    expect(onSave.mock.calls[0][0].config.compat).toEqual({
      supportsStore: null,
    });
  });
  it("preserves unknown compatibility fields while editing a three-state value", async () => {
    const onSave = vi.fn().mockResolvedValue(undefined);
    renderPanel({
      initial: {
        key: "relay",
        config: {
          api: "openai-completions",
          compat: {
            supportsDeveloperRole: false,
            supportsStore: true,
            thinkingFormat: "deepseek",
            future: { enabled: true },
          },
          models: [],
        },
      },
      originalKey: "relay",
      onSave,
    });
    expect(
      screen.getByRole("combobox", { name: "supportsDeveloperRole" }),
    ).toHaveTextContent("pi.form.compatUnsupported");
    const store = screen.getByRole("combobox", { name: "supportsStore" });
    fireEvent.keyDown(store, { key: "Enter" });
    fireEvent.click(
      await screen.findByRole("option", { name: "pi.form.compatAuto" }),
    );
    fireEvent.click(screen.getByRole("button", { name: "common.save" }));
    await waitFor(() => expect(onSave).toHaveBeenCalled());
    expect(onSave.mock.calls[0][0].config.compat).toEqual({
      supportsDeveloperRole: false,
      thinkingFormat: "deepseek",
      future: { enabled: true },
    });
  });
});

describe("PiProviderFormPanel 控件复用", () => {
  it("API 类型使用 ui/select，而不是原生 <select>", () => {
    const { container } = renderPanel();
    expect(container.querySelector("select")).toBeNull();
    // ui/select 的 trigger
    expect(screen.getAllByRole("combobox").length).toBeGreaterThanOrEqual(1);
  });

  it("API Key 使用 ApiKeyInput 眼睛切换（默认隐藏）", () => {
    renderPanel();
    const input = screen.getByLabelText("pi.form.apiKey");
    expect(input).toHaveAttribute("type", "password");
    fireEvent.change(input, { target: { value: "sk-test" } });
    fireEvent.click(screen.getByRole("button", { name: "apiKeyInput.show" }));
    expect(screen.getByLabelText("pi.form.apiKey")).toHaveAttribute(
      "type",
      "text",
    );
  });

  it("名称标签不再含「即文件中的键」，且无占位符", () => {
    renderPanel();
    // zh 词不参与测试环境，但 i18n 键值里 label 文本不再以 file-key 后缀渲染。
    const label = screen.getByText("pi.form.key");
    expect(label.textContent).toBe("pi.form.key");
    const input = screen.getByLabelText("pi.form.key");
    expect(input.tagName).toBe("INPUT");
    expect(input).not.toHaveAttribute("placeholder");
  });

  it("「添加」按钮与请求头标题同行（Q5，留些许空隙）", () => {
    renderPanel();
    const label = screen.getByText("pi.form.headers");
    const addBtn = screen.getByRole("button", { name: "common.add" });
    // 按钮与 label 同一个 flex 行容器
    expect(addBtn.closest("div.flex")).toBe(label.closest("div.flex"));
  });
});

describe("PiProviderFormPanel 添加/编辑模式", () => {
  it("右上角 X 直接关闭(与返回同通道)", () => {
    const onOpenChange = vi.fn();
    renderPanel({ onOpenChange });
    fireEvent.click(screen.getByRole("button", { name: "common.close" }));
    expect(onOpenChange).toHaveBeenCalledWith(false);
  });
});

describe("PiProviderFormPanel add/edit 模式", () => {
  it("复制（initial 有 config、originalKey 为 null）按新增保存", async () => {
    const onSave = vi.fn().mockResolvedValue(undefined);
    render(
      <PiProviderFormPanel
        open
        onOpenChange={() => {}}
        initial={{ key: "91 copy", config: { baseUrl: "https://x/v1" } }}
        originalKey={null}
        existingKeys={["91"]}
        onSave={onSave}
      />,
    );
    fireEvent.click(screen.getByText("common.save"));
    await screen.findByText("common.save");
    expect(onSave).toHaveBeenCalledWith(
      expect.objectContaining({ key: "91 copy" }),
      null,
    );
  });

  it("编辑既有供应商时 originalKey 传回原始键", async () => {
    const onSave = vi.fn().mockResolvedValue(undefined);
    render(
      <PiProviderFormPanel
        open
        onOpenChange={() => {}}
        initial={{
          key: "91",
          config: { baseUrl: "https://x/v1", models: [] },
        }}
        originalKey="91"
        existingKeys={["91"]}
        onSave={onSave}
      />,
    );
    fireEvent.click(screen.getByText("common.save"));
    await screen.findByText("common.save");
    expect(onSave).toHaveBeenCalledWith(
      expect.objectContaining({ key: "91" }),
      "91",
    );
  });
});
