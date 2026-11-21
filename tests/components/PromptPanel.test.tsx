import {
  act,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/react";
import { createRef } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import PromptPanel, {
  type PromptPanelHandle,
} from "@/components/prompts/PromptPanel";

const promptApi = vi.hoisted(() => ({
  watch: vi.fn(),
  unwatch: vi.fn(),
  save: vi.fn(),
  read: vi.fn(),
  onChanged: vi.fn(),
  onExitRequested: vi.fn(),
  setDirty: vi.fn(),
  confirmExit: vi.fn(),
  retryExit: vi.fn(),
}));
const tMock = vi.hoisted(() => (key: string) => key);

let changedHandler:
  | ((event: { app: string; path: string }) => void | Promise<void>)
  | undefined;
let exitRequestedHandler:
  | ((event: { reason: "window" | "app" }) => void | Promise<void>)
  | undefined;

vi.mock("react-i18next", () => ({
  useTranslation: () => ({ t: tMock }),
}));

vi.mock("@/lib/api", () => ({
  promptsApi: promptApi,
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
      aria-label="global-prompt-editor"
      value={value}
      onChange={(event) => onChange(event.target.value)}
    />
  ),
}));

describe("PromptPanel disk-backed editor", () => {
  beforeEach(() => {
    promptApi.watch.mockReset().mockResolvedValue({
      watchId: 7,
      snapshot: {
        path: "C:/Users/demo/.codex/AGENTS.md",
        content: "  exact disk text\n",
        exists: true,
      },
    });
    promptApi.unwatch.mockReset().mockResolvedValue(undefined);
    promptApi.save.mockReset().mockImplementation(async (_app, content) => ({
      path: "C:/Users/demo/.codex/AGENTS.md",
      content,
      exists: true,
    }));
    promptApi.read.mockReset().mockResolvedValue({
      path: "C:/Users/demo/.codex/AGENTS.md",
      content: "external disk text",
      exists: true,
    });
    changedHandler = undefined;
    promptApi.onChanged.mockReset().mockImplementation(async (handler) => {
      changedHandler = handler;
      return () => undefined;
    });
    exitRequestedHandler = undefined;
    promptApi.onExitRequested
      .mockReset()
      .mockImplementation(async (handler) => {
        exitRequestedHandler = handler;
        return () => undefined;
      });
    promptApi.setDirty.mockReset().mockResolvedValue(undefined);
    promptApi.confirmExit.mockReset().mockResolvedValue(undefined);
    promptApi.retryExit.mockReset().mockResolvedValue(undefined);
  });

  it("shows exactly one editor containing the current disk text", async () => {
    render(<PromptPanel open={true} onOpenChange={vi.fn()} appId="codex" />);

    const editor = await screen.findByRole("textbox", {
      name: "global-prompt-editor",
    });
    expect(editor).toHaveValue("  exact disk text\n");
    expect(screen.getAllByRole("textbox")).toHaveLength(1);
    expect(
      screen.getByText("C:/Users/demo/.codex/AGENTS.md"),
    ).toBeInTheDocument();
    expect(promptApi.watch).toHaveBeenCalledWith("codex");

    fireEvent.change(editor, { target: { value: "draft" } });
    await waitFor(() => expect(promptApi.setDirty).toHaveBeenCalledWith(true));
  });

  it("explicitly saves the exact draft and clears dirty state", async () => {
    render(<PromptPanel open={true} onOpenChange={vi.fn()} appId="codex" />);
    const editor = await screen.findByRole("textbox", {
      name: "global-prompt-editor",
    });
    fireEvent.change(editor, { target: { value: "  draft\n\n" } });

    fireEvent.click(screen.getByRole("button", { name: "prompts.save" }));

    await waitFor(() => {
      expect(promptApi.save).toHaveBeenCalledWith("codex", "  draft\n\n");
      expect(promptApi.setDirty).toHaveBeenLastCalledWith(false);
      expect(editor).toHaveValue("  draft\n\n");
    });
  });

  it("lets an external disk event replace an unsaved draft", async () => {
    render(<PromptPanel open={true} onOpenChange={vi.fn()} appId="codex" />);
    const editor = await screen.findByRole("textbox", {
      name: "global-prompt-editor",
    });
    fireEvent.change(editor, { target: { value: "unsaved local draft" } });

    await act(async () => {
      await changedHandler?.({
        app: "codex",
        path: "C:/Users/demo/.codex/AGENTS.md",
      });
    });

    expect(promptApi.read).toHaveBeenCalledWith("codex");
    await waitFor(() => {
      expect(editor).toHaveValue("external disk text");
      expect(promptApi.setDirty).toHaveBeenLastCalledWith(false);
    });
  });

  it("ignores an older disk read that resolves after a newer one", async () => {
    let finishFirst!: (snapshot: {
      path: string;
      content: string;
      exists: boolean;
    }) => void;
    let finishSecond!: typeof finishFirst;
    promptApi.read
      .mockReset()
      .mockImplementationOnce(
        () =>
          new Promise((resolve) => {
            finishFirst = resolve;
          }),
      )
      .mockImplementationOnce(
        () =>
          new Promise((resolve) => {
            finishSecond = resolve;
          }),
      );
    render(<PromptPanel open={true} onOpenChange={vi.fn()} appId="codex" />);
    const editor = await screen.findByRole("textbox", {
      name: "global-prompt-editor",
    });

    let firstRead: void | Promise<void>;
    let secondRead: void | Promise<void>;
    act(() => {
      firstRead = changedHandler?.({
        app: "codex",
        path: "C:/Users/demo/.codex/AGENTS.md",
      });
      secondRead = changedHandler?.({
        app: "codex",
        path: "C:/Users/demo/.codex/AGENTS.md",
      });
    });
    await act(async () => {
      finishSecond({
        path: "C:/Users/demo/.codex/AGENTS.md",
        content: "newest disk text",
        exists: true,
      });
      await secondRead;
    });
    expect(editor).toHaveValue("newest disk text");

    await act(async () => {
      finishFirst({
        path: "C:/Users/demo/.codex/AGENTS.md",
        content: "older disk text",
        exists: true,
      });
      await firstRead;
    });
    expect(editor).toHaveValue("newest disk text");
  });

  it("does not let the initial watch snapshot overwrite a newer disk event", async () => {
    let finishWatch!: (registration: {
      watchId: number;
      snapshot: { path: string; content: string; exists: boolean };
    }) => void;
    promptApi.watch.mockReturnValueOnce(
      new Promise((resolve) => {
        finishWatch = resolve;
      }),
    );
    render(<PromptPanel open={true} onOpenChange={vi.fn()} appId="codex" />);
    await waitFor(() => expect(promptApi.watch).toHaveBeenCalledWith("codex"));

    await act(async () => {
      await changedHandler?.({
        app: "codex",
        path: "C:/Users/demo/.codex/AGENTS.md",
      });
      finishWatch({
        watchId: 92,
        snapshot: {
          path: "C:/Users/demo/.codex/AGENTS.md",
          content: "stale initial snapshot",
          exists: true,
        },
      });
    });

    expect(
      await screen.findByRole("textbox", { name: "global-prompt-editor" }),
    ).toHaveValue("external disk text");
  });

  it("does not let a pending save response overwrite a newer disk event", async () => {
    let finishSave!: (snapshot: {
      path: string;
      content: string;
      exists: boolean;
    }) => void;
    promptApi.save.mockReturnValueOnce(
      new Promise((resolve) => {
        finishSave = resolve;
      }),
    );
    render(<PromptPanel open={true} onOpenChange={vi.fn()} appId="codex" />);
    const editor = await screen.findByRole("textbox", {
      name: "global-prompt-editor",
    });
    fireEvent.change(editor, { target: { value: "pending saved draft" } });
    fireEvent.click(screen.getByRole("button", { name: "prompts.save" }));
    await waitFor(() => expect(promptApi.save).toHaveBeenCalled());

    await act(async () => {
      await changedHandler?.({
        app: "codex",
        path: "C:/Users/demo/.codex/AGENTS.md",
      });
    });
    expect(editor).toHaveValue("external disk text");

    await act(async () => {
      finishSave({
        path: "C:/Users/demo/.codex/AGENTS.md",
        content: "pending saved draft",
        exists: true,
      });
    });
    expect(editor).toHaveValue("external disk text");
  });

  it("requires confirmation before requestClose discards a dirty draft", async () => {
    const ref = createRef<PromptPanelHandle>();
    const onConfirmed = vi.fn();
    render(
      <PromptPanel
        ref={ref}
        open={true}
        onOpenChange={vi.fn()}
        appId="codex"
      />,
    );
    const editor = await screen.findByRole("textbox", {
      name: "global-prompt-editor",
    });
    fireEvent.change(editor, { target: { value: "unsaved local draft" } });

    act(() => ref.current?.requestClose(onConfirmed));

    expect(screen.getByText("prompts.unsavedExitTitle")).toBeInTheDocument();
    expect(onConfirmed).not.toHaveBeenCalled();

    fireEvent.click(
      screen.getByRole("button", { name: "prompts.discardChanges" }),
    );

    await waitFor(() => {
      expect(promptApi.confirmExit).toHaveBeenCalledOnce();
      expect(onConfirmed).toHaveBeenCalledOnce();
      expect(editor).toHaveValue("  exact disk text\n");
    });
  });

  it("CRLF 磁盘文件归一后零改动关闭不弹脏（101）", async () => {
    const ref = createRef<PromptPanelHandle>();
    const onConfirmed = vi.fn();
    promptApi.watch.mockResolvedValue({
      watchId: 9,
      snapshot: {
        path: "C:/Users/demo/.claude/CLAUDE.md",
        content: "line1\nline2\n",
        exists: true,
      },
    });
    render(
      <PromptPanel
        ref={ref}
        open={true}
        onOpenChange={vi.fn()}
        appId="claude"
      />,
    );
    await screen.findByRole("textbox", { name: "global-prompt-editor" });

    // 零改动直接关闭：不弹确认，直接走确认回调
    act(() => ref.current?.requestClose(onConfirmed));

    expect(
      screen.queryByText("prompts.unsavedExitTitle"),
    ).not.toBeInTheDocument();
    await waitFor(() => expect(onConfirmed).toHaveBeenCalledOnce());
  });

  it("confirms and retries a backend app exit request", async () => {
    render(<PromptPanel open={true} onOpenChange={vi.fn()} appId="codex" />);
    const editor = await screen.findByRole("textbox", {
      name: "global-prompt-editor",
    });
    fireEvent.change(editor, { target: { value: "unsaved local draft" } });
    await waitFor(() => expect(promptApi.onExitRequested).toHaveBeenCalled());

    act(() => {
      exitRequestedHandler?.({ reason: "app" });
    });

    expect(screen.getByText("prompts.unsavedExitTitle")).toBeInTheDocument();
    expect(promptApi.retryExit).not.toHaveBeenCalled();

    fireEvent.click(
      screen.getByRole("button", { name: "prompts.discardChanges" }),
    );

    await waitFor(() => {
      expect(promptApi.confirmExit).toHaveBeenCalledOnce();
      expect(promptApi.retryExit).toHaveBeenCalledWith("app");
    });
  });

  it("releases a watcher that finishes registering after unmount", async () => {
    let finishWatch!: (registration: {
      watchId: number;
      snapshot: { path: string; content: string; exists: boolean };
    }) => void;
    promptApi.watch.mockReturnValueOnce(
      new Promise((resolve) => {
        finishWatch = resolve;
      }),
    );
    const { unmount } = render(
      <PromptPanel open={true} onOpenChange={vi.fn()} appId="codex" />,
    );
    await waitFor(() => expect(promptApi.watch).toHaveBeenCalledWith("codex"));

    unmount();
    await act(async () => {
      finishWatch({
        watchId: 91,
        snapshot: {
          path: "C:/Users/demo/.codex/AGENTS.md",
          content: "late snapshot",
          exists: true,
        },
      });
    });

    await waitFor(() => expect(promptApi.unwatch).toHaveBeenCalledWith(91));
  });

  it("releases an event listener that finishes registering after unmount", async () => {
    let finishListening!: (unlisten: () => void) => void;
    const unlisten = vi.fn();
    promptApi.onChanged.mockReturnValueOnce(
      new Promise((resolve) => {
        finishListening = resolve;
      }),
    );
    const { unmount } = render(
      <PromptPanel open={true} onOpenChange={vi.fn()} appId="codex" />,
    );
    await waitFor(() => expect(promptApi.onChanged).toHaveBeenCalled());

    unmount();
    await act(async () => {
      finishListening(unlisten);
    });

    await waitFor(() => expect(unlisten).toHaveBeenCalledOnce());
  });
});
