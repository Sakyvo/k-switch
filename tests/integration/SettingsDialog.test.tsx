import React, { Suspense } from "react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import {
  render,
  screen,
  waitFor,
  fireEvent,
  within,
} from "@testing-library/react";
import { describe, it, expect, vi, beforeEach, afterEach } from "vitest";
import { act } from "react";
import { http, HttpResponse } from "msw";
import {
  SettingsPage,
  type SettingsPageHandle,
} from "@/components/settings/SettingsPage";
import {
  resetProviderState,
  getSettings,
  getStreamCheckConfigState,
} from "../msw/state";
import { server } from "../msw/server";

const toastSuccessMock = vi.fn();
const toastErrorMock = vi.fn();

vi.mock("sonner", () => ({
  toast: {
    success: (...args: unknown[]) => toastSuccessMock(...args),
    error: (...args: unknown[]) => toastErrorMock(...args),
  },
}));

vi.mock("@/components/ui/dialog", () => ({
  Dialog: ({ open, children }: any) =>
    open ? <div data-testid="dialog-root">{children}</div> : null,
  DialogContent: ({ children }: any) => <div>{children}</div>,
  DialogHeader: ({ children }: any) => <div>{children}</div>,
  DialogFooter: ({ children }: any) => <div>{children}</div>,
  DialogTitle: ({ children }: any) => <h2>{children}</h2>,
  DialogDescription: ({ children }: any) => <div>{children}</div>,
}));

const TabsContext = React.createContext<{
  value: string;
  onValueChange?: (value: string) => void;
}>({
  value: "general",
});

vi.mock("@/components/ui/tabs", () => {
  return {
    Tabs: ({ value, onValueChange, children }: any) => (
      <TabsContext.Provider value={{ value, onValueChange }}>
        {children}
      </TabsContext.Provider>
    ),
    TabsList: ({ children }: any) => <div>{children}</div>,
    TabsTrigger: ({ value, children }: any) => {
      const ctx = React.useContext(TabsContext);
      return (
        <button type="button" onClick={() => ctx.onValueChange?.(value)}>
          {children}
        </button>
      );
    },
    TabsContent: ({ value, children }: any) => {
      const ctx = React.useContext(TabsContext);
      return ctx.value === value ? (
        <div data-testid={`tab-${value}`}>{children}</div>
      ) : null;
    },
  };
});

vi.mock("@/components/settings/LanguageSettings", () => ({
  LanguageSettings: ({ value, onChange }: any) => (
    <div>
      <span>language:{value}</span>
      <button onClick={() => onChange("en")}>change-language</button>
    </div>
  ),
}));

vi.mock("@/components/settings/ThemeSettings", () => ({
  ThemeSettings: () => <div data-testid="theme-settings">theme</div>,
}));

vi.mock("@/components/settings/WindowSettings", () => ({
  WindowSettings: ({ onChange }: any) => (
    <button onClick={() => onChange({ minimizeToTrayOnClose: false })}>
      window-settings
    </button>
  ),
}));

vi.mock("@/components/settings/DirectorySettings", async () => {
  const actual = await vi.importActual<
    typeof import("@/components/settings/DirectorySettings")
  >("@/components/settings/DirectorySettings");
  return actual;
});

vi.mock("@/components/settings/ImportExportSection", () => ({
  ImportExportSection: ({
    status,
    selectedFile,
    errorMessage,
    isImporting,
    onSelectFile,
    onImport,
    onExport,
    onClear,
  }: any) => (
    <div>
      <div data-testid="import-status">{status}</div>
      <div data-testid="selected-file">{selectedFile || "none"}</div>
      <button onClick={onSelectFile}>settings.selectConfigFile</button>
      <button onClick={onImport} disabled={!selectedFile || isImporting}>
        {isImporting ? "settings.importing" : "settings.import"}
      </button>
      <button onClick={onExport}>settings.exportConfig</button>
      <button onClick={onClear}>common.clear</button>
      {errorMessage ? <span>{errorMessage}</span> : null}
    </div>
  ),
}));

vi.mock("@/components/settings/AboutSection", () => ({
  AboutSection: ({ dataDir }: any) => <div>about:{String(dataDir)}</div>,
}));

const renderDialog = (
  props?: Partial<React.ComponentProps<typeof SettingsPage>>,
) => {
  const client = new QueryClient();
  return render(
    <QueryClientProvider client={client}>
      <Suspense fallback={<div data-testid="loading">loading</div>}>
        <SettingsPage open onOpenChange={() => {}} {...props} />
      </Suspense>
    </QueryClientProvider>,
  );
};

beforeEach(() => {
  resetProviderState();
  toastSuccessMock.mockReset();
  toastErrorMock.mockReset();
});

afterEach(() => {
  vi.useRealTimers();
});

describe("SettingsPage integration", () => {
  it("loads default settings from MSW", async () => {
    renderDialog();

    await waitFor(() =>
      expect(screen.getByText("language:zh")).toBeInTheDocument(),
    );
    fireEvent.click(screen.getByText("settings.tabAdvanced"));
    fireEvent.click(screen.getByText("settings.advanced.configDir.title"));
    const appInput = await screen.findByDisplayValue("/home/mock/.k-switch");
    expect((appInput as HTMLInputElement).readOnly).toBe(true);
  });

  it("imports configuration and triggers success callback", async () => {
    const onImportSuccess = vi.fn();
    renderDialog({ onImportSuccess });

    await waitFor(() =>
      expect(screen.getByText("language:zh")).toBeInTheDocument(),
    );

    fireEvent.click(screen.getByText("settings.tabAdvanced"));
    fireEvent.click(screen.getByText("settings.advanced.data.title"));
    fireEvent.click(screen.getByText("settings.selectConfigFile"));
    await waitFor(() =>
      expect(screen.getByTestId("selected-file").textContent).toContain(
        "/mock/import-settings.json",
      ),
    );

    fireEvent.click(screen.getByText("settings.import"));
    await waitFor(() => expect(toastSuccessMock).toHaveBeenCalled());
    await waitFor(() => expect(onImportSuccess).toHaveBeenCalled(), {
      timeout: 4000,
    });
    expect(getSettings().language).toBe("en");
  });

  it("saves settings and handles restart prompt", async () => {
    renderDialog();

    await waitFor(() =>
      expect(screen.getByText("language:zh")).toBeInTheDocument(),
    );

    fireEvent.click(screen.getByText("settings.tabAdvanced"));
    fireEvent.click(screen.getByText("settings.advanced.configDir.title"));
    const appInput = await screen.findByDisplayValue("/home/mock/.k-switch");
    expect((appInput as HTMLInputElement).readOnly).toBe(true);
    fireEvent.click(screen.getByText("common.save"));

    await waitFor(() => expect(toastSuccessMock).toHaveBeenCalled());
    // 数据目录跟随程序位置:不再有重启提示
    expect(
      screen.queryByText("settings.restartRequired"),
    ).not.toBeInTheDocument();
  });

  it("advanced 目录页只读且行内仅 folder/copy（106）", async () => {
    renderDialog();

    await waitFor(() =>
      expect(screen.getByText("language:zh")).toBeInTheDocument(),
    );

    fireEvent.click(screen.getByText("settings.tabAdvanced"));
    fireEvent.click(screen.getByText("settings.advanced.configDir.title"));

    // 浏览/重置入口已拔除
    expect(
      screen.queryByTitle("settings.browseDirectory"),
    ).not.toBeInTheDocument();
    expect(
      screen.queryByTitle("settings.resetDefault"),
    ).not.toBeInTheDocument();

    const appInput = await screen.findByDisplayValue("/home/mock/.k-switch");
    expect((appInput as HTMLInputElement).readOnly).toBe(true);

    // 每行恰好两个按钮：打开 + 复制
    const row = appInput.parentElement!;
    const buttons = within(row as HTMLElement).getAllByRole("button");
    expect(buttons.length).toBe(2);
  });

  it("notifies when export fails", async () => {
    renderDialog();

    await waitFor(() =>
      expect(screen.getByText("language:zh")).toBeInTheDocument(),
    );
    fireEvent.click(screen.getByText("settings.tabAdvanced"));
    fireEvent.click(screen.getByText("settings.advanced.data.title"));

    server.use(
      http.post("http://tauri.local/save_file_dialog", () =>
        HttpResponse.json(null),
      ),
    );
    fireEvent.click(screen.getByText("settings.exportConfig"));

    await waitFor(() => expect(toastErrorMock).toHaveBeenCalled());
    const cancelMessage = toastErrorMock.mock.calls.at(-1)?.[0] as string;
    expect(cancelMessage).toMatch(
      /settings\.selectFileFailed|请选择.*保存路径/,
    );

    toastErrorMock.mockClear();

    server.use(
      http.post("http://tauri.local/save_file_dialog", () =>
        HttpResponse.json("/mock/export-settings.json"),
      ),
      http.post("http://tauri.local/export_config_to_file", () =>
        HttpResponse.json({ success: false, message: "disk-full" }),
      ),
    );

    fireEvent.click(screen.getByText("settings.exportConfig"));

    await waitFor(() => expect(toastErrorMock).toHaveBeenCalled());
    const exportMessage = toastErrorMock.mock.calls.at(-1)?.[0] as string;
    expect(exportMessage).toContain("disk-full");
    expect(toastSuccessMock).not.toHaveBeenCalled();
  });
});

describe("SettingsPage model test configuration draft", () => {
  const openModelTest = async () => {
    renderDialog();
    await waitFor(() =>
      expect(screen.getByText("language:zh")).toBeInTheDocument(),
    );
    fireEvent.click(screen.getByText("settings.tabAdvanced"));
    fireEvent.click(screen.getByText("settings.advanced.modelTest.title"));
    return await screen.findByLabelText("streamCheck.codexModel");
  };

  it("keeps edits in the page draft and exposes no inline save button", async () => {
    const input = await openModelTest();

    fireEvent.change(input, { target: { value: "draft-model" } });

    expect(screen.getAllByText("common.save")).toHaveLength(1);

    fireEvent.click(screen.getByText("settings.tabGeneral"));
    fireEvent.click(screen.getByText("settings.tabAdvanced"));
    fireEvent.click(screen.getByText("settings.advanced.modelTest.title"));

    expect(await screen.findByLabelText("streamCheck.codexModel")).toHaveValue(
      "draft-model",
    );
  });
});

describe("SettingsPage model test configuration save and exit", () => {
  const openAdvanced = async (
    props?: Partial<React.ComponentProps<typeof SettingsPage>>,
  ) => {
    renderDialog(props);
    await waitFor(() =>
      expect(screen.getByText("language:zh")).toBeInTheDocument(),
    );
    fireEvent.click(screen.getByText("settings.tabAdvanced"));
    fireEvent.click(screen.getByText("settings.advanced.modelTest.title"));
    return await screen.findByLabelText("streamCheck.codexModel");
  };

  it("submits the model test draft with the page-level save", async () => {
    const input = await openAdvanced();

    fireEvent.change(input, { target: { value: "saved-model" } });
    fireEvent.click(screen.getByText("common.save"));

    await waitFor(() =>
      expect(getStreamCheckConfigState().codexModel).toBe("saved-model"),
    );
  });

  it("prompts before leaving with an unsaved model test draft", async () => {
    const ref = React.createRef<SettingsPageHandle>();
    const input = await openAdvanced({ ref } as never);

    fireEvent.change(input, { target: { value: "abandoned-model" } });

    const proceed = vi.fn();
    act(() => ref.current?.requestClose(proceed));

    expect(proceed).not.toHaveBeenCalled();
    expect(screen.getByText("放弃未保存的模型测试配置？")).toBeInTheDocument();

    fireEvent.click(screen.getByText("放弃修改"));

    expect(proceed).toHaveBeenCalledTimes(1);
    expect(getStreamCheckConfigState().codexModel).toBe("gpt-6-astra@low");
  });

  it("leaves immediately when the model test draft is clean", async () => {
    const ref = React.createRef<SettingsPageHandle>();
    await openAdvanced({ ref } as never);

    const proceed = vi.fn();
    act(() => ref.current?.requestClose(proceed));

    expect(proceed).toHaveBeenCalledTimes(1);
  });
});

describe("SettingsPage model test configuration failure paths", () => {
  const openAdvanced = async (
    props?: Partial<React.ComponentProps<typeof SettingsPage>>,
  ) => {
    renderDialog(props);
    await waitFor(() =>
      expect(screen.getByText("language:zh")).toBeInTheDocument(),
    );
    fireEvent.click(screen.getByText("settings.tabAdvanced"));
    fireEvent.click(screen.getByText("settings.advanced.modelTest.title"));
    return await screen.findByLabelText("streamCheck.codexModel");
  };

  it("keeps the page and the draft when the model test save fails", async () => {
    server.use(
      http.post("http://tauri.local/save_stream_check_config", () =>
        HttpResponse.text("disk-full", { status: 500 }),
      ),
    );
    const onOpenChange = vi.fn();
    const input = await openAdvanced({ onOpenChange });

    fireEvent.change(input, { target: { value: "unsaved-model" } });
    fireEvent.click(screen.getByText("common.save"));

    await waitFor(() => expect(toastErrorMock).toHaveBeenCalled());
    expect(onOpenChange).not.toHaveBeenCalled();
    expect(screen.getByLabelText("streamCheck.codexModel")).toHaveValue(
      "unsaved-model",
    );
  });

  it("stays on the page when the discard prompt is cancelled", async () => {
    const ref = React.createRef<SettingsPageHandle>();
    const input = await openAdvanced({ ref } as never);

    fireEvent.change(input, { target: { value: "kept-model" } });

    const proceed = vi.fn();
    act(() => ref.current?.requestClose(proceed));
    fireEvent.click(screen.getByText("common.cancel"));

    expect(proceed).not.toHaveBeenCalled();
    expect(screen.getByLabelText("streamCheck.codexModel")).toHaveValue(
      "kept-model",
    );
  });
});
