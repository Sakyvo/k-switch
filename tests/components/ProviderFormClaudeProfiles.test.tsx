import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { QueryClientProvider } from "@tanstack/react-query";
import { describe, expect, it, vi } from "vitest";
import { ProviderForm } from "@/components/providers/forms/ProviderForm";
import type { ProviderTestConfig } from "@/types";
import { createTestQueryClient } from "../utils/testQueryClient";

vi.mock("@/components/providers/forms/ClaudeLayeredConfigEditor", () => ({
  ClaudeLayeredConfigEditor: ({
    onChange,
  }: {
    onChange: (value: string) => void;
  }) => (
    <button type="button" onClick={() => onChange('{"baseOnly":false}')}>
      edit-provider-base
    </button>
  ),
}));
vi.mock("@/components/providers/forms/ConfigSectionsEntryArea", () => ({
  ConfigSectionsEntryArea: (props: {
    onRoutingChange?: (value: string) => void;
  }) => {
    const Trigger = () => (
      <button
        type="button"
        onClick={() => props.onRoutingChange?.('{"baseOnly":false}')}
      >
        edit-provider-base
      </button>
    );
    return <Trigger />;
  },
}));

vi.mock("@/components/providers/forms/ProviderAdvancedConfig", () => ({
  ProviderAdvancedConfig: ({
    onTestConfigChange,
  }: {
    onTestConfigChange: (value: ProviderTestConfig) => void;
  }) => (
    <div>
      <button
        type="button"
        onClick={() => onTestConfigChange({ enabled: true })}
      >
        edit-provider-meta
      </button>
      <button
        type="button"
        onClick={() =>
          onTestConfigChange({
            enabled: false,
            testModel: "glm-4.5-air",
          })
        }
      >
        set-model-test-target
      </button>
    </div>
  ),
}));

describe("ProviderForm Claude common-config profiles", () => {
  /** 130: 档案选择 UI 已移除；档案语义经提交 payload 的 meta 断言。 */
  async function submitNameOnly(onSubmit: ReturnType<typeof vi.fn>) {
    fireEvent.change(screen.getByLabelText("provider.name"), {
      target: { value: "Custom provider" },
    });
    fireEvent.change(screen.getByLabelText("providerForm.apiEndpoint"), {
      target: { value: "https://custom.invalid" },
    });
    fireEvent.change(screen.getByLabelText("API Key"), {
      target: { value: "synthetic-custom-key" },
    });
    fireEvent.click(screen.getByRole("button", { name: "保存" }));
    await waitFor(() => expect(onSubmit).toHaveBeenCalledOnce());
  }

  it("uses the Claude default profile ID on a new custom-form provider", async () => {
    const onSubmit = vi.fn();
    const queryClient = createTestQueryClient();
    queryClient.setQueryDefaults(["settings"], { staleTime: Infinity });
    queryClient.setQueryData(["settings"], { commonConfigConfirmed: true });
    render(
      <QueryClientProvider client={queryClient}>
        <ProviderForm
          appId="claude"
          submitLabel="保存"
          onSubmit={onSubmit}
          onCancel={vi.fn()}
        />
      </QueryClientProvider>,
    );

    await waitFor(() =>
      expect(screen.getByLabelText("provider.name")).toBeDefined(),
    );
    await submitNameOnly(onSubmit);
    expect(onSubmit.mock.calls[0][0].meta.commonConfigProfileId).toBe(
      "claude-default",
    );
  });

  it("keeps an explicit no-profile choice overriding the forced default", async () => {
    // 130: 档案选择 UI 已移除；编辑既有供应商时，原 meta 保留并原样写回。
    const onSubmit = vi.fn();
    const baseSettings = {
      env: {
        ANTHROPIC_AUTH_TOKEN: "synthetic-form-token",
        ANTHROPIC_BASE_URL: "https://form.invalid",
      },
      baseOnly: true,
    };
    render(
      <QueryClientProvider client={createTestQueryClient()}>
        <ProviderForm
          appId="claude"
          providerId="provider-1"
          submitLabel="保存"
          onSubmit={onSubmit}
          onCancel={vi.fn()}
          initialData={{
            name: "Profiled provider",
            category: "custom",
            settingsConfig: baseSettings,
            meta: { commonConfigProfileId: "profile-a" },
          }}
        />
      </QueryClientProvider>,
    );

    fireEvent.click(screen.getByRole("button", { name: "保存" }));
    await waitFor(() => expect(onSubmit).toHaveBeenCalledOnce());
    const payload = onSubmit.mock.calls[0][0];
    expect(payload.meta.commonConfigProfileId).toBe("profile-a");
    expect(payload.meta.commonConfigEnabled).toBeUndefined();
    expect(JSON.parse(payload.settingsConfig)).toEqual(baseSettings);
  });
  it("reports provider base edits as an outer dirty draft", async () => {
    const onDirtyChange = vi.fn();
    const queryClient = createTestQueryClient();
    queryClient.setQueryDefaults(["settings"], { staleTime: Infinity });
    queryClient.setQueryData(["settings"], { commonConfigConfirmed: true });
    render(
      <QueryClientProvider client={queryClient}>
        <ProviderForm
          appId="claude"
          providerId="provider-1"
          submitLabel="保存"
          onSubmit={vi.fn()}
          onCancel={vi.fn()}
          onDirtyChange={onDirtyChange}
          initialData={{
            name: "Profiled provider",
            category: "custom",
            settingsConfig: { baseOnly: true },
            meta: { commonConfigProfileId: "profile-a" },
          }}
        />
      </QueryClientProvider>,
    );

    await waitFor(() => expect(onDirtyChange).toHaveBeenLastCalledWith(false));
    fireEvent.click(screen.getByRole("button", { name: "edit-provider-base" }));
    await waitFor(() => expect(onDirtyChange).toHaveBeenLastCalledWith(true));
  });

  it("reports provider metadata edits as an outer dirty draft", async () => {
    const onDirtyChange = vi.fn();
    const queryClient = createTestQueryClient();
    queryClient.setQueryDefaults(["settings"], { staleTime: Infinity });
    queryClient.setQueryData(["settings"], { commonConfigConfirmed: true });
    render(
      <QueryClientProvider client={queryClient}>
        <ProviderForm
          appId="claude"
          providerId="provider-1"
          submitLabel="保存"
          onSubmit={vi.fn()}
          onCancel={vi.fn()}
          onDirtyChange={onDirtyChange}
          initialData={{
            name: "Profiled provider",
            category: "custom",
            settingsConfig: {},
            meta: { commonConfigProfileId: "profile-a" },
          }}
        />
      </QueryClientProvider>,
    );

    await waitFor(() => expect(onDirtyChange).toHaveBeenLastCalledWith(false));
    fireEvent.click(screen.getByRole("button", { name: "edit-provider-meta" }));
    await waitFor(() => expect(onDirtyChange).toHaveBeenLastCalledWith(true));
  });

  it("persists a model test target when separate parameters are disabled", async () => {
    const onSubmit = vi.fn();
    const queryClient = createTestQueryClient();
    queryClient.setQueryDefaults(["settings"], { staleTime: Infinity });
    queryClient.setQueryData(["settings"], { commonConfigConfirmed: true });
    queryClient.setQueryData(["newProviderCommonConfigPolicy"], {
      enabled: false,
    });

    render(
      <QueryClientProvider client={queryClient}>
        <ProviderForm
          appId="claude"
          submitLabel="保存"
          onSubmit={onSubmit}
          onCancel={vi.fn()}
        />
      </QueryClientProvider>,
    );

    fireEvent.change(screen.getByLabelText("provider.name"), {
      target: { value: "GLM provider" },
    });
    fireEvent.change(screen.getByLabelText("providerForm.apiEndpoint"), {
      target: { value: "https://glm.invalid" },
    });
    fireEvent.change(screen.getByLabelText("API Key"), {
      target: { value: "synthetic-glm-key" },
    });
    fireEvent.click(
      screen.getByRole("button", { name: "set-model-test-target" }),
    );
    fireEvent.click(screen.getByRole("button", { name: "保存" }));

    await waitFor(() => expect(onSubmit).toHaveBeenCalledOnce());
    expect(onSubmit.mock.calls[0][0].meta.testConfig).toEqual({
      enabled: false,
      testModel: "glm-4.5-air",
    });
  });
});
