import React from "react";
import {
  render,
  screen,
  fireEvent,
  waitFor,
  act,
} from "@testing-library/react";
import type { McpServer } from "@/types";
import McpFormModal from "@/components/mcp/McpFormModal";

const toastErrorMock = vi.hoisted(() => vi.fn());
const toastSuccessMock = vi.hoisted(() => vi.fn());
const upsertMock = vi.hoisted(() => {
  const fn = vi.fn();
  fn.mockResolvedValue(undefined);
  return fn;
});
const toggleInstanceMock = vi.hoisted(() => {
  const fn = vi.fn();
  fn.mockResolvedValue(undefined);
  return fn;
});

vi.mock("sonner", () => ({
  toast: {
    error: (...args: unknown[]) => toastErrorMock(...args),
    success: (...args: unknown[]) => toastSuccessMock(...args),
  },
}));

vi.mock("react-i18next", () => ({
  useTranslation: () => ({
    t: (key: string, params?: Record<string, unknown>) =>
      params ? `${key}:${JSON.stringify(params)}` : key,
  }),
  // 提供 initReactI18next 以兼容 i18n 初始化路径
  initReactI18next: { type: "3rdParty", init: () => {} },
}));

vi.mock("@/config/mcpPresets", () => ({
  mcpPresets: [
    {
      id: "preset-stdio",
      server: { type: "stdio", command: "preset-cmd" },
    },
  ],
  getMcpPresetWithDescription: (preset: any) => ({
    ...preset,
    description: "Preset description",
    tags: ["preset"],
  }),
}));

vi.mock("@/components/ui/button", () => ({
  Button: ({ children, onClick, type = "button", ...rest }: any) => (
    <button type={type} onClick={onClick} {...rest}>
      {children}
    </button>
  ),
}));

vi.mock("@/components/ui/input", () => ({
  Input: ({ value, onChange, ...rest }: any) => (
    <input
      value={value}
      onChange={(event) =>
        onChange?.({ target: { value: event.target.value } })
      }
      {...rest}
    />
  ),
}));

vi.mock("@/components/ui/textarea", () => ({
  Textarea: ({ value, onChange, ...rest }: any) => (
    <textarea
      value={value}
      onChange={(event) =>
        onChange?.({ target: { value: event.target.value } })
      }
      {...rest}
    />
  ),
}));

vi.mock("@/components/JsonEditor", () => ({
  default: ({ value, onChange, placeholder, ...rest }: any) => (
    <textarea
      value={value}
      placeholder={placeholder}
      onChange={(event) => onChange?.(event.target.value)}
      {...rest}
    />
  ),
}));

vi.mock("@/components/ui/checkbox", () => ({
  Checkbox: ({ id, checked, onCheckedChange, ...rest }: any) => (
    <input
      type="checkbox"
      id={id}
      checked={checked ?? false}
      onChange={(e) => onCheckedChange?.(e.target.checked)}
      {...rest}
    />
  ),
}));

vi.mock("@/components/ui/dialog", () => ({
  Dialog: ({ children }: any) => <div>{children}</div>,
  DialogContent: ({ children }: any) => <div>{children}</div>,
  DialogHeader: ({ children }: any) => <div>{children}</div>,
  DialogTitle: ({ children }: any) => <div>{children}</div>,
  DialogFooter: ({ children }: any) => <div>{children}</div>,
}));

vi.mock("@/components/mcp/McpWizardModal", () => ({
  default: ({ isOpen, onApply }: any) =>
    isOpen ? (
      <button
        type="button"
        data-testid="wizard-apply"
        onClick={() =>
          onApply(
            "wizard-id",
            JSON.stringify({ type: "stdio", command: "wizard-cmd" }),
          )
        }
      >
        wizard-apply
      </button>
    ) : null,
}));

vi.mock("@/hooks/useMcp", async () => {
  const actual =
    await vi.importActual<typeof import("@/hooks/useMcp")>("@/hooks/useMcp");
  return {
    ...actual,
    useUpsertMcpServer: () => ({
      mutateAsync: (...args: unknown[]) => upsertMock(...args),
    }),
    useToggleMcpInstance: () => ({
      mutateAsync: (...args: unknown[]) => toggleInstanceMock(...args),
    }),
  };
});

vi.mock("@/components/ConfirmDialog", () => ({
  ConfirmDialog: ({ isOpen, title, message, onConfirm, onCancel }: any) =>
    isOpen ? (
      <div data-testid="confirm-dialog">
        <p>{title}</p>
        <p>{message}</p>
        <button type="button" onClick={onConfirm}>
          confirm-dialog-ok
        </button>
        <button type="button" onClick={onCancel}>
          confirm-dialog-cancel
        </button>
      </div>
    ) : null,
}));

describe("McpFormModal", () => {
  beforeEach(() => {
    toastErrorMock.mockClear();
    toastSuccessMock.mockClear();
    upsertMock.mockClear();
    toggleInstanceMock.mockClear();
  });

  const renderForm = (
    props?: Partial<React.ComponentProps<typeof McpFormModal>>,
  ) => {
    const {
      onSave: overrideOnSave,
      onClose: overrideOnClose,
      ...rest
    } = props ?? {};
    const onSave = overrideOnSave ?? vi.fn().mockResolvedValue(undefined);
    const onClose = overrideOnClose ?? vi.fn();
    render(
      <McpFormModal
        onSave={onSave}
        onClose={onClose}
        existingIds={[]}
        defaultFormat="json"
        {...rest}
      />,
    );
    return { onSave, onClose };
  };

  it("应用预设后填充 ID 与配置内容", async () => {
    renderForm();
    await waitFor(() =>
      expect(
        screen.getByPlaceholderText("mcp.form.titlePlaceholder"),
      ).toBeInTheDocument(),
    );

    fireEvent.click(screen.getByText("preset-stdio"));

    const idInput = screen.getByPlaceholderText(
      "mcp.form.titlePlaceholder",
    ) as HTMLInputElement;
    expect(idInput.value).toBe("preset-stdio");

    const configTextarea = screen.getByPlaceholderText(
      "mcp.form.jsonPlaceholder",
    ) as HTMLTextAreaElement;
    expect(configTextarea.value).toBe(
      '{\n  "type": "stdio",\n  "command": "preset-cmd"\n}',
    );
  });

  it("提交时清洗字段并调用 upsert 与 onSave", async () => {
    const { onSave } = renderForm();

    fireEvent.change(screen.getByPlaceholderText("mcp.form.titlePlaceholder"), {
      target: { value: " my-server " },
    });
    fireEvent.change(screen.getByPlaceholderText("mcp.form.namePlaceholder"), {
      target: { value: "   Friendly " },
    });

    fireEvent.click(screen.getByText("mcp.form.additionalInfo"));

    fireEvent.change(
      screen.getByPlaceholderText("mcp.form.descriptionPlaceholder"),
      {
        target: { value: " Description " },
      },
    );
    fireEvent.change(screen.getByPlaceholderText("mcp.form.tagsPlaceholder"), {
      target: { value: " tag1 , tag2 " },
    });
    fireEvent.change(
      screen.getByPlaceholderText("mcp.form.homepagePlaceholder"),
      {
        target: { value: " https://example.com " },
      },
    );
    fireEvent.change(screen.getByPlaceholderText("mcp.form.docsPlaceholder"), {
      target: { value: " https://docs.example.com " },
    });

    fireEvent.change(screen.getByPlaceholderText("mcp.form.jsonPlaceholder"), {
      target: { value: '{"type":"stdio","command":"run"}' },
    });

    fireEvent.click(screen.getByText("common.add"));

    await waitFor(() => expect(upsertMock).toHaveBeenCalledTimes(1));
    const [entry] = upsertMock.mock.calls.at(-1) ?? [];
    expect(entry).toMatchObject({
      id: "my-server",
      name: "Friendly",
      description: "Description",
      homepage: "https://example.com",
      docs: "https://docs.example.com",
      tags: ["tag1", "tag2"],
      server: {
        type: "stdio",
        command: "run",
      },
      apps: {
        claude: true,
        codex: true,
        gemini: true,
      },
    });
    expect(onSave).toHaveBeenCalledTimes(1);
    expect(onSave).toHaveBeenCalledWith();
    expect(toastErrorMock).not.toHaveBeenCalled();
  });

  it("缺少配置命令时阻止提交并提示错误", async () => {
    renderForm();

    fireEvent.change(screen.getByPlaceholderText("mcp.form.titlePlaceholder"), {
      target: { value: "no-command" },
    });
    fireEvent.change(screen.getByPlaceholderText("mcp.form.jsonPlaceholder"), {
      target: { value: '{"type":"stdio"}' },
    });

    fireEvent.click(screen.getByText("common.add"));

    await waitFor(() => expect(toastErrorMock).toHaveBeenCalled());
    expect(upsertMock).not.toHaveBeenCalled();
    const [message] = toastErrorMock.mock.calls.at(-1) ?? [];
    expect(message).toBe("mcp.error.commandRequired");
  });

  it("支持向导生成配置并自动填充 ID", async () => {
    renderForm();
    fireEvent.click(screen.getByText("mcp.form.useWizard"));

    const applyButton = await screen.findByTestId("wizard-apply");
    await act(async () => {
      fireEvent.click(applyButton);
    });

    const idInput = screen.getByPlaceholderText(
      "mcp.form.titlePlaceholder",
    ) as HTMLInputElement;
    expect(idInput.value).toBe("wizard-id");

    const configTextarea = screen.getByPlaceholderText(
      "mcp.form.jsonPlaceholder",
    ) as HTMLTextAreaElement;
    expect(configTextarea.value).toBe(
      '{"type":"stdio","command":"wizard-cmd"}',
    );
  });

  it("TOML 模式下自动提取 ID 并成功保存", async () => {
    const { onSave } = renderForm({ defaultFormat: "toml" });

    const configTextarea = screen.getByPlaceholderText(
      "mcp.form.tomlPlaceholder",
    ) as HTMLTextAreaElement;

    const toml = `[mcp.servers.demo]
type = "stdio"
command = "run"
`;
    fireEvent.change(configTextarea, { target: { value: toml } });

    const idInput = screen.getByPlaceholderText(
      "mcp.form.titlePlaceholder",
    ) as HTMLInputElement;

    await waitFor(() => expect(idInput.value).toBe("demo"));

    fireEvent.click(screen.getByText("common.add"));

    await waitFor(() => expect(upsertMock).toHaveBeenCalledTimes(1));
    const [entry] = upsertMock.mock.calls.at(-1) ?? [];
    expect(entry.id).toBe("demo");
    expect(entry.server).toEqual({ type: "stdio", command: "run" });
    expect(onSave).toHaveBeenCalledTimes(1);
    expect(onSave).toHaveBeenCalledWith();
    expect(toastErrorMock).not.toHaveBeenCalled();
  });

  it("TOML 模式下缺少命令时展示错误提示并阻止提交", async () => {
    renderForm({ defaultFormat: "toml" });

    // 填写 ID 字段
    fireEvent.change(screen.getByPlaceholderText("mcp.form.titlePlaceholder"), {
      target: { value: "test-toml" },
    });

    const configTextarea = screen.getByPlaceholderText(
      "mcp.form.tomlPlaceholder",
    ) as HTMLTextAreaElement;

    const invalidToml = `[mcp.servers.demo]
type = "stdio"
`;
    fireEvent.change(configTextarea, { target: { value: invalidToml } });

    fireEvent.click(screen.getByText("common.add"));

    await waitFor(() =>
      expect(toastErrorMock).toHaveBeenCalledWith("mcp.error.tomlInvalid", {
        duration: 3000,
      }),
    );
    expect(upsertMock).not.toHaveBeenCalled();
  });

  it("编辑模式下保持 ID 并更新配置", async () => {
    const initialData: McpServer = {
      id: "existing",
      name: "Existing",
      enabled: true,
      description: "Old desc",
      server: { type: "stdio", command: "old" },
      apps: { claude: true, codex: false, gemini: false },
    } as McpServer;

    const { onSave } = renderForm({
      editingId: "existing",
      initialData,
    });

    const idInput = screen.getByPlaceholderText(
      "mcp.form.titlePlaceholder",
    ) as HTMLInputElement;
    expect(idInput.value).toBe("existing");
    expect(idInput).toHaveAttribute("disabled");

    const configTextarea = screen.getByPlaceholderText(
      "mcp.form.jsonPlaceholder",
    ) as HTMLTextAreaElement;
    expect(configTextarea.value).toContain('"command": "old"');

    fireEvent.change(configTextarea, {
      target: { value: '{"type":"stdio","command":"updated"}' },
    });

    fireEvent.click(screen.getByText("common.save"));

    await waitFor(() => expect(upsertMock).toHaveBeenCalledTimes(1));
    const [entry] = upsertMock.mock.calls.at(-1) ?? [];
    expect(entry.id).toBe("existing");
    expect(entry.server.command).toBe("updated");
    expect(entry.enabled).toBe(true);
    expect(entry.apps).toEqual({
      claude: true,
      codex: false,
      gemini: false,
    });
    expect(onSave).toHaveBeenCalledTimes(1);
    expect(onSave).toHaveBeenCalledWith();
  });

  it("允许未选择任何应用保存配置，并保持 apps 全 false", async () => {
    const { onSave } = renderForm();

    fireEvent.change(screen.getByPlaceholderText("mcp.form.titlePlaceholder"), {
      target: { value: "no-apps" },
    });
    fireEvent.change(screen.getByPlaceholderText("mcp.form.jsonPlaceholder"), {
      target: { value: '{"type":"stdio","command":"run"}' },
    });

    const claudeCheckbox = screen.getByLabelText(
      "mcp.unifiedPanel.apps.claude",
    ) as HTMLInputElement;
    expect(claudeCheckbox.checked).toBe(true);
    fireEvent.click(claudeCheckbox);

    const codexCheckbox = screen.getByLabelText(
      "mcp.unifiedPanel.apps.codex",
    ) as HTMLInputElement;
    expect(codexCheckbox.checked).toBe(true);
    fireEvent.click(codexCheckbox);

    const geminiCheckbox = screen.getByLabelText(
      "mcp.unifiedPanel.apps.gemini",
    ) as HTMLInputElement;
    expect(geminiCheckbox.checked).toBe(true);
    fireEvent.click(geminiCheckbox);

    fireEvent.click(screen.getByText("common.add"));

    await waitFor(() => expect(upsertMock).toHaveBeenCalledTimes(1));
    const [entry] = upsertMock.mock.calls.at(-1) ?? [];
    expect(entry.id).toBe("no-apps");
    expect(entry.apps).toEqual({
      claude: false,
      codex: false,
      gemini: false,
      opencode: false,
      openclaw: false,
      hermes: false,
      pi: false,
    });
    expect(onSave).toHaveBeenCalledTimes(1);
    expect(toastErrorMock).not.toHaveBeenCalled();
  });

  it("保存失败时展示翻译后的错误并恢复按钮", async () => {
    const failingSave = vi.fn().mockRejectedValue(new Error("保存失败"));
    renderForm({ onSave: failingSave });

    fireEvent.change(screen.getByPlaceholderText("mcp.form.titlePlaceholder"), {
      target: { value: "will-fail" },
    });
    fireEvent.change(screen.getByPlaceholderText("mcp.form.jsonPlaceholder"), {
      target: { value: '{"type":"stdio","command":"ok"}' },
    });

    fireEvent.click(screen.getByText("common.add"));

    await waitFor(() => expect(failingSave).toHaveBeenCalled());
    await waitFor(() => expect(toastErrorMock).toHaveBeenCalled());
    const [message] = toastErrorMock.mock.calls.at(-1) ?? [];
    expect(message).toBe("保存失败");

    const addButton = screen.getByText("common.add") as HTMLButtonElement;
    expect(addButton.disabled).toBe(false);
  });

  describe("官方示例一键导入（095）", () => {
    const tavilyExample = JSON.stringify(
      {
        mcpServers: {
          "tavily-remote-mcp": {
            command:
              "npx -y mcp-remote https://mcp.tavily.com/mcp/?tavilyApiKey=<your-api-key>",
            env: {},
          },
        },
      },
      null,
      2,
    );

    const twoServers = JSON.stringify({
      mcpServers: {
        tavily: { command: "npx -y tavily-mcp" },
        context7: { command: "npx", args: ["-y", "@upstash/context7-mcp"] },
      },
    });

    it("粘贴 mcpServers 官方示例：自动解包标题、拆分命令，可直接保存", async () => {
      const { onSave } = renderForm();

      fireEvent.change(
        screen.getByPlaceholderText("mcp.form.jsonPlaceholder"),
        { target: { value: tavilyExample } },
      );

      const idInput = screen.getByPlaceholderText(
        "mcp.form.titlePlaceholder",
      ) as HTMLInputElement;
      expect(idInput.value).toBe("tavily-remote-mcp");
      expect(screen.queryByTestId("confirm-dialog")).toBeNull();
      expect(screen.queryByText(/mcp\.error\./)).toBeNull();

      fireEvent.click(screen.getByText("common.add"));

      await waitFor(() => expect(upsertMock).toHaveBeenCalledTimes(1));
      const [entry] = upsertMock.mock.calls.at(-1) ?? [];
      expect(entry.id).toBe("tavily-remote-mcp");
      expect(entry.server).toEqual({
        command: "npx",
        args: [
          "-y",
          "mcp-remote",
          "https://mcp.tavily.com/mcp/?tavilyApiKey=<your-api-key>",
        ],
        env: {},
      });
      expect(onSave).toHaveBeenCalledTimes(1);
      expect(toastErrorMock).not.toHaveBeenCalled();
    });

    it("多服务器粘贴：弹确认，确认后全部导入并按表单勾选应用启用", async () => {
      const { onSave } = renderForm();

      // 取消勾选 gemini：导入应沿用表单当前勾选
      fireEvent.click(screen.getByLabelText("mcp.unifiedPanel.apps.gemini"));

      fireEvent.change(
        screen.getByPlaceholderText("mcp.form.jsonPlaceholder"),
        { target: { value: twoServers } },
      );

      expect(
        screen.getByText('mcp.smartImport.detected:{"count":2}'),
      ).toBeInTheDocument();

      fireEvent.click(screen.getByText("confirm-dialog-ok"));

      await waitFor(() => expect(upsertMock).toHaveBeenCalledTimes(2));
      const ids = upsertMock.mock.calls.map(([entry]) => entry.id);
      expect(ids).toEqual(["tavily", "context7"]);
      for (const [entry] of upsertMock.mock.calls) {
        expect(entry.apps.claude).toBe(true);
        expect(entry.apps.codex).toBe(true);
        expect(entry.apps.gemini).toBe(false);
      }
      await waitFor(() => expect(onSave).toHaveBeenCalledTimes(1));
      expect(String(toastSuccessMock.mock.calls.at(-1)?.[0])).toContain(
        "importSuccess",
      );
      expect(toastErrorMock).not.toHaveBeenCalled();
    });

    it("取消多服务器导入：配置回退为粘贴前内容且不建档", async () => {
      renderForm();
      const textarea = screen.getByPlaceholderText(
        "mcp.form.jsonPlaceholder",
      ) as HTMLTextAreaElement;

      fireEvent.change(textarea, { target: { value: '{"command":"uvx"}' } });
      fireEvent.change(textarea, { target: { value: twoServers } });

      fireEvent.click(screen.getByText("confirm-dialog-cancel"));

      expect(textarea.value).toBe('{"command":"uvx"}');
      expect(upsertMock).not.toHaveBeenCalled();
      expect(screen.queryByTestId("confirm-dialog")).toBeNull();
    });

    it("编辑模式粘贴多服务器：提示仅支持单个，不弹确认", () => {
      renderForm({
        editingId: "existing",
        initialData: {
          id: "existing",
          name: "Existing",
          server: { type: "stdio", command: "old" },
        } as never,
      });

      fireEvent.change(
        screen.getByPlaceholderText("mcp.form.jsonPlaceholder"),
        { target: { value: twoServers } },
      );

      expect(screen.queryByTestId("confirm-dialog")).toBeNull();
      expect(
        screen.getByText("mcp.smartImport.editSingleOnly"),
      ).toBeInTheDocument();
    });

    it("空 mcpServers：提示无可导入内容", () => {
      renderForm();
      fireEvent.change(
        screen.getByPlaceholderText("mcp.form.jsonPlaceholder"),
        { target: { value: '{"mcpServers": {}}' } },
      );
      expect(screen.getByText("mcp.smartImport.empty")).toBeInTheDocument();
    });

    it("多服务器含缺少 command/url 的条目：确认后一个都不导入", async () => {
      renderForm();
      const mixed = JSON.stringify({
        mcpServers: {
          good: { command: "npx -y good" },
          broken: { env: { A: "1" } },
        },
      });
      fireEvent.change(
        screen.getByPlaceholderText("mcp.form.jsonPlaceholder"),
        { target: { value: mixed } },
      );
      fireEvent.click(screen.getByText("confirm-dialog-ok"));

      await waitFor(() => expect(toastErrorMock).toHaveBeenCalled());
      expect(String(toastErrorMock.mock.calls.at(-1)?.[0])).toContain(
        "invalidSpec",
      );
      expect(upsertMock).not.toHaveBeenCalled();
    });

    it("仅含 url 的远程配置可直接保存为 http", async () => {
      const { onSave } = renderForm();
      fireEvent.change(
        screen.getByPlaceholderText("mcp.form.jsonPlaceholder"),
        {
          target: {
            value: '{"url": "https://mcp.tavily.com/mcp/?tavilyApiKey=K"}',
          },
        },
      );
      fireEvent.change(
        screen.getByPlaceholderText("mcp.form.titlePlaceholder"),
        { target: { value: "tavily-http" } },
      );

      fireEvent.click(screen.getByText("common.add"));

      await waitFor(() => expect(upsertMock).toHaveBeenCalledTimes(1));
      const [entry] = upsertMock.mock.calls.at(-1) ?? [];
      expect(entry.server).toEqual({
        type: "http",
        url: "https://mcp.tavily.com/mcp/?tavilyApiKey=K",
      });
      expect(onSave).toHaveBeenCalledTimes(1);
    });

    it("编辑磁盘行保存：被取消勾选的既有实例随保存移除（097）", async () => {
      const initialData = {
        id: "ctx",
        name: "ctx",
        server: { command: "npx", args: ["x"] },
        apps: {
          claude: true,
          codex: true,
          gemini: false,
          opencode: false,
          openclaw: false,
          hermes: false,
          pi: false,
        },
      };
      const { onSave } = renderForm({
        editingId: "ctx",
        initialData: initialData as never,
        previousInstanceApps: ["claude", "codex"],
      });

      // 取消勾选 codex，保留 claude
      fireEvent.click(screen.getByLabelText("mcp.unifiedPanel.apps.codex"));

      fireEvent.click(screen.getByText("common.save"));

      await waitFor(() => expect(upsertMock).toHaveBeenCalledTimes(1));
      await waitFor(() => expect(toggleInstanceMock).toHaveBeenCalledTimes(1));
      expect(toggleInstanceMock.mock.calls[0][0]).toMatchObject({
        app: "codex",
        name: "ctx",
        enabled: false,
      });
      expect(onSave).toHaveBeenCalledTimes(1);
    });
  });
});
