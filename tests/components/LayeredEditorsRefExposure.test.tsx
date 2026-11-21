import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";
import { createRef, type RefObject } from "react";
import { HttpResponse, http } from "msw";
import CodexConfigEditor, {
  type CodexEditorHandle,
} from "@/components/providers/forms/CodexConfigEditor";
import {
  ClaudeLayeredConfigEditor,
  type ClaudeEditorHandle,
} from "@/components/providers/forms/ClaudeLayeredConfigEditor";
import GeminiConfigEditor, {
  type GeminiEditorHandle,
} from "@/components/providers/forms/GeminiConfigEditor";
import { server } from "../msw/server";

const TAURI_ENDPOINT = "http://tauri.local";

// 用 textarea 替换 CodeMirror,便于在 jsdom 中驱动输入(与既有 LayeredEditors 测试同一模式)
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

const withClient = (ui: React.ReactElement) => {
  const client = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  });
  return render(
    <QueryClientProvider client={client}>{ui}</QueryClientProvider>,
  );
};

// 忠实(无损)的分层拆分:整段视为路由,保留用户文本,
// 使断言能观察到编辑器拆分的真实结果,而不是默认 handler 的固定搭档。
const faithfulSplitHandler = http.post(
  `${TAURI_ENDPOINT}/split_provider_config_text`,
  async ({ request }) => {
    const { text } = (await request.json()) as { text: string };
    return HttpResponse.json({
      routing: { raw: true },
      common: {},
      routingText: text,
      commonText: "",
    });
  },
);

/** 等待第一次拆分完成:ref 能读到初始路由文本,说明 split 已就绪 */
const waitForHydrated = async <T extends { routingText: string }>(
  ref: RefObject<T>,
  initialRouting: string,
) => {
  await vi.waitFor(() => expect(ref.current?.routingText).toBe(initialRouting));
};

describe("layered editors expose the live split via ref", () => {
  it("Codex editor exposes routing text the user is editing", async () => {
    server.use(faithfulSplitHandler);
    const ref = createRef<CodexEditorHandle>();
    withClient(
      <CodexConfigEditor
        ref={ref}
        authValue={"{}"}
        configValue={'model_provider = "custom"\n'}
        commonText=""
        onAuthChange={vi.fn()}
        onRoutingChange={vi.fn()}
        authError=""
        configError=""
      />,
    );

    await waitForHydrated(
      ref as RefObject<CodexEditorHandle>,
      'model_provider = "custom"\n',
    );

    const editors = screen.getAllByLabelText("mock-editor");
    fireEvent.change(editors[0], {
      target: {
        value:
          '\n[model_providers.custom]\nbase_url = "https://new.example.com/v1"\n',
      },
    });

    const handle = ref as RefObject<CodexEditorHandle>;
    await vi.waitFor(() =>
      expect(handle.current?.routingText).toContain(
        'base_url = "https://new.example.com/v1"',
      ),
    );
  });

  it("Claude editor exposes routing text the user is editing", async () => {
    server.use(faithfulSplitHandler);
    const ref = createRef<ClaudeEditorHandle>();
    withClient(
      <ClaudeLayeredConfigEditor
        ref={ref}
        value={"{}"}
        onChange={vi.fn()}
        commonText=""
      />,
    );

    const initial = "{}";
    await waitForHydrated(ref as RefObject<ClaudeEditorHandle>, initial);

    const editors = screen.getAllByLabelText("mock-editor");
    fireEvent.change(editors[0], {
      target: {
        value: '{"env":{"ANTHROPIC_BASE_URL":"https://new.example.com"}}',
      },
    });

    const handle = ref as RefObject<ClaudeEditorHandle>;
    await vi.waitFor(() =>
      expect(handle.current?.routingText).toContain("https://new.example.com"),
    );
  });

  it("Gemini editor exposes routing text the user is editing", async () => {
    server.use(faithfulSplitHandler);
    const ref = createRef<GeminiEditorHandle>();
    withClient(
      <GeminiConfigEditor
        ref={ref}
        envValue={"{}"}
        configValue="{}"
        commonText=""
        onEnvChange={vi.fn()}
        onConfigChange={vi.fn()}
        envError=""
        configError=""
      />,
    );

    await waitForHydrated(ref as RefObject<GeminiEditorHandle>, "{}");

    const editors = screen.getAllByLabelText("mock-editor");
    fireEvent.change(editors[0], {
      target: {
        value: '{"env":{"GOOGLE_GEMINI_BASE_URL":"https://new.example.com"}}',
      },
    });

    const handle = ref as RefObject<GeminiEditorHandle>;
    await vi.waitFor(() =>
      expect(handle.current?.routingText).toContain("https://new.example.com"),
    );
  });

  it("routingCache is null before the initial split settles", () => {
    const ref = createRef<CodexEditorHandle>();
    withClient(
      <CodexConfigEditor
        ref={ref}
        authValue={"{}"}
        configValue=""
        commonText=""
        onAuthChange={vi.fn()}
        onRoutingChange={vi.fn()}
        authError=""
        configError=""
      />,
    );
    const handle = ref as RefObject<CodexEditorHandle>;
    expect(handle.current?.routingText).toBe("");
    expect(handle.current?.routingCache).toBeNull();
  });
});
