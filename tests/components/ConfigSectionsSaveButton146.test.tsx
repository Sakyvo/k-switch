import { QueryClientProvider } from "@tanstack/react-query";
import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { ProviderForm } from "@/components/providers/forms/ProviderForm";
import { createTestQueryClient } from "../utils/testQueryClient";

// 用 textarea 替换 CodeMirror,便于在 jsdom 中驱动输入
vi.mock("@/components/JsonEditor", () => ({
  default: ({
    value,
    onChange,
  }: {
    value: string;
    onChange: (value: string) => void;
  }) => (
    <textarea
      value={value}
      onChange={(event) => onChange(event.target.value)}
      aria-label="mock-editor"
    />
  ),
}));

const codexConfig = `model_provider = "custom"
model = "gpt-5.6-sol"
approval_policy = "never"

[model_providers.custom]
base_url = "https://anyrouter.top/v1"
experimental_bearer_token = "sk-secret"
name = "custom"
wire_api = "responses"
`;

const renderCodexForm = (onSubmit: ReturnType<typeof vi.fn>) => {
  const queryClient = createTestQueryClient();
  queryClient.setQueryDefaults(["settings"], { staleTime: Infinity });
  queryClient.setQueryData(["settings"], { commonConfigConfirmed: true });
  return render(
    <QueryClientProvider client={queryClient}>
      <ProviderForm
        appId="codex"
        providerId="provider-1"
        submitLabel="保存"
        onSubmit={onSubmit}
        onCancel={vi.fn()}
        initialData={{
          name: "Route provider",
          category: "custom",
          settingsConfig: {
            auth: { OPENAI_API_KEY: "secret" },
            config: codexConfig,
          },
        }}
      />
    </QueryClientProvider>,
  );
};

const openConfigPanel = async () => {
  fireEvent.click(await screen.findByTestId("config-manage-entry"));
  return screen.findByTestId("config-manage-save");
};

/**
 * 146: 配置管理是全屏面板,会盖住父级表单底部的保存按钮。
 * 之前面板内没有任何保存出口,只能「返回」并触发放弃更改提示 —— 等于无法保存。
 */
describe("146 配置管理面板内的保存入口", () => {
  it("面板底部提供保存按钮,点击即提交同一张 provider 表单", async () => {
    const onSubmit = vi.fn();
    renderCodexForm(onSubmit);

    const saveButton = await openConfigPanel();

    // 面板内保存不再需要先返回外层表单
    fireEvent.click(saveButton);

    await waitFor(() => expect(onSubmit).toHaveBeenCalledTimes(1));
    const payload = onSubmit.mock.calls[0][0];
    expect(payload.name).toBe("Route provider");
    // 面板内保存走的是与面板外完全相同的提交链路
    expect(JSON.parse(payload.settingsConfig).config).toContain(
      'model_provider = "custom"',
    );
  });

  it("面板内保存后关闭面板(不再弹放弃更改提示)", async () => {
    const onSubmit = vi.fn();
    renderCodexForm(onSubmit);
    await openConfigPanel();

    // 先改一处配置,让脏检快照与当前内容不一致
    const editors = screen.getAllByLabelText("mock-editor");
    fireEvent.change(editors[0], {
      target: { value: 'model_provider = "custom"\n' },
    });

    fireEvent.click(screen.getByTestId("config-manage-save"));

    await waitFor(() =>
      expect(screen.queryByTestId("config-manage-save")).toBeNull(),
    );
    // 脏检确认框不应出现(保存是显式出口,不是放弃)
    expect(screen.queryByText(/尚未保存/)).toBeNull();
    await waitFor(() => expect(onSubmit).toHaveBeenCalledTimes(1));
  });

  it("通用配置 Tab 同样可保存(不再只有编辑器没有出口)", async () => {
    const onSubmit = vi.fn();
    renderCodexForm(onSubmit);
    await openConfigPanel();

    fireEvent.click(screen.getByRole("tab", { name: /common|通用/ }));

    fireEvent.click(screen.getByTestId("config-manage-save"));
    await waitFor(() => expect(onSubmit).toHaveBeenCalledTimes(1));
  });
});
