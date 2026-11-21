import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { QueryClientProvider } from "@tanstack/react-query";
import { describe, expect, it, vi } from "vitest";
import { ProviderForm } from "@/components/providers/forms/ProviderForm";
import { createTestQueryClient } from "../utils/testQueryClient";

describe("ProviderForm Codex menu mappings", () => {
  it("loads provider-private mappings into the visible editor", () => {
    render(
      <QueryClientProvider client={createTestQueryClient()}>
        <ProviderForm
          appId="codex"
          providerId="provider-1"
          submitLabel="保存"
          onSubmit={vi.fn()}
          onCancel={vi.fn()}
          showButtons={false}
          initialData={{
            name: "Mapped provider",
            category: "custom",
            settingsConfig: {
              auth: { OPENAI_API_KEY: "secret" },
              config:
                'model_provider = "custom"\nmodel = "grok-4.5"\n\n[model_providers.custom]\nbase_url = "https://example.com/v1"\n',
              modelCatalog: {
                models: [
                  { displayName: "gpt-5.6-sol", model: "grok-4.5" },
                  { displayName: "gpt-5.5", model: "grok-4.3" },
                ],
              },
            },
          }}
        />
      </QueryClientProvider>,
    );

    expect(screen.getAllByLabelText("显示模型")[0]).toHaveValue("gpt-5.6-sol");
    expect(screen.getAllByLabelText("实际模型")[1]).toHaveValue("grok-4.3");
  });

  it("saves mappings with the first actual model as the provider base model", async () => {
    const onSubmit = vi.fn();
    render(
      <QueryClientProvider client={createTestQueryClient()}>
        <ProviderForm
          appId="codex"
          providerId="provider-1"
          submitLabel="保存"
          onSubmit={onSubmit}
          onCancel={vi.fn()}
          initialData={{
            name: "Mapped provider",
            category: "custom",
            settingsConfig: {
              auth: { OPENAI_API_KEY: "secret" },
              config:
                'model_provider = "custom"\nmodel = "old-model"\n\n[model_providers.custom]\nbase_url = "https://example.com/v1"\n',
              modelCatalog: {
                models: [
                  { displayName: "gpt-5.6-sol", model: "grok-4.5" },
                  { displayName: "gpt-5.5", model: "grok-4.3" },
                ],
              },
            },
          }}
        />
      </QueryClientProvider>,
    );

    fireEvent.click(screen.getByRole("button", { name: "保存" }));
    await waitFor(() => expect(onSubmit).toHaveBeenCalledOnce());

    const payload = onSubmit.mock.calls[0][0];
    const settings = JSON.parse(payload.settingsConfig);
    expect(settings.modelCatalog.models).toEqual([
      { displayName: "gpt-5.6-sol", model: "grok-4.5" },
      { displayName: "gpt-5.5", model: "grok-4.3" },
    ]);
    expect(settings.config).toMatch(/^model = "grok-4\.5"$/m);
  });

  it("removes a mapping row when both inputs are empty on blur", async () => {
    const onDirtyChange = vi.fn();
    render(
      <QueryClientProvider client={createTestQueryClient()}>
        <ProviderForm
          appId="codex"
          providerId="provider-1"
          submitLabel="保存"
          onSubmit={vi.fn()}
          onCancel={vi.fn()}
          onDirtyChange={onDirtyChange}
          initialData={{
            name: "Mapped provider",
            category: "custom",
            settingsConfig: {
              auth: { OPENAI_API_KEY: "synthetic-key" },
              config: 'model = "grok-4.5"\n',
              modelCatalog: {
                models: [
                  { displayName: "gpt-5.6-sol", model: "grok-4.5" },
                  { displayName: "keep-me", model: "kept-model" },
                ],
              },
            },
          }}
        />
      </QueryClientProvider>,
    );

    await waitFor(() => expect(onDirtyChange).toHaveBeenLastCalledWith(false));

    // 清空第一行的两个输入框
    const displayNames = screen.getAllByLabelText("显示模型");
    const actualModels = screen.getAllByLabelText("实际模型");
    expect(displayNames).toHaveLength(2);
    fireEvent.change(displayNames[0], { target: { value: "" } });
    fireEvent.change(actualModels[0], { target: { value: "" } });

    // 失焦第一行（blur 任一输入框即可触发 commitMappingBlur）
    fireEvent.blur(displayNames[0]);

    // 空行被自动删除，只剩 keep-me 一行
    await waitFor(() =>
      expect(screen.getAllByLabelText("显示模型")).toHaveLength(1),
    );
    expect(screen.getAllByLabelText("显示模型")[0]).toHaveValue("keep-me");
  });

  it("reports Codex mapping edits as an outer dirty draft", async () => {
    const onDirtyChange = vi.fn();
    render(
      <QueryClientProvider client={createTestQueryClient()}>
        <ProviderForm
          appId="codex"
          providerId="provider-1"
          submitLabel="保存"
          onSubmit={vi.fn()}
          onCancel={vi.fn()}
          onDirtyChange={onDirtyChange}
          initialData={{
            name: "Mapped provider",
            category: "custom",
            settingsConfig: {
              auth: { OPENAI_API_KEY: "synthetic-key" },
              config: 'model = "grok-4.5"\n',
              modelCatalog: {
                models: [{ displayName: "gpt-5.6-sol", model: "grok-4.5" }],
              },
            },
          }}
        />
      </QueryClientProvider>,
    );

    await waitFor(() => expect(onDirtyChange).toHaveBeenLastCalledWith(false));
    fireEvent.change(screen.getByLabelText("显示模型"), {
      target: { value: "gpt-5.6-sol-edited" },
    });
    await waitFor(() => expect(onDirtyChange).toHaveBeenLastCalledWith(true));
  });
});
