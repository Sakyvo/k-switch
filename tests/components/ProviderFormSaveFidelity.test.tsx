import { QueryClientProvider } from "@tanstack/react-query";
import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { HttpResponse, http } from "msw";
import { ProviderForm } from "@/components/providers/forms/ProviderForm";
import { createTestQueryClient } from "../utils/testQueryClient";
import { server } from "../msw/server";

const TAURI_ENDPOINT = "http://tauri.local";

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

// 忠实拆分:路由段含 model_provider 与 [model_providers.*] 表,其余归通用。
// 对 Claude / Gemini,含 ANTHROPIC_BASE_URL / GOOGLE_GEMINI_BASE_URL 的行归路由。
const faithfulSplit = http.post(
  `${TAURI_ENDPOINT}/split_provider_config_text`,
  async ({ request }) => {
    const { text } = (await request.json()) as { text: string };
    // 模拟真实后端 behavior(090): Claude 的 routing 白名单仅覆盖端点\认证，
    // ANTHROPIC_DEFAULT_* 模型映射落在通用(common)侧；所以 routingText 不含它们。
    if (
      text.includes("ANTHROPIC_BASE_URL") ||
      text.includes("ANTHROPIC_AUTH_TOKEN")
    ) {
      let parsed: Record<string, any>;
      try {
        parsed = JSON.parse(text);
      } catch {
        parsed = {};
      }
      const env = (parsed.env ?? {}) as Record<string, unknown>;
      const ROUTING = new Set([
        "ANTHROPIC_BASE_URL",
        "ANTHROPIC_AUTH_TOKEN",
        "ANTHROPIC_API_KEY",
      ]);
      const routingEnv: Record<string, unknown> = {};
      for (const [k, v] of Object.entries(env)) {
        if (ROUTING.has(k)) routingEnv[k] = v;
      }
      const routing = Object.keys(routingEnv).length ? { env: routingEnv } : {};
      return HttpResponse.json({
        routing,
        common: {},
        routingText: Object.keys(routingEnv).length
          ? JSON.stringify(routing)
          : "",
        commonText: "",
      });
    }
    if (text.includes("GOOGLE_GEMINI_BASE_URL")) {
      return HttpResponse.json({
        routing: { raw: true },
        common: {},
        routingText: text,
        commonText: "",
      });
    }
    // TOML 形态(codex):按段拆分
    const lines = text.split("\n");
    let inProviderTable = false;
    const routingLines: string[] = [];
    const commonLines: string[] = [];
    for (const line of lines) {
      if (line.trim().startsWith("[model_providers")) {
        inProviderTable = true;
        routingLines.push(line);
        continue;
      }
      if (/^\s*\[/.test(line)) {
        inProviderTable = false;
      }
      if (/^\s*model_provider\s*=/.test(line) || inProviderTable) {
        routingLines.push(line);
      } else {
        commonLines.push(line);
      }
    }
    const routingText = routingLines.join("\n");
    const commonText = commonLines.join("\n");
    return HttpResponse.json({
      routing: { raw: true },
      common: { raw: true },
      routingText,
      commonText,
    });
  },
);

const codexConfigWithRoute = `
model_provider = "custom"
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
            config: codexConfigWithRoute,
          },
        }}
      />
    </QueryClientProvider>,
  );
};

// 121:编辑器在子页内,先点开「供应商路由配置」入口行
const openRoutingSubpage = async () => {
  const entry = await screen.findByTestId("config-manage-entry");
  fireEvent.click(entry);
};

// 等待编辑器初次拆分完成(路由区出现)
const waitForEditorHydrated = async () => {
  await openRoutingSubpage();
  await waitFor(
    () =>
      expect(
        screen.getByDisplayValue(/model_provider = "custom"/),
      ).toBeTruthy(),
    { timeout: 5000 },
  );
};

describe("Codex provider save preserves the routing table", () => {
  it("keeps [model_providers.custom] with base_url when the user edits then saves", async () => {
    server.use(faithfulSplit);
    const onSubmit = vi.fn();
    renderCodexForm(onSubmit);

    // 确保编辑器的拆分已就绪,路由区展示初始路由文本
    const routingEditor = await waitForEditorHydrated();
    void routingEditor;

    // 用户修改路由区:更新 base_url(这一版在旧实现下会经 emit 静默丢失)
    const editors = screen.getAllByLabelText("mock-editor");
    const routingOnlyEdit = `model_provider = "custom"

[model_providers.custom]
base_url = "https://anyrouter.top/v2"
experimental_bearer_token = "sk-secret"
name = "custom"
wire_api = "responses"
`;
    fireEvent.change(editors[0], {
      target: { value: routingOnlyEdit },
    });

    // 触发保存
    fireEvent.click(screen.getByRole("button", { name: "保存" }));

    await waitFor(() => expect(onSubmit).toHaveBeenCalledTimes(1));

    const payload = onSubmit.mock.calls[0][0];
    const settings = JSON.parse(payload.settingsConfig);
    // 保存后 base_url 仍在路由段,未被丢弃
    expect(settings.config).toContain("https://anyrouter.top/v2");
    expect(settings.config).toContain("[model_providers.custom]");
    // 043:通用内容(approval_policy / model)不残留进路由存储
    const routingPart = settings.config.split("[")[0] ?? "";
    expect(routingPart).not.toContain("approval_policy");
  });

  it("keeps routing-only in storage when saving a provider with legacy common content", async () => {
    server.use(faithfulSplit);
    const onSubmit = vi.fn();
    renderCodexForm(onSubmit);
    await waitForEditorHydrated();

    fireEvent.click(screen.getByRole("button", { name: "保存" }));
    await waitFor(() => expect(onSubmit).toHaveBeenCalledTimes(1));

    const payload = onSubmit.mock.calls[0][0];
    const settings = JSON.parse(payload.settingsConfig);
    // 路由表保留,通用内容(approval_policy/model)被剥离出存储配置
    expect(settings.config).toContain("[model_providers.custom]");
    const routingPart = settings.config.split("[")[0] ?? "";
    expect(routingPart).not.toContain("approval_policy");
    expect(routingPart).not.toContain("model =");
  });
});

describe("Claude provider save preserves the base URL", () => {
  it("keeps env.ANTHROPIC_BASE_URL when the user edits then saves", async () => {
    server.use(faithfulSplit);
    const onSubmit = vi.fn();
    const queryClient = createTestQueryClient();
    queryClient.setQueryDefaults(["settings"], { staleTime: Infinity });
    queryClient.setQueryData(["settings"], { commonConfigConfirmed: true });
    render(
      <QueryClientProvider client={queryClient}>
        <ProviderForm
          appId="claude"
          providerId="provider-2"
          submitLabel="保存"
          onSubmit={onSubmit}
          onCancel={vi.fn()}
          initialData={{
            name: "Claude route",
            category: "custom",
            settingsConfig: {
              env: { ANTHROPIC_BASE_URL: "https://claude.example.com" },
            },
          }}
        />
      </QueryClientProvider>,
    );

    const claudeEntry = await screen.findByTestId("config-manage-entry");
    fireEvent.click(claudeEntry);
    await waitFor(
      () => expect(screen.getByDisplayValue(/ANTHROPIC_BASE_URL/)).toBeTruthy(),
      { timeout: 5000 },
    );

    const editors = screen.getAllByLabelText("mock-editor");
    fireEvent.change(editors[0], {
      target: {
        value:
          '{"env":{"ANTHROPIC_BASE_URL":"https://claude.new.example.com"}}',
      },
    });

    fireEvent.click(screen.getByRole("button", { name: "保存" }));

    // Claude 表单对缺少 API Key 的第三方供应商弹软校验确认;等待对话框出现后确认
    const confirm = await screen.findByRole("button", { name: "仍要保存" });
    fireEvent.click(confirm);

    await waitFor(() => expect(onSubmit).toHaveBeenCalledTimes(1));
    const payload = onSubmit.mock.calls[0][0];
    const settings = JSON.parse(payload.settingsConfig);
    expect(JSON.stringify(settings)).toContain(
      "https://claude.new.example.com",
    );
  });

  it("keeps the model-mapping env keys (090) even when the split drops them from routing", async () => {
    server.use(faithfulSplit);
    const onSubmit = vi.fn();
    const queryClient = createTestQueryClient();
    queryClient.setQueryDefaults(["settings"], { staleTime: Infinity });
    queryClient.setQueryData(["settings"], { commonConfigConfirmed: true });
    render(
      <QueryClientProvider client={queryClient}>
        <ProviderForm
          appId="claude"
          providerId="provider-3"
          submitLabel="保存"
          onSubmit={onSubmit}
          onCancel={vi.fn()}
          initialData={{
            name: "Claude mapping",
            category: "custom",
            settingsConfig: {
              env: {
                ANTHROPIC_BASE_URL: "https://claude.example.com",
                ANTHROPIC_AUTH_TOKEN: "fake-auth-token",
                ANTHROPIC_DEFAULT_FABLE_MODEL: "deepseek-v5-premium[1M]",
                ANTHROPIC_DEFAULT_FABLE_MODEL_NAME: "DeepSeek V5 Premium",
                ANTHROPIC_DEFAULT_OPUS_MODEL: "opus-x",
                ANTHROPIC_DEFAULT_SONNET_MODEL: "sonnet-y",
                ANTHROPIC_DEFAULT_HAIKU_MODEL: "haiku-z",
              },
            },
          }}
        />
      </QueryClientProvider>,
    );

    const claudeEntry = await screen.findByTestId("config-manage-entry");
    fireEvent.click(claudeEntry);
    await waitFor(
      () => expect(screen.getByDisplayValue(/ANTHROPIC_BASE_URL/)).toBeTruthy(),
      { timeout: 5000 },
    );

    fireEvent.click(screen.getByRole("button", { name: "保存" }));
    await waitFor(() => expect(onSubmit).toHaveBeenCalledTimes(1));

    const payload = onSubmit.mock.calls[0][0];
    const settings = JSON.parse(payload.settingsConfig);
    // 模型映射键必须原样出现在保存后的 settingsConfig 中(090 保存不丢)
    expect(settings.env.ANTHROPIC_DEFAULT_FABLE_MODEL).toBe(
      "deepseek-v5-premium[1M]",
    );
    expect(settings.env.ANTHROPIC_DEFAULT_FABLE_MODEL_NAME).toBe(
      "DeepSeek V5 Premium",
    );
    expect(settings.env.ANTHROPIC_DEFAULT_OPUS_MODEL).toBe("opus-x");
    expect(settings.env.ANTHROPIC_DEFAULT_SONNET_MODEL).toBe("sonnet-y");
    expect(settings.env.ANTHROPIC_DEFAULT_HAIKU_MODEL).toBe("haiku-z");
  });
});
