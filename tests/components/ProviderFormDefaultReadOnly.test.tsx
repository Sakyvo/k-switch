import { QueryClientProvider } from "@tanstack/react-query";
import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { ProviderForm } from "@/components/providers/forms/ProviderForm";
import { createTestQueryClient } from "../utils/testQueryClient";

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

// 只 mock 档案选择器 UI,保留真实 ClaudeLayeredConfigEditor 观察通用面板数据源
vi.mock("@/components/providers/forms/CommonConfigProfiles", () => ({
  CommonConfigProfiles: () => <div data-testid="profile-selector" />,
}));

const renderClaudeForm = (
  onSubmit: ReturnType<typeof vi.fn>,
  meta?: Record<string, unknown>,
) => {
  const queryClient = createTestQueryClient();
  queryClient.setQueryDefaults(["settings"], { staleTime: Infinity });
  queryClient.setQueryData(["settings"], { commonConfigConfirmed: true });
  return render(
    <QueryClientProvider client={queryClient}>
      <ProviderForm
        appId="claude"
        providerId="provider-p"
        submitLabel="保存"
        onSubmit={onSubmit}
        onCancel={vi.fn()}
        initialData={{
          name: "Claude provider",
          category: "custom",
          settingsConfig: {
            env: { ANTHROPIC_BASE_URL: "https://claude.example.com" },
          },
          meta,
        }}
      />
    </QueryClientProvider>,
  );
};

describe("ProviderForm: default profile common panel is read-only and shows disk content", () => {
  it(
    "shows the default profile content in the common panel and blocks in-form editing",
    { timeout: 20000 },
    async () => {
      const onSubmit = vi.fn();
      renderClaudeForm(onSubmit);

      // 142:配置管理统一入口,打开后切到「通用配置」Tab(radix 以 pointerUp 激活)
      const manageEntry = await screen.findByTestId("config-manage-entry");
      fireEvent.click(manageEntry);
      fireEvent.mouseDown(
        screen.getByRole("tab", { name: "layeredConfig.commonSection" }),
        { button: 0 },
      );

      // liveProfiles 返回 claude-default(content={"includeCoAuthoredBy":false}),profileId 为 null → 用 default
      await waitFor(
        () =>
          expect(
            screen.getByDisplayValue(/includeCoAuthoredBy/),
          ).toBeInTheDocument(),
        { timeout: 8000 },
      );

      const editors = screen.getAllByLabelText(
        "mock-editor",
      ) as HTMLTextAreaElement[];
      // editors[0]=路由区,editors[1]=通用面板
      const commonEditor = editors[1];
      expect(commonEditor.value).toContain("includeCoAuthoredBy");
      // 端点不出现在通用面板
      expect(commonEditor.value).not.toContain("ANTHROPIC_BASE_URL");

      // 尝试就地编辑:default 只读,保存时不应把编辑写入档案(未触发 common 草稿)
      fireEvent.change(commonEditor, {
        target: { value: '{"permissions":true}' },
      });
      fireEvent.click(screen.getByRole("button", { name: "保存" }));

      // Claude 缺少 API Key 弹软校验确认;确认后仍应保存
      const confirm = await screen.findByRole("button", { name: "仍要保存" });
      fireEvent.click(confirm);

      await waitFor(() => expect(onSubmit).toHaveBeenCalledTimes(1));

      // 提交的 settingsConfig 是路由内容,不应因通用面板编辑而被改写
      const payload = onSubmit.mock.calls[0][0];
      expect(JSON.stringify(payload)).not.toContain("permissions");
    },
  );
});
