import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";
import CodexConfigEditor from "@/components/providers/forms/CodexConfigEditor";
import { ClaudeLayeredConfigEditor } from "@/components/providers/forms/ClaudeLayeredConfigEditor";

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

const client = () => {
  const c = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  });
  return c;
};

describe("provider editor common panel mirrors the selected profile", () => {
  it("Codex common panel shows the profile content and is read-only for default", async () => {
    // 路由文本含 base_url,通用面板来自 profile(不含 base_url)
    const onCommonChange = vi.fn();
    render(
      <QueryClientProvider client={client()}>
        <CodexConfigEditor
          authValue="{}"
          configValue={
            'model_provider = "custom"\n\n[model_providers.custom]\nbase_url = "https://anyrouter.top/v1"\n'
          }
          commonText={'approval_policy = "never"\n'}
          commonReadOnly
          onCommonChange={onCommonChange}
          onAuthChange={vi.fn()}
          onRoutingChange={vi.fn()}
          authError=""
          configError=""
        />
      </QueryClientProvider>,
    );

    // 通用面板显示 profile 内容,且 base_url 不在通用面板
    const editors = screen.getAllByLabelText(
      "mock-editor",
    ) as HTMLTextAreaElement[];
    const commonEditor = editors[1];
    // 等待拆分与渲染稳定
    await new Promise((r) => setTimeout(r, 300));
    expect(commonEditor.value).toContain("approval_policy");
    expect(commonEditor.value).not.toContain("anyrouter");

    // default 只读:编辑不触发 onCommonChange
    fireEvent.change(commonEditor, { target: { value: "edited\n" } });
    expect(onCommonChange).not.toHaveBeenCalled();
    // 只读提示出现
    expect(
      screen.getByText(
        /default 通用配置只读|read-only|default 共通設定は読み取り専用/,
      ),
    ).toBeInTheDocument();
  });

  it("self-built profile common panel is editable and lifts changes up", () => {
    const onCommonChange = vi.fn();
    render(
      <QueryClientProvider client={client()}>
        <CodexConfigEditor
          authValue="{}"
          configValue={'model_provider = "custom"\n'}
          commonText={'approval_policy = "never"\n'}
          commonReadOnly={false}
          onCommonChange={onCommonChange}
          onAuthChange={vi.fn()}
          onRoutingChange={vi.fn()}
          authError=""
          configError=""
        />
      </QueryClientProvider>,
    );

    const editors = screen.getAllByLabelText(
      "mock-editor",
    ) as HTMLTextAreaElement[];
    const commonEditor = editors[1];
    fireEvent.change(commonEditor, {
      target: { value: 'approval_policy = "always"\n' },
    });
    expect(onCommonChange).toHaveBeenCalledWith('approval_policy = "always"\n');
  });
});

describe("Claude provider editor common panel mirrors the selected profile", () => {
  it("shows profile content and is read-only for default", async () => {
    const onCommonChange = vi.fn();
    render(
      <QueryClientProvider client={client()}>
        <ClaudeLayeredConfigEditor
          value={'{"env":{"ANTHROPIC_BASE_URL":"https://example.com"}}'}
          onChange={vi.fn()}
          commonText='{"permissions":{"allow":["Bash(npm run:*):*"]}}'
          commonReadOnly
          onCommonChange={onCommonChange}
        />
      </QueryClientProvider>,
    );

    const editors = screen.getAllByLabelText(
      "mock-editor",
    ) as HTMLTextAreaElement[];
    const commonEditor = editors[1];
    await new Promise((r) => setTimeout(r, 300));
    expect(commonEditor.value).toContain("permissions");
    expect(commonEditor.value).not.toContain("ANTHROPIC_BASE_URL");

    fireEvent.change(commonEditor, { target: { value: "{}" } });
    expect(onCommonChange).not.toHaveBeenCalled();
  });
});
