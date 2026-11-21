import { render, screen, waitFor, act } from "@testing-library/react";
import { describe, expect, it, vi, beforeEach } from "vitest";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";

import PiPage from "@/components/pi/PiPage";

const snapshotMock = vi.hoisted(() => vi.fn());
const reorderProvidersMock = vi.hoisted(() => vi.fn());

let capturedDragEnd: ((event: unknown) => void) | null = null;

vi.mock("@dnd-kit/core", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@dnd-kit/core")>();
  return {
    ...actual,
    DndContext: ({
      children,
      onDragEnd,
    }: {
      children: React.ReactNode;
      onDragEnd?: (event: unknown) => void;
    }) => {
      capturedDragEnd = onDragEnd ?? null;
      return <div>{children}</div>;
    },
  };
});

vi.mock("@/lib/api/pi", () => ({
  piApi: {
    getSnapshot: snapshotMock,
    reorderProviders: reorderProvidersMock,
    deleteProvider: vi.fn(),
    saveProvider: vi.fn(),
    getRawText: vi.fn(),
    saveRawText: vi.fn(),
    checkRename: vi.fn(),
    watch: vi.fn().mockResolvedValue({ watchId: 1, snapshot: {} }),
    unwatch: vi.fn().mockResolvedValue(undefined),
    onModelsChanged: vi.fn().mockResolvedValue(() => {}),
  },
  piHeaderTemplatesApi: {
    list: vi.fn().mockResolvedValue({ templates: [] }),
    upsert: vi.fn(),
    remove: vi.fn(),
    parsePaste: vi.fn(),
    validate: vi.fn(),
  },
}));

vi.mock("sonner", () => ({
  toast: { success: vi.fn(), error: vi.fn() },
}));

const renderPage = () => {
  const client = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  });
  return render(
    <QueryClientProvider client={client}>
      <PiPage />
    </QueryClientProvider>,
  );
};

describe("PiPage 直接拖拽(090)", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    snapshotMock.mockResolvedValue({
      path: "/home/me/.pi/agent/models.json",
      state: "loaded",
      providers: [
        { key: "A", config: {}, builtinInheritance: false, modelsCount: 0 },
        { key: "B", config: {}, builtinInheritance: false, modelsCount: 0 },
      ],
    });
  });

  it("不再渲染「顺序已更改」确认条与保存/取消按钮", async () => {
    renderPage();

    await waitFor(() =>
      expect(screen.getAllByText("A").length).toBeGreaterThan(0),
    );

    expect(screen.queryByText("pi.orderDirty")).not.toBeInTheDocument();
    expect(screen.queryByText("pi.saveOrder")).not.toBeInTheDocument();
  });

  it("拖动结束立即写盘(无暂存步骤)", async () => {
    reorderProvidersMock.mockResolvedValue(undefined);
    renderPage();

    await waitFor(() => expect(capturedDragEnd).not.toBeNull());

    await act(async () => {
      capturedDragEnd?.({ active: { id: "A" }, over: { id: "B" } });
    });

    expect(reorderProvidersMock).toHaveBeenCalledWith(["B", "A"]);
  });

  it("拖到自身位置时不写盘", async () => {
    renderPage();

    await waitFor(() => expect(capturedDragEnd).not.toBeNull());

    await act(async () => {
      capturedDragEnd?.({ active: { id: "A" }, over: { id: "A" } });
    });

    expect(reorderProvidersMock).not.toHaveBeenCalled();
  });
});
