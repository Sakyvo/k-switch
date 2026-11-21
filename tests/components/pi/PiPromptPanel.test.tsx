import { render, screen, waitFor, fireEvent } from "@testing-library/react";
import { describe, expect, it, vi, beforeEach } from "vitest";

import { PiPromptPanel } from "@/components/pi/PiPromptPanel";

const readPiPromptMock = vi.hoisted(() => vi.fn());
const savePiPromptMock = vi.hoisted(() => vi.fn());
const watchPiPromptMock = vi.hoisted(() => vi.fn());
const unwatchPiPromptMock = vi.hoisted(() => vi.fn());
const onPiPromptChangedMock = vi.hoisted(() => vi.fn());

vi.mock("@/lib/api", () => ({
  promptsApi: {
    readPiPrompt: readPiPromptMock,
    savePiPrompt: savePiPromptMock,
    watchPiPrompt: watchPiPromptMock,
    unwatchPiPrompt: unwatchPiPromptMock,
    onPiPromptChanged: onPiPromptChangedMock,
  },
}));

vi.mock("sonner", () => ({
  toast: { success: vi.fn(), error: vi.fn() },
}));

vi.mock("@/components/MarkdownEditor", () => ({
  default: ({
    value,
    onChange,
  }: {
    value: string;
    onChange: (v: string) => void;
  }) => (
    <textarea
      aria-label="markdown-editor"
      value={value}
      onChange={(e) => onChange(e.target.value)}
    />
  ),
}));

const snapshot = (name: string) => ({
  path: `/home/me/.pi/agent/${name}`,
  content: "",
  exists: false,
});

describe("PiPromptPanel(089)", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    onPiPromptChangedMock.mockResolvedValue(() => {});
    watchPiPromptMock.mockImplementation(async (name: string) => ({
      watchId: 1,
      snapshot: snapshot(name),
    }));
    unwatchPiPromptMock.mockResolvedValue(undefined);
    readPiPromptMock.mockImplementation(async (name: string) => snapshot(name));
    savePiPromptMock.mockImplementation(
      async (name: string, content: string) => ({
        path: `/home/me/.pi/agent/${name}`,
        content,
        exists: true,
      }),
    );
  });

  it("提供三个固定文件的切换入口", async () => {
    render(<PiPromptPanel />);

    await waitFor(() =>
      expect(screen.getByText("AGENTS.md")).toBeInTheDocument(),
    );
    expect(screen.getByText("SYSTEM.md")).toBeInTheDocument();
    expect(screen.getByText("APPEND_SYSTEM.md")).toBeInTheDocument();
  });

  it("文件不存在时显示「无」并提示创建,不臆造内容", async () => {
    render(<PiPromptPanel />);

    await waitFor(() =>
      expect(screen.getByText("pi.prompt.missing")).toBeInTheDocument(),
    );
    expect(screen.getByText("pi.prompt.createHint")).toBeInTheDocument();
    expect(
      (screen.getByLabelText("markdown-editor") as HTMLTextAreaElement).value,
    ).toBe("");
  });

  it("保存后写入该文件并刷新内容", async () => {
    render(<PiPromptPanel />);

    await waitFor(() =>
      expect(screen.getByLabelText("markdown-editor")).toBeInTheDocument(),
    );
    const editor = screen.getByLabelText("markdown-editor");
    fireEvent.change(editor, { target: { value: "hello" } });

    const save = await screen.findByRole("button", { name: "prompts.save" });
    fireEvent.click(save);

    await waitFor(() =>
      expect(savePiPromptMock).toHaveBeenCalledWith("AGENTS.md", "hello"),
    );
  });

  it("切换文件时重新读取对应磁盘文件", async () => {
    render(<PiPromptPanel />);

    await waitFor(() =>
      expect(watchPiPromptMock).toHaveBeenCalledWith("AGENTS.md"),
    );

    fireEvent.click(screen.getByText("APPEND_SYSTEM.md"));

    await waitFor(() =>
      expect(watchPiPromptMock).toHaveBeenCalledWith("APPEND_SYSTEM.md"),
    );
  });
});
