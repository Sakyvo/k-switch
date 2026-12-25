import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import UnifiedMcpPanel from "@/components/mcp/UnifiedMcpPanel";
import { getMcpVariants, setMcpVariants } from "../msw/state";

vi.mock("sonner", () => ({
  toast: { success: vi.fn(), error: vi.fn(), info: vi.fn() },
}));

// 面板接线层：表单弹窗以捕获桩代替，面板内行为由 McpFormModal 自有测试覆盖
const formModalSpy = vi.hoisted(() => vi.fn());
vi.mock("@/components/mcp/McpFormModal", () => ({
  __esModule: true,
  default: (props: any) => {
    formModalSpy(props);
    return (
      <div data-testid="mcp-form-modal">
        <span data-testid="mcp-form-id">{props.editingId ?? ""}</span>
        <span data-testid="mcp-form-command">
          {props.initialData?.server?.command ?? ""}
        </span>
      </div>
    );
  },
}));

const renderPanel = () => {
  const client = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  });
  return render(
    <QueryClientProvider client={client}>
      <UnifiedMcpPanel onOpenChange={vi.fn()} />
    </QueryClientProvider>,
  );
};

describe("UnifiedMcpPanel disk discovery", () => {
  it("lists a server configured outside Lite", async () => {
    setMcpVariants([
      {
        name: "external-server",
        contentHash: "hash-external",
        instances: [
          {
            app: "codex",
            name: "external-server",
            configPath: "/home/mock/.codex/config.toml",
            contentHash: "hash-external",
            server: { command: "external" },
          },
        ],
      },
    ]);

    renderPanel();

    expect(await screen.findByText("external-server")).toBeInTheDocument();
  });

  it("keeps same-name servers with different content as separate rows", async () => {
    setMcpVariants([
      {
        name: "ctx",
        contentHash: "hash-claude",
        instances: [
          {
            app: "claude",
            name: "ctx",
            configPath: "/home/mock/.claude.json",
            contentHash: "hash-claude",
            server: { command: "claude-run" },
          },
        ],
      },
      {
        name: "ctx",
        contentHash: "hash-codex",
        instances: [
          {
            app: "codex",
            name: "ctx",
            configPath: "/home/mock/.codex/config.toml",
            contentHash: "hash-codex",
            server: { command: "codex-run" },
          },
        ],
      },
    ]);

    renderPanel();

    expect(await screen.findAllByText("ctx")).toHaveLength(2);
  });
});

describe("UnifiedMcpPanel 磁盘直行行操作（097）", () => {
  const claudeCtx = {
    name: "ctx",
    contentHash: "hash-claude",
    instances: [
      {
        app: "claude" as const,
        name: "ctx",
        configPath: "/home/mock/.claude.json",
        contentHash: "hash-claude",
        server: { command: "claude-run", args: ["x"] },
      },
    ],
  };

  it("点灭应用图标即从该应用配置移除该条目（行随磁盘消失）", async () => {
    setMcpVariants([claudeCtx]);
    renderPanel();

    await screen.findByText("ctx");
    fireEvent.click(screen.getByRole("button", { name: "Claude" }));

    await waitFor(() =>
      expect(screen.queryByText("ctx")).not.toBeInTheDocument(),
    );
  });

  it("点亮未启用应用图标即把变体定义写入该应用", async () => {
    setMcpVariants([claudeCtx]);
    renderPanel();

    await screen.findByText("ctx");
    fireEvent.click(screen.getByRole("button", { name: "Codex" }));

    await waitFor(() => {
      const variant = getMcpVariants().find((v) => v.name === "ctx");
      expect(variant?.instances.some((i) => i.app === "codex")).toBe(true);
    });
  });

  it("编辑磁盘行：以变体名与内容预填表单（不再空表单/怪 id）", async () => {
    setMcpVariants([claudeCtx]);
    renderPanel();

    await screen.findByText("ctx");
    fireEvent.click(screen.getByRole("button", { name: "common.edit" }));

    await waitFor(() => expect(formModalSpy).toHaveBeenCalled());
    expect(screen.getByTestId("mcp-form-id").textContent).toBe("ctx");
    expect(screen.getByTestId("mcp-form-command").textContent).toBe(
      "claude-run",
    );
    const lastProps = formModalSpy.mock.calls.at(-1)![0];
    expect(lastProps.previousInstanceApps).toEqual(["claude"]);
  });
});

describe("UnifiedMcpPanel holding files", () => {
  it("shows the holding configuration file of each application", async () => {
    setMcpVariants([
      {
        name: "aggregated",
        contentHash: "hash-agg",
        instances: [
          {
            app: "claude",
            name: "aggregated",
            configPath: "/home/mock/.claude.json",
            contentHash: "hash-agg",
            server: { command: "same" },
          },
          {
            app: "codex",
            name: "aggregated",
            configPath: "/home/mock/.codex/config.toml",
            contentHash: "hash-agg",
            server: { command: "same" },
          },
        ],
      },
    ]);

    renderPanel();

    expect(await screen.findByText("aggregated")).toHaveAttribute(
      "title",
      "/home/mock/.claude.json\n/home/mock/.codex/config.toml",
    );
  });
});

describe("UnifiedMcpPanel thorough deletion", () => {
  it("removes every disk instance of the confirmed variant", async () => {
    setMcpVariants([
      {
        name: "doomed",
        contentHash: "hash-doomed",
        instances: [
          {
            app: "claude",
            name: "doomed",
            configPath: "/home/mock/.claude.json",
            contentHash: "hash-doomed",
            server: { command: "x" },
          },
          {
            app: "codex",
            name: "doomed",
            configPath: "/home/mock/.codex/config.toml",
            contentHash: "hash-doomed",
            server: { command: "x" },
          },
        ],
      },
    ]);

    renderPanel();

    const deleteButton = await screen.findByTitle("common.delete");
    fireEvent.click(deleteButton);
    fireEvent.click(deleteButton);

    await waitFor(() =>
      expect(screen.queryByText("doomed")).not.toBeInTheDocument(),
    );
    expect(getMcpVariants()).toHaveLength(0);
  });
});
