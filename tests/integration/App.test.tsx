import { Suspense, type ComponentType } from "react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import {
  act,
  render,
  screen,
  waitFor,
  fireEvent,
} from "@testing-library/react";
import { describe, it, expect, beforeEach, vi } from "vitest";
import { http, HttpResponse } from "msw";
import { providersApi } from "@/lib/api/providers";
import { promptsApi } from "@/lib/api/prompts";
import { ThemeProvider } from "@/components/theme-provider";
import {
  LAST_APP_STORAGE_KEY,
  LAST_VIEW_STORAGE_KEY,
  THEME_STORAGE_KEY,
} from "@/config/liteIdentity";
import {
  resetProviderState,
  isPromptDirty,
  getPromptSnapshot,
  setPromptSnapshot,
  setCurrentProviderId,
  setLiveProviderIds,
  setProviders,
} from "../msw/state";
import { emitTauriEvent } from "../msw/tauriMocks";
import { server } from "../msw/server";

const toastSuccessMock = vi.fn();
const toastErrorMock = vi.fn();

vi.mock("@tauri-apps/api/app", () => ({
  getVersion: () => Promise.resolve("1.0.0"),
}));

vi.mock("sonner", () => ({
  toast: {
    success: (...args: unknown[]) => toastSuccessMock(...args),
    error: (...args: unknown[]) => toastErrorMock(...args),
  },
}));

vi.mock("@/components/providers/ProviderList", () => ({
  ProviderList: ({
    providers,
    currentProviderId,
    onSwitch,
    onEdit,
    onDuplicate,
    onOpenWebsite,
    onCreate,
  }: any) => (
    <div>
      <div data-testid="provider-list">{JSON.stringify(providers)}</div>
      <div data-testid="current-provider">{currentProviderId}</div>
      <button onClick={() => onSwitch(providers[currentProviderId])}>
        switch
      </button>
      <button onClick={() => onEdit(providers[currentProviderId])}>edit</button>
      <button onClick={() => onDuplicate(providers[currentProviderId])}>
        duplicate
      </button>
      <button onClick={() => onOpenWebsite("https://example.com")}>
        open-website
      </button>
      <button onClick={() => onCreate?.()}>create</button>
    </div>
  ),
}));

vi.mock("@/components/providers/AddProviderDialog", () => ({
  AddProviderDialog: ({ open, onOpenChange, onSubmit, appId }: any) =>
    open ? (
      <div data-testid="add-provider-dialog">
        <button
          onClick={() =>
            onSubmit({
              name: `New ${appId} Provider`,
              settingsConfig: {},
              category: "custom",
              sortIndex: 99,
            })
          }
        >
          confirm-add
        </button>
        <button onClick={() => onOpenChange(false)}>close-add</button>
      </div>
    ) : null,
}));

vi.mock("@/components/providers/EditProviderDialog", () => ({
  EditProviderDialog: ({ open, provider, onSubmit, onOpenChange }: any) =>
    open ? (
      <div data-testid="edit-provider-dialog">
        <button
          onClick={() =>
            onSubmit({
              provider: {
                ...provider,
                name: `${provider.name}-edited`,
              },
              originalId: provider.id,
            })
          }
        >
          confirm-edit
        </button>
        <button onClick={() => onOpenChange(false)}>close-edit</button>
      </div>
    ) : null,
}));

vi.mock("@/components/ConfirmDialog", () => ({
  ConfirmDialog: ({ isOpen, onConfirm, onCancel }: any) =>
    isOpen ? (
      <div data-testid="confirm-dialog">
        <button onClick={() => onConfirm()}>confirm-delete</button>
        <button onClick={() => onCancel()}>cancel-delete</button>
      </div>
    ) : null,
}));

vi.mock("@/components/MarkdownEditor", () => ({
  default: ({
    value,
    onChange,
  }: {
    value: string;
    onChange: (value: string) => void;
  }) => (
    <textarea
      aria-label="global-prompt-editor"
      value={value}
      onChange={(event) => onChange(event.target.value)}
    />
  ),
}));

vi.mock("@/components/AppSwitcher", () => ({
  AppSwitcher: ({ activeApp, onSwitch }: any) => (
    <div data-testid="app-switcher">
      <span>{activeApp}</span>
      <button onClick={() => onSwitch("claude")}>switch-claude</button>
      <button onClick={() => onSwitch("claude-desktop")}>
        switch-claude-desktop
      </button>
      <button onClick={() => onSwitch("codex")}>switch-codex</button>
      <button onClick={() => onSwitch("gemini")}>switch-gemini</button>
      <button onClick={() => onSwitch("opencode")}>switch-opencode</button>
      <button onClick={() => onSwitch("openclaw")}>switch-openclaw</button>
      <button onClick={() => onSwitch("hermes")}>switch-hermes</button>
    </div>
  ),
}));

vi.mock("@/components/mcp/McpPanel", () => ({
  default: ({ open, onOpenChange }: any) =>
    open ? (
      <div data-testid="mcp-panel">
        <button onClick={() => onOpenChange(false)}>close-mcp</button>
      </div>
    ) : (
      <button onClick={() => onOpenChange(true)}>open-mcp</button>
    ),
}));

const renderApp = (AppComponent: ComponentType) => {
  const client = new QueryClient();
  return render(
    <QueryClientProvider client={client}>
      <ThemeProvider defaultTheme="system" storageKey={THEME_STORAGE_KEY}>
        <Suspense fallback={<div data-testid="loading">loading</div>}>
          <AppComponent />
        </Suspense>
      </ThemeProvider>
    </QueryClientProvider>,
  );
};

describe("App integration with MSW", () => {
  beforeEach(() => {
    resetProviderState();
    localStorage.setItem(LAST_APP_STORAGE_KEY, "claude");
    localStorage.setItem(LAST_VIEW_STORAGE_KEY, "providers");
    toastSuccessMock.mockReset();
    toastErrorMock.mockReset();
  });

  it("gates first run until official migration succeeds after a retry", async () => {
    let attempts = 0;
    server.use(
      http.post("http://tauri.local/get_official_migration_preflight", () =>
        HttpResponse.json({ status: "discoveryRequired", sources: [] }),
      ),
      http.post("http://tauri.local/get_official_migration_gate", () =>
        HttpResponse.json({
          status: "decisionRequired",
          sources: [
            {
              id: "official-source",
              format: "sqlite",
              displayPath: "C:/Users/Test/.cc-switch/cc-switch.db",
              schemaVersion: 11,
              hasUserData: true,
            },
          ],
        }),
      ),
      http.post("http://tauri.local/migrate_official_source", () => {
        attempts += 1;
        if (attempts === 1) {
          return new HttpResponse("SENTINEL_MIGRATION_SECRET", {
            status: 500,
          });
        }
        return HttpResponse.json({
          providersImported: 4,
          universalProvidersImported: 1,
          currentSelectionMismatch: true,
          needsCredentialCount: 2,
          oauthAccountsImported: 3,
          oauthReloginRequired: true,
          omittedFieldPaths: [
            "commonConfig.codex.auth",
            "skills.symbolic-link",
          ],
        });
      }),
    );

    const { default: App } = await import("@/App");
    renderApp(App);

    expect(
      await screen.findByText("migration.official.title"),
    ).toBeInTheDocument();
    fireEvent.click(
      screen.getByRole("button", {
        name: "migration.official.actionMigrate",
      }),
    );
    expect(
      await screen.findByText("migration.official.failureTitle"),
    ).toBeInTheDocument();
    expect(screen.queryByText(/SENTINEL_MIGRATION_SECRET/)).toBeNull();

    fireEvent.click(
      screen.getByRole("button", { name: "migration.official.actionRetry" }),
    );
    expect(
      await screen.findByText("migration.official.successTitle"),
    ).toBeInTheDocument();
    expect(
      screen.getByText("migration.official.selectionMismatch"),
    ).toBeInTheDocument();
    expect(
      screen.getByText("migration.official.needsCredentialWarning"),
    ).toBeInTheDocument();
    expect(
      screen.getByText("migration.official.oauthIndependenceWarning"),
    ).toBeInTheDocument();
    expect(
      screen.getByText("migration.official.oauthReloginWarning"),
    ).toBeInTheDocument();
    expect(screen.getByText("4")).toBeInTheDocument();
    expect(screen.getByText("1")).toBeInTheDocument();
    expect(screen.getByText("2")).toBeInTheDocument();
    expect(screen.getByText("3")).toBeInTheDocument();
    expect(screen.getByText("commonConfig.codex.auth")).toBeInTheDocument();
    expect(screen.getByText("skills.symbolic-link")).toBeInTheDocument();
    expect(attempts).toBe(2);
  }, 30_000);

  it("keeps first-run access blocked when migration discovery fails and retries safely", async () => {
    let gateAttempts = 0;
    server.use(
      http.post("http://tauri.local/get_official_migration_preflight", () =>
        HttpResponse.json({ status: "discoveryRequired", sources: [] }),
      ),
      http.post("http://tauri.local/get_official_migration_gate", () => {
        gateAttempts += 1;
        if (gateAttempts === 1) {
          return new HttpResponse("SENTINEL_DISCOVERY_SECRET", { status: 500 });
        }
        return HttpResponse.json({ status: "notRequired", sources: [] });
      }),
    );

    const { default: App } = await import("@/App");
    renderApp(App);

    expect(
      await screen.findByText("migration.official.probeFailureTitle"),
    ).toBeInTheDocument();
    expect(screen.queryByText(/SENTINEL_DISCOVERY_SECRET/)).toBeNull();
    expect(screen.queryByTestId("provider-list")).toBeNull();

    fireEvent.click(
      screen.getByRole("button", {
        name: "migration.official.actionRetryProbe",
      }),
    );

    await waitFor(() => expect(gateAttempts).toBe(2));
    expect(
      screen.queryByText("migration.official.probeFailureTitle"),
    ).toBeNull();
    expect(await screen.findByTestId("provider-list")).toBeInTheDocument();
  });

  it("persists an explicit fresh-start decision before restarting", async () => {
    let freshStartCalls = 0;
    server.use(
      http.post("http://tauri.local/get_official_migration_preflight", () =>
        HttpResponse.json({ status: "discoveryRequired", sources: [] }),
      ),
      http.post("http://tauri.local/get_official_migration_gate", () =>
        HttpResponse.json({
          status: "decisionRequired",
          sources: [
            {
              id: "official-source",
              format: "sqlite",
              displayPath: "C:/Users/Test/.cc-switch/cc-switch.db",
              schemaVersion: 11,
              hasUserData: true,
            },
          ],
        }),
      ),
      http.post(
        "http://tauri.local/choose_official_migration_fresh_start",
        () => {
          freshStartCalls += 1;
          return HttpResponse.json(true);
        },
      ),
    );

    const { default: App } = await import("@/App");
    renderApp(App);
    fireEvent.click(
      await screen.findByRole("button", {
        name: "migration.official.actionFreshStart",
      }),
    );
    fireEvent.click(
      screen.getByRole("button", {
        name: "migration.official.actionConfirmFresh",
      }),
    );

    expect(
      await screen.findByText("migration.official.freshSuccessTitle"),
    ).toBeInTheDocument();
    expect(freshStartCalls).toBe(1);
    fireEvent.click(
      screen.getByRole("button", {
        name: "migration.official.actionRestart",
      }),
    );
  }, 30_000);

  it("skips the migration loading dialog when local preflight is resolved", async () => {
    let discoveryCalls = 0;
    server.use(
      http.post("http://tauri.local/get_official_migration_preflight", () =>
        HttpResponse.json({ status: "completed", sources: [] }),
      ),
      http.post("http://tauri.local/get_official_migration_gate", () => {
        discoveryCalls += 1;
        return HttpResponse.json({ status: "completed", sources: [] });
      }),
    );

    const { default: App } = await import("@/App");
    renderApp(App);

    expect(
      screen.queryByText("migration.official.probeLoadingTitle"),
    ).toBeNull();
    expect(await screen.findByTestId("provider-list")).toBeInTheDocument();
    expect(discoveryCalls).toBe(0);
  });

  it("covers basic provider flows via real hooks", async () => {
    const { default: App } = await import("@/App");
    renderApp(App);

    await waitFor(() =>
      expect(screen.getByTestId("provider-list").textContent).toContain(
        "claude-1",
      ),
    );

    expect(screen.queryByText("firstRunNotice.title")).not.toBeInTheDocument();
    expect(screen.queryByText("update-badge")).not.toBeInTheDocument();
    // 103→125: 品牌文字移除,品牌区只留进入设置的图标按钮
    expect(
      screen.getAllByRole("button", { name: "common.settings" }).length,
    ).toBeGreaterThan(0);

    fireEvent.click(screen.getByText("switch-codex"));
    await waitFor(() =>
      expect(screen.getByTestId("provider-list").textContent).toContain(
        "codex-1",
      ),
    );

    fireEvent.click(screen.getByText("create"));
    expect(screen.getByTestId("add-provider-dialog")).toBeInTheDocument();
    fireEvent.click(screen.getByText("confirm-add"));
    await waitFor(() =>
      expect(screen.getByTestId("provider-list").textContent).toMatch(
        /New codex Provider/,
      ),
    );

    fireEvent.click(screen.getByText("edit"));
    expect(screen.getByTestId("edit-provider-dialog")).toBeInTheDocument();
    fireEvent.click(screen.getByText("confirm-edit"));
    await waitFor(() =>
      expect(screen.getByTestId("provider-list").textContent).toMatch(
        /-edited/,
      ),
    );

    fireEvent.click(screen.getByText("switch"));
    fireEvent.click(screen.getByText("duplicate"));
    fireEvent.click(await screen.findByText("confirm-delete"));
    await waitFor(() =>
      expect(screen.getByTestId("provider-list").textContent).toMatch(/copy/),
    );

    fireEvent.click(screen.getByText("open-website"));

    emitTauriEvent("provider-switched", {
      appType: "codex",
      providerId: "codex-2",
    });

    expect(toastErrorMock).not.toHaveBeenCalled();
    expect(toastSuccessMock).toHaveBeenCalled();
  }, 30_000);

  it("opens the compact Lite About view without upstream product actions", async () => {
    const { default: App } = await import("@/App");
    renderApp(App);

    await waitFor(() =>
      expect(screen.getByTestId("provider-list").textContent).toContain(
        "claude-1",
      ),
    );

    // 103：品牌与齿轮均为设置入口，取齿轮（title 唯一）
    fireEvent.click(screen.getAllByTitle("common.settings").at(-1)!);
    const aboutTab = await screen.findByRole("tab", { name: "common.about" });
    fireEvent.mouseDown(aboutTab, { button: 0, ctrlKey: false });
    await waitFor(() =>
      expect(aboutTab).toHaveAttribute("aria-selected", "true"),
    );

    expect(
      await screen.findByRole("heading", { name: "K Switch" }),
    ).toBeVisible();
    expect(screen.getByText("3.15.0")).toBeVisible();
    expect(screen.getByText("MIT License")).toBeVisible();
    // 107：本地路径区块已拔除；pi 模型默认填入表替代
    expect(
      screen.queryByText("settings.aboutLite.localPaths"),
    ).not.toBeInTheDocument();
    // 119：表格收进子页，主区只留入口按钮
    expect(
      await screen.findByText("settings.aboutLite.piProfilesOpen"),
    ).toBeVisible();
    expect(
      screen.queryByText("settings.officialWebsite"),
    ).not.toBeInTheDocument();
    expect(screen.queryByText("settings.releaseNotes")).not.toBeInTheDocument();
    expect(
      screen.queryByText("settings.checkForUpdates"),
    ).not.toBeInTheDocument();
  }, 30_000);

  it("requires confirmation before the header back action discards a dirty prompt", async () => {
    const { default: App } = await import("@/App");
    renderApp(App);

    await waitFor(() =>
      expect(screen.getByTestId("provider-list")).toBeInTheDocument(),
    );
    fireEvent.click(screen.getByTitle("prompts.manage"));

    const editor = await screen.findByRole("textbox", {
      name: "global-prompt-editor",
    });
    expect(editor).toHaveValue("disk prompt");
    fireEvent.change(editor, { target: { value: "dirty prompt" } });
    await waitFor(() => expect(isPromptDirty()).toBe(true));

    fireEvent.click(screen.getByRole("button", { name: "common.back" }));

    expect(editor).toBeInTheDocument();
    expect(screen.getByTestId("confirm-dialog")).toBeInTheDocument();

    fireEvent.click(screen.getByText("confirm-delete"));

    await waitFor(() => {
      expect(screen.getByTestId("provider-list")).toBeInTheDocument();
      expect(isPromptDirty()).toBe(false);
    });
  }, 30_000);

  it("falls back from a persisted prompt view for Claude Desktop", async () => {
    localStorage.setItem(LAST_APP_STORAGE_KEY, "claude-desktop");
    localStorage.setItem(LAST_VIEW_STORAGE_KEY, "prompts");
    const { default: App } = await import("@/App");
    renderApp(App);

    await waitFor(() =>
      expect(screen.getByTestId("provider-list")).toBeInTheDocument(),
    );

    expect(
      screen.queryByRole("textbox", { name: "global-prompt-editor" }),
    ).not.toBeInTheDocument();
    expect(screen.queryByTitle("prompts.manage")).not.toBeInTheDocument();
    expect(localStorage.getItem(LAST_VIEW_STORAGE_KEY)).toBe("providers");
  }, 30_000);

  it("saves, follows disk events, and confirms an app exit in the full prompt view", async () => {
    const retryExitSpy = vi
      .spyOn(promptsApi, "retryExit")
      .mockResolvedValue(undefined);
    const { default: App } = await import("@/App");
    renderApp(App);

    await waitFor(() =>
      expect(screen.getByTestId("provider-list")).toBeInTheDocument(),
    );
    fireEvent.click(screen.getByTitle("prompts.manage"));
    const editor = await screen.findByRole("textbox", {
      name: "global-prompt-editor",
    });

    fireEvent.change(editor, { target: { value: "  saved exactly\n\n" } });
    fireEvent.click(screen.getByRole("button", { name: "prompts.save" }));
    await waitFor(() => {
      expect(getPromptSnapshot("claude").content).toBe("  saved exactly\n\n");
      expect(isPromptDirty()).toBe(false);
    });

    fireEvent.change(editor, { target: { value: "unsaved local draft" } });
    setPromptSnapshot("claude", "external disk version");
    await act(async () => {
      emitTauriEvent("global-prompt-file-changed", {
        app: "claude",
        path: "/mock/.claude/CLAUDE.md",
      });
    });
    await waitFor(() => {
      expect(editor).toHaveValue("external disk version");
      expect(isPromptDirty()).toBe(false);
    });

    fireEvent.change(editor, { target: { value: "another dirty draft" } });
    await waitFor(() => expect(isPromptDirty()).toBe(true));
    await act(async () => {
      emitTauriEvent("global-prompt-exit-requested", { reason: "app" });
    });
    expect(await screen.findByTestId("confirm-dialog")).toBeInTheDocument();
    fireEvent.click(screen.getByText("confirm-delete"));

    await waitFor(() => {
      expect(retryExitSpy).toHaveBeenCalledWith("app");
      expect(isPromptDirty()).toBe(false);
    });
    retryExitSpy.mockRestore();
  }, 30_000);

  it("opens the global prompt file for every other supported app", async () => {
    const { default: App } = await import("@/App");
    renderApp(App);
    await waitFor(() =>
      expect(screen.getByTestId("provider-list")).toBeInTheDocument(),
    );

    const cases = [
      ["codex", "/mock/.codex/AGENTS.md"],
      ["gemini", "/mock/.gemini/GEMINI.md"],
      ["opencode", "/mock/.config/opencode/AGENTS.md"],
      ["openclaw", "/mock/.openclaw/AGENTS.md"],
      ["hermes", "/mock/.hermes/AGENTS.md"],
    ] as const;

    for (const [app, path] of cases) {
      fireEvent.click(screen.getByText(`switch-${app}`));
      await waitFor(() =>
        expect(screen.getByTestId("app-switcher").textContent).toContain(app),
      );
      fireEvent.click(screen.getByTitle("prompts.manage"));
      expect(await screen.findByText(path)).toBeInTheDocument();
      fireEvent.click(screen.getByRole("button", { name: "common.back" }));
      await waitFor(() =>
        expect(screen.getByTestId("provider-list")).toBeInTheDocument(),
      );
    }
  }, 30_000);

  it("guards Escape and settings shortcuts while a prompt draft is dirty", async () => {
    const { default: App } = await import("@/App");
    renderApp(App);
    await waitFor(() =>
      expect(screen.getByTestId("provider-list")).toBeInTheDocument(),
    );
    fireEvent.click(screen.getByTitle("prompts.manage"));
    const editor = await screen.findByRole("textbox", {
      name: "global-prompt-editor",
    });
    fireEvent.change(editor, { target: { value: "shortcut draft" } });

    fireEvent.keyDown(editor, { key: "Escape" });
    expect(screen.getByTestId("confirm-dialog")).toBeInTheDocument();
    fireEvent.click(screen.getByText("cancel-delete"));
    expect(editor).toHaveValue("shortcut draft");

    fireEvent.keyDown(window, { key: ",", ctrlKey: true });
    expect(screen.getByTestId("confirm-dialog")).toBeInTheDocument();
    fireEvent.click(screen.getByText("confirm-delete"));

    expect(
      await screen.findByRole("heading", { name: "settings.title" }),
    ).toBeInTheDocument();
  }, 30_000);

  it("shows toast when auto sync fails in background", async () => {
    const { default: App } = await import("@/App");
    renderApp(App);

    await waitFor(() =>
      expect(screen.getByTestId("provider-list").textContent).toContain(
        "claude-1",
      ),
    );

    emitTauriEvent("webdav-sync-status-updated", {
      source: "auto",
      status: "error",
      error: "network timeout",
    });

    await waitFor(() => {
      expect(toastErrorMock).toHaveBeenCalled();
    });
  });

  it("duplicates a provider without reinitializing its common-config profile", async () => {
    setProviders("claude", {
      profiled: {
        id: "profiled",
        name: "Profiled",
        settingsConfig: {
          env: {
            ANTHROPIC_AUTH_TOKEN: "synthetic-duplicate-key",
            ANTHROPIC_BASE_URL: "https://duplicate.invalid",
          },
        },
        category: "custom",
        sortIndex: 0,
        createdAt: Date.now(),
        meta: { commonConfigProfileId: "claude-default" },
      },
    });
    setCurrentProviderId("claude", "profiled");

    const { default: App } = await import("@/App");
    renderApp(App);

    await waitFor(() =>
      expect(screen.getByTestId("provider-list").textContent).toContain(
        "Profiled",
      ),
    );
    fireEvent.click(screen.getByText("duplicate"));
    fireEvent.click(await screen.findByText("confirm-delete"));

    await waitFor(() => {
      const providers = JSON.parse(
        screen.getByTestId("provider-list").textContent ?? "{}",
      ) as Record<string, { name: string; meta?: Record<string, unknown> }>;
      const duplicate = Object.values(providers).find(
        (provider) => provider.name === "Profiled copy",
      );
      expect(duplicate?.meta?.commonConfigProfileId).toBe("claude-default");
    });
  }, 30_000);

  it("duplicates openclaw providers with a generated key that avoids live-only ids", async () => {
    setProviders("openclaw", {
      deepseek: {
        id: "deepseek",
        name: "DeepSeek",
        settingsConfig: {
          baseUrl: "https://api.deepseek.com",
          apiKey: "test-key",
          api: "openai-completions",
          models: [],
        },
        category: "custom",
        sortIndex: 0,
        createdAt: Date.now(),
      },
    });
    setCurrentProviderId("openclaw", "deepseek");
    setLiveProviderIds("openclaw", ["deepseek-copy"]);

    const { default: App } = await import("@/App");
    renderApp(App);

    fireEvent.click(await screen.findByText("switch-openclaw"));

    await waitFor(() =>
      expect(screen.getByTestId("provider-list").textContent).toContain(
        "deepseek",
      ),
    );

    fireEvent.click(screen.getByText("duplicate"));
    fireEvent.click(await screen.findByText("confirm-delete"));

    await waitFor(() => {
      const providerList = screen.getByTestId("provider-list").textContent;
      expect(providerList).toContain("deepseek-copy-2");
      expect(providerList).toContain("DeepSeek copy");
    });

    expect(toastErrorMock).not.toHaveBeenCalledWith(
      expect.stringContaining("Provider key is required for openclaw"),
    );
  }, 30_000);

  it("shows toast when duplicate cannot load live provider ids", async () => {
    setProviders("openclaw", {
      deepseek: {
        id: "deepseek",
        name: "DeepSeek",
        settingsConfig: {
          baseUrl: "https://api.deepseek.com",
          apiKey: "test-key",
          api: "openai-completions",
          models: [],
        },
        category: "custom",
        sortIndex: 0,
        createdAt: Date.now(),
      },
    });
    setCurrentProviderId("openclaw", "deepseek");

    const liveIdsSpy = vi
      .spyOn(providersApi, "getOpenClawLiveProviderIds")
      .mockRejectedValueOnce(new Error("broken config"));

    const { default: App } = await import("@/App");
    renderApp(App);

    fireEvent.click(await screen.findByText("switch-openclaw"));

    await waitFor(() =>
      expect(screen.getByTestId("provider-list").textContent).toContain(
        "deepseek",
      ),
    );

    fireEvent.click(screen.getByText("duplicate"));
    fireEvent.click(await screen.findByText("confirm-delete"));

    await waitFor(() => {
      expect(toastErrorMock).toHaveBeenCalledWith(
        expect.stringContaining("读取配置中的供应商标识失败"),
      );
    });

    expect(screen.getByTestId("provider-list").textContent).not.toContain(
      "deepseek-copy",
    );

    liveIdsSpy.mockRestore();
  }, 30_000);
});
