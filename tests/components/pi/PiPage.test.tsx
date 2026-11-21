import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import {
  act,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { createRef } from "react";
import type { PiPageHandle } from "@/components/pi/PiPage";

import PiPage from "@/components/pi/PiPage";
import { piApi } from "@/lib/api/pi";
import { settingsApi } from "@/lib/api/settings";

vi.mock("@/lib/api/pi", () => ({
  piApi: {
    getSnapshot: vi.fn(),
    getRawText: vi.fn(),
    saveRawText: vi.fn(),
    saveProvider: vi.fn(),
    reorderProviders: vi.fn(),
    watch: vi.fn(),
    unwatch: vi.fn(),
    onModelsChanged: vi.fn(),
  },
  piHeaderTemplatesApi: {
    list: vi.fn().mockResolvedValue({ templates: [] }),
    upsert: vi.fn(),
    remove: vi.fn(),
    parsePaste: vi.fn(),
    validate: vi.fn(),
  },
}));

vi.mock("@/lib/api/settings", () => ({
  settingsApi: {
    pickDirectory: vi.fn(),
    openExternal: vi.fn(),
  },
}));

const mockedPi = vi.mocked(piApi, true);
const mockedSettings = vi.mocked(settingsApi, true);

const loadedSnapshot = {
  path: "C:\\Users\\tester\\.pi\\agent\\models.json",
  state: "loaded" as const,
  providers: [
    {
      key: "胖猫商店",
      config: {
        api: "openai-completions",
        apiKey: "sk-1",
        baseUrl: "https://a.example/v1",
        models: [{ id: "m1" }],
      },
      builtinInheritance: false,
      modelsCount: 1,
    },
    {
      key: "anthropic",
      config: { baseUrl: "https://proxy.example" },
      builtinInheritance: true,
      modelsCount: 0,
    },
  ],
};

const renderPage = (ref?: React.Ref<PiPageHandle>) => {
  const client = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  });
  return render(
    <QueryClientProvider client={client}>
      <PiPage ref={ref} />
    </QueryClientProvider>,
  );
};

describe("PiPage", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    mockedPi.watch.mockResolvedValue({ watchId: 1, snapshot: loadedSnapshot });
    mockedPi.unwatch.mockResolvedValue();
    mockedPi.onModelsChanged.mockResolvedValue(() => {});
  });

  it("does not multiply App-level page padding; aligns top spacing with the main card list", async () => {
    mockedPi.getSnapshot.mockResolvedValue(loadedSnapshot);

    const { container } = renderPage();

    await waitFor(() => {
      expect(screen.getByText("胖猫商店")).toBeInTheDocument();
    });
    // PiPage 自身不再叠加 px-6（水平留白由 App 层唯一负责）
    const rootWithPx6 = container.querySelector(".px-6");
    expect(rootWithPx6).toBeNull();
    // 首卡与标题栏的垂直间距与主卡一致（ProviderList 的 mt-4）
    const fat = screen.getByText("胖猫商店").closest("[data-slot] , div")!;
    let node: HTMLElement | null = fat as HTMLElement;
    let sawMt4 = false;
    while (node && node !== container) {
      if (node.classList.contains("mt-4")) {
        sawMt4 = true;
        break;
      }
      node = node.parentElement;
    }
    expect(sawMt4).toBe(true);
  });

  it("renders providers in file order with the builtin-inheritance badge", async () => {
    mockedPi.getSnapshot.mockResolvedValue(loadedSnapshot);

    renderPage();

    await waitFor(() => {
      expect(screen.getByText("胖猫商店")).toBeInTheDocument();
    });
    expect(screen.getByText("anthropic")).toBeInTheDocument();
    // 键序：胖猫 在 anthropic 之前
    const fat = screen.getByText("胖猫商店");
    const official = screen.getByText("anthropic");
    expect(
      fat.compareDocumentPosition(official) & Node.DOCUMENT_POSITION_FOLLOWING,
    ).toBeTruthy();
    // 内置继承徽章恰好一个
    expect(screen.getAllByText("pi.builtinInheritanceBadge")).toHaveLength(1);
    // 无启用开关、无"当前"标记
    expect(screen.queryByRole("switch")).not.toBeInTheDocument();
  });

  it("shows the missing-file hint when the mother config does not exist", async () => {
    mockedPi.getSnapshot.mockResolvedValue({
      path: "C:\\Users\\tester\\.pi\\agent\\models.json",
      state: "missing",
      providers: [],
    });

    renderPage();

    await waitFor(() => {
      expect(screen.getByText("pi.missingFileHint")).toBeInTheDocument();
    });
  });

  it("enters repair mode on a broken file and saves fixed JSON", async () => {
    mockedPi.getSnapshot.mockResolvedValue({
      path: "C:\\Users\\tester\\.pi\\agent\\models.json",
      state: "broken",
      providers: [],
      broken: { message: "bad json", line: 3, column: 5 },
    });
    mockedPi.getRawText.mockResolvedValue({
      path: "C:\\Users\\tester\\.pi\\agent\\models.json",
      content: "{not json",
      exists: true,
    });
    mockedPi.saveRawText.mockResolvedValue(loadedSnapshot);

    renderPage();

    await waitFor(() => {
      expect(screen.getByText("pi.brokenTitle")).toBeInTheDocument();
    });
    // 错误定位（i18n 在单测中返回键名；该行与消息拼接为多个文本节点）
    const matches = screen.getAllByText(
      (_, el) => el?.textContent?.includes("pi.brokenLocation") ?? false,
    );
    expect(matches.length).toBeGreaterThan(0);

    fireEvent.click(screen.getByText("pi.enterRepairMode"));
    await waitFor(() => {
      expect(mockedPi.getRawText).toHaveBeenCalled();
    });

    fireEvent.click(screen.getByText("pi.saveRepair"));
    await waitFor(() => {
      expect(mockedPi.saveRawText).toHaveBeenCalledWith("{not json");
    });
  });

  it("duplicate asks for confirmation first and copies to disk on confirm (096)", async () => {
    // 已存在「胖猫商店 copy」→ 新键自动升级为「胖猫商店 copy-2」
    mockedPi.getSnapshot.mockResolvedValue({
      ...loadedSnapshot,
      providers: [
        ...loadedSnapshot.providers,
        {
          key: "胖猫商店 copy",
          config: { baseUrl: "https://c.example" },
          builtinInheritance: false,
          modelsCount: 0,
        },
      ],
    });

    renderPage();

    await waitFor(() => {
      expect(screen.getByText("胖猫商店")).toBeInTheDocument();
    });

    await fireEvent.click(screen.getAllByTitle("common.duplicate")[0]);

    // 弹出确认,且表单未开
    await waitFor(() => {
      expect(screen.getByText("provider.confirmDuplicate")).toBeInTheDocument();
    });
    expect(document.getElementById("pi-key")).toBeNull();

    // 取消:不写盘
    await fireEvent.click(
      screen.getByRole("button", { name: "common.cancel" }),
    );
    expect(mockedPi.saveProvider).not.toHaveBeenCalled();

    // 再次点复制并确认
    await fireEvent.click(screen.getAllByTitle("common.duplicate")[0]);
    await waitFor(() => {
      expect(screen.getByText("provider.confirmDuplicate")).toBeInTheDocument();
    });
    await fireEvent.click(
      screen.getByRole("button", { name: "common.confirm" }),
    );

    await waitFor(() => {
      expect(mockedPi.saveProvider).toHaveBeenCalledWith(
        "胖猫商店 copy-2",
        expect.objectContaining({ baseUrl: "https://a.example/v1" }),
        undefined,
      );
    });
    // 复制后不开表单
    expect(document.getElementById("pi-key")).toBeNull();
  });

  it("opens the derived website link in the browser without trailing /v1", async () => {
    mockedPi.getSnapshot.mockResolvedValue(loadedSnapshot);

    renderPage();

    await waitFor(() => {
      expect(screen.getByText("胖猫商店")).toBeInTheDocument();
    });

    // 104：展示层已去除尾部 /v1
    fireEvent.click(screen.getByText("https://a.example"));

    await waitFor(() => {
      expect(mockedSettings.openExternal).toHaveBeenCalledWith(
        "https://a.example",
      );
    });
  });

  it("replaces an open provider draft with changed disk fields without saving", async () => {
    mockedPi.getSnapshot.mockResolvedValue(loadedSnapshot);
    let changed: (() => void) | undefined;
    mockedPi.onModelsChanged.mockImplementation(async (cb: () => void) => {
      changed = cb;
      return () => {};
    });
    renderPage();
    await screen.findByText("胖猫商店");
    fireEvent.click(screen.getAllByTitle("common.edit")[0]);
    fireEvent.change(screen.getByLabelText("pi.form.baseUrl"), {
      target: { value: "https://unsaved.example" },
    });
    mockedPi.getSnapshot.mockResolvedValue({
      ...loadedSnapshot,
      providers: loadedSnapshot.providers.map((p, i) =>
        i
          ? p
          : {
              ...p,
              config: {
                ...p.config,
                baseUrl: "https://disk.example",
                compat: {
                  supportsStore: true,
                  maxTokensField: "max_completion_tokens",
                },
              },
            },
      ),
    });
    await act(async () => changed?.());
    await waitFor(() =>
      expect(screen.getByLabelText("pi.form.baseUrl")).toHaveValue(
        "https://disk.example",
      ),
    );
    expect(
      screen.getByRole("combobox", { name: "supportsStore" }),
    ).toHaveTextContent("pi.form.compatSupported");
    expect(
      screen.getByRole("combobox", { name: "maxTokensField" }),
    ).toHaveTextContent("max_completion_tokens");
    expect(mockedPi.saveProvider).not.toHaveBeenCalled();
  });

  it.each(["missing", "broken", "deleted"])(
    "invalidates an open draft when the disk becomes %s",
    async (state) => {
      mockedPi.getSnapshot.mockResolvedValue(loadedSnapshot);
      let changed: (() => void) | undefined;
      mockedPi.onModelsChanged.mockImplementation(async (cb: () => void) => {
        changed = cb;
        return () => {};
      });
      renderPage();
      await screen.findByText("胖猫商店");
      fireEvent.click(screen.getAllByTitle("common.edit")[0]);
      expect(screen.getByLabelText("pi.form.key")).toBeInTheDocument();
      mockedPi.getSnapshot.mockResolvedValue({
        ...loadedSnapshot,
        state: state === "deleted" ? "loaded" : (state as "missing" | "broken"),
        providers: [],
      });
      await act(async () => changed?.());
      await waitFor(() =>
        expect(screen.queryByLabelText("pi.form.key")).not.toBeInTheDocument(),
      );
      expect(mockedPi.saveProvider).not.toHaveBeenCalled();
    },
  );

  it("ignores obsolete IPC replies and duplicate snapshots without resetting input", async () => {
    mockedPi.getSnapshot.mockResolvedValue(loadedSnapshot);
    let changed: (() => void) | undefined;
    mockedPi.onModelsChanged.mockImplementation(async (cb: () => void) => {
      changed = cb;
      return () => {};
    });
    renderPage();
    await screen.findByText("胖猫商店");
    await waitFor(() => expect(changed).toBeDefined());
    fireEvent.click(screen.getAllByTitle("common.edit")[0]);
    fireEvent.change(screen.getByLabelText("pi.form.baseUrl"), {
      target: { value: "https://draft.example" },
    });
    await act(async () => changed?.());
    expect(screen.getByLabelText("pi.form.baseUrl")).toHaveValue(
      "https://draft.example",
    );
    let resolveOld!: (snapshot: typeof loadedSnapshot) => void;
    mockedPi.getSnapshot.mockImplementationOnce(
      () =>
        new Promise((resolve) => {
          resolveOld = resolve;
        }),
    );
    await act(async () => changed?.());
    const latest = {
      ...loadedSnapshot,
      providers: loadedSnapshot.providers.map((p) => ({
        ...p,
        config: { ...p.config, baseUrl: "https://latest.example" },
      })),
    };
    mockedPi.getSnapshot.mockResolvedValue(latest);
    await act(async () => changed?.());
    await waitFor(() =>
      expect(screen.getByLabelText("pi.form.baseUrl")).toHaveValue(
        "https://latest.example",
      ),
    );
    await act(async () => resolveOld(loadedSnapshot));
    expect(screen.getByLabelText("pi.form.baseUrl")).toHaveValue(
      "https://latest.example",
    );
  });

  it("keeps failed-save input and uses the disk readback after a successful retry", async () => {
    mockedPi.getSnapshot.mockResolvedValue(loadedSnapshot);
    mockedPi.saveProvider.mockRejectedValueOnce(new Error("synthetic failure"));
    renderPage();
    await screen.findByText("胖猫商店");
    fireEvent.click(screen.getAllByTitle("common.edit")[0]);
    fireEvent.change(screen.getByLabelText("pi.form.baseUrl"), {
      target: { value: "https://draft.example" },
    });
    fireEvent.click(screen.getByRole("button", { name: "common.save" }));
    expect(await screen.findByRole("alert")).toHaveTextContent("pi.saveFailed");
    expect(screen.getByLabelText("pi.form.baseUrl")).toHaveValue(
      "https://draft.example",
    );
    mockedPi.saveProvider.mockResolvedValueOnce({ warnings: [] } as never);
    mockedPi.getSnapshot.mockResolvedValue({
      ...loadedSnapshot,
      providers: loadedSnapshot.providers.map((p) => ({
        ...p,
        config: { ...p.config, baseUrl: "https://saved.example" },
      })),
    });
    fireEvent.click(screen.getByRole("button", { name: "common.save" }));
    await waitFor(() =>
      expect(screen.queryByLabelText("pi.form.key")).not.toBeInTheDocument(),
    );
    fireEvent.click(screen.getAllByTitle("common.edit")[0]);
    expect(screen.getByLabelText("pi.form.baseUrl")).toHaveValue(
      "https://saved.example",
    );
  });

  it("closes a stale editor on read errors and releases the watcher", async () => {
    mockedPi.getSnapshot.mockResolvedValue(loadedSnapshot);
    let changed: (() => void) | undefined;
    const stop = vi.fn();
    mockedPi.onModelsChanged.mockImplementation(async (cb: () => void) => {
      changed = cb;
      return stop;
    });
    const view = renderPage();
    await screen.findByText("胖猫商店");
    fireEvent.click(screen.getAllByTitle("common.edit")[0]);
    mockedPi.getSnapshot.mockRejectedValue(new Error("synthetic read failure"));
    await act(async () => changed?.());
    expect(await screen.findByRole("alert")).toHaveTextContent("pi.loadFailed");
    expect(screen.queryByLabelText("pi.form.key")).not.toBeInTheDocument();
    view.unmount();
    expect(stop).toHaveBeenCalled();
    expect(mockedPi.unwatch).toHaveBeenCalledWith(1);
  });

  it("revalidates a new draft against external name collisions without resetting its inputs", async () => {
    const ref = createRef<PiPageHandle>();
    mockedPi.getSnapshot.mockResolvedValue(loadedSnapshot);
    let changed: (() => void) | undefined;
    mockedPi.onModelsChanged.mockImplementation(async (cb: () => void) => {
      changed = cb;
      return () => {};
    });
    renderPage(ref);
    await screen.findByText("胖猫商店");
    act(() => ref.current?.openAdd());
    fireEvent.change(screen.getByLabelText("pi.form.key"), {
      target: { value: "new-relay" },
    });
    fireEvent.change(screen.getByLabelText("pi.form.baseUrl"), {
      target: { value: "https://draft.example" },
    });
    mockedPi.getSnapshot.mockResolvedValue({
      ...loadedSnapshot,
      providers: [
        ...loadedSnapshot.providers,
        {
          key: "new-relay",
          config: {},
          builtinInheritance: true,
          modelsCount: 0,
        },
      ],
    });
    await act(async () => changed?.());
    await screen.findByText("pi.form.keyExists");
    expect(screen.getByRole("button", { name: "common.save" })).toBeDisabled();
    expect(screen.getByLabelText("pi.form.baseUrl")).toHaveValue(
      "https://draft.example",
    );
    expect(
      screen.getByRole("combobox", { name: "supportsDeveloperRole" }),
    ).toHaveTextContent("pi.form.compatUnsupported");
    fireEvent.click(screen.getByRole("button", { name: "common.cancel" }));
    expect(mockedPi.saveProvider).not.toHaveBeenCalled();
  });

  it("replaces the view with disk state when the file changes externally", async () => {
    mockedPi.getSnapshot.mockResolvedValue(loadedSnapshot);
    let changeHandler: (() => void) | undefined;
    mockedPi.onModelsChanged.mockImplementation(async (cb: () => void) => {
      changeHandler = cb;
      return () => {};
    });

    renderPage();

    await waitFor(() => {
      expect(screen.getByText("胖猫商店")).toBeInTheDocument();
    });

    // 外部修改后磁盘状态成为界面状态（快照失效重取）
    mockedPi.getSnapshot.mockResolvedValue({
      ...loadedSnapshot,
      providers: [
        {
          key: "新供应商",
          config: { baseUrl: "https://n.example" },
          builtinInheritance: false,
          modelsCount: 0,
        },
      ],
    });
    changeHandler?.();

    await waitFor(() => {
      expect(screen.getByText("新供应商")).toBeInTheDocument();
    });
    expect(screen.queryByText("胖猫商店")).not.toBeInTheDocument();
    // 084: 顶部外部修改横幅已删除;watcher 静默刷新即可
    expect(screen.queryByText("pi.diskReplacedNotice")).not.toBeInTheDocument();
  });
});
