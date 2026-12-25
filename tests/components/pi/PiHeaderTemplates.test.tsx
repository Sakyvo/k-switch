import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeAll, expect, it, vi } from "vitest";

import { PiProviderFormPanel } from "@/components/pi/PiProviderFormPanel";
import {
  PI_HEADER_PRESETS,
  headerError,
  headersToRows,
  sameHeaders,
} from "@/utils/piHeaders";

beforeAll(() => {
  HTMLElement.prototype.scrollIntoView ??= vi.fn();
  HTMLElement.prototype.hasPointerCapture ??= () => false;
});

const codexHeaders = {
  "User-Agent": "codex_cli_rs/1.2.4 (compatible; pi-agent/latest)",
  "OpenAI-Beta": "responses=experimental",
  "X-Codex-Client": "pi-terminal-tui",
  "X-Client-Version": "1.2.4",
  Accept: "application/json, text/event-stream",
};

const claudeHeaders = {
  "User-Agent": "claude-cli/2.1.319 (external, cli)",
  "x-app": "cli",
  "anthropic-version": "2023-06-01",
  "anthropic-beta": "claude-code-20250219",
  Accept: "application/json",
  "Content-Type": "application/json",
};

const preset = (name: string) => {
  const found = PI_HEADER_PRESETS.find((item) => item.name === name);
  if (!found) throw new Error(`missing preset ${name}`);
  return found;
};

const renderPanel = (
  props: Partial<Parameters<typeof PiProviderFormPanel>[0]> = {},
) =>
  render(
    <PiProviderFormPanel
      open
      onOpenChange={() => {}}
      existingKeys={[]}
      onSave={vi.fn().mockResolvedValue(undefined)}
      {...props}
    />,
  );

async function openTemplateMenu() {
  fireEvent.keyDown(
    screen.getByRole("button", { name: "pi.headerTemplates.apply" }),
    { key: "Enter" },
  );
}

async function selectTemplate(name: string) {
  await openTemplateMenu();
  fireEvent.click(await screen.findByRole("menuitem", { name }));
}

const savedConfig = (onSave: ReturnType<typeof vi.fn>) =>
  onSave.mock.calls[0][0].config as Record<string, unknown>;

describe("pi header presets", () => {
  it("keeps the Codex snapshot at the five contract values", () => {
    expect(preset("Codex").headers).toEqual(codexHeaders);
  });

  it("keeps the Claude Code snapshot at the six contract values", () => {
    expect(preset("Claude Code").headers).toEqual(claudeHeaders);
  });
});

describe("pi header row helpers", () => {
  it("treats key order and name casing as the same header set", () => {
    const rows = headersToRows({ accept: "x", "USER-AGENT": "y" });
    expect(sameHeaders(rows, { Accept: "x", "User-Agent": "y" })).toBe(true);
    expect(sameHeaders(rows, { Accept: "x", "User-Agent": "z" })).toBe(false);
  });

  it("reports duplicate names ignoring case without leaking values", () => {
    const rows = headersToRows({ Accept: "secret", accept: "secret" });
    expect(headerError(rows)).toEqual({ code: "duplicate", row: 2 });
    expect(JSON.stringify(headerError(rows))).not.toContain("secret");
  });

  it("rejects illegal names and control characters in values", () => {
    expect(headerError(headersToRows({ "bad header": "v" }))).toEqual({
      code: "invalidName",
      row: 1,
    });
    expect(headerError(headersToRows({ "X-Ok": "line\nbreak" }))).toEqual({
      code: "invalidValue",
      row: 1,
    });
  });
});

describe("task 177 builtin template apply", () => {
  it("fills Codex into the draft without changing protocol, credentials or model overrides", async () => {
    const onSave = vi.fn().mockResolvedValue(undefined);
    renderPanel({
      originalKey: "relay",
      initial: {
        key: "relay",
        config: {
          api: "openai-completions",
          apiKey: "fixture-key",
          authHeader: true,
          future: { kept: true },
          models: [{ id: "model", headers: { "X-Model": "kept" } }],
        },
      },
      onSave,
    });
    await selectTemplate("Codex");
    expect(onSave).not.toHaveBeenCalled();
    expect(
      screen.getByDisplayValue(codexHeaders["User-Agent"]),
    ).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "common.save" }));
    await waitFor(() => expect(onSave).toHaveBeenCalled());
    expect(savedConfig(onSave)).toMatchObject({
      headers: codexHeaders,
      api: "openai-completions",
      apiKey: "fixture-key",
      authHeader: true,
      future: { kept: true },
      models: [{ id: "model", headers: { "X-Model": "kept" } }],
    });
  });

  it("fills the Claude Code template on a new provider without asking for confirmation", async () => {
    const onSave = vi.fn().mockResolvedValue(undefined);
    renderPanel({ onSave });
    fireEvent.change(screen.getByLabelText("pi.form.key"), {
      target: { value: "new-relay" },
    });
    await selectTemplate("Claude Code");
    expect(
      screen.queryByText("pi.headerTemplates.replaceTitle"),
    ).not.toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "common.save" }));
    await waitFor(() => expect(onSave).toHaveBeenCalled());
    expect(savedConfig(onSave).headers).toEqual(claudeHeaders);
  });

  it("asks before replacing non-empty different headers and keeps the draft when cancelled", async () => {
    const onSave = vi.fn().mockResolvedValue(undefined);
    renderPanel({
      originalKey: "relay",
      initial: { key: "relay", config: { headers: { "X-Keep": "yes" } } },
      onSave,
    });
    await selectTemplate("Codex");
    expect(
      await screen.findByText("pi.headerTemplates.replaceTitle"),
    ).toBeInTheDocument();
    fireEvent.click(
      screen.getAllByRole("button", { name: "common.cancel" })[0],
    );
    await waitFor(() =>
      expect(
        screen.queryByText("pi.headerTemplates.replaceTitle"),
      ).not.toBeInTheDocument(),
    );
    expect(screen.getByDisplayValue("X-Keep")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "common.save" }));
    await waitFor(() => expect(onSave).toHaveBeenCalled());
    expect(savedConfig(onSave).headers).toEqual({ "X-Keep": "yes" });
  });

  it("replaces every header once the confirmation is accepted", async () => {
    const onSave = vi.fn().mockResolvedValue(undefined);
    renderPanel({
      originalKey: "relay",
      initial: { key: "relay", config: { headers: { "X-Drop": "yes" } } },
      onSave,
    });
    await selectTemplate("Codex");
    fireEvent.click(
      await screen.findByRole("button", { name: "common.confirm" }),
    );
    fireEvent.click(screen.getByRole("button", { name: "common.save" }));
    await waitFor(() => expect(onSave).toHaveBeenCalled());
    expect(savedConfig(onSave).headers).toEqual(codexHeaders);
    expect(savedConfig(onSave).headers).not.toHaveProperty("X-Drop");
  });

  it("does not prompt or rewrite when the current headers already match, ignoring case", async () => {
    const onSave = vi.fn().mockResolvedValue(undefined);
    renderPanel({
      originalKey: "relay",
      initial: {
        key: "relay",
        config: {
          headers: {
            accept: codexHeaders.Accept,
            "user-agent": codexHeaders["User-Agent"],
            "OPENAI-BETA": codexHeaders["OpenAI-Beta"],
            "x-codex-client": codexHeaders["X-Codex-Client"],
            "x-client-version": codexHeaders["X-Client-Version"],
          },
        },
      },
      onSave,
    });
    await selectTemplate("Codex");
    expect(
      screen.queryByText("pi.headerTemplates.replaceTitle"),
    ).not.toBeInTheDocument();
    expect(screen.getByDisplayValue("accept")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "common.save" }));
    await waitFor(() => expect(onSave).toHaveBeenCalled());
    expect(
      Object.keys(savedConfig(onSave).headers as Record<string, string>),
    ).toEqual([
      "accept",
      "user-agent",
      "OPENAI-BETA",
      "x-codex-client",
      "x-client-version",
    ]);
  });

  it("keeps manual edits made after the fill and never saves while browsing", async () => {
    const onSave = vi.fn().mockResolvedValue(undefined);
    const onOpenChange = vi.fn();
    renderPanel({ onOpenChange, onSave });
    await selectTemplate("Codex");
    const valueInputs = screen.getAllByLabelText(/pi\.headerTemplates\.value/);
    fireEvent.change(valueInputs[0], { target: { value: "edited-agent" } });
    fireEvent.click(screen.getByRole("button", { name: "common.cancel" }));
    expect(onOpenChange).toHaveBeenCalledWith(false);
    expect(onSave).not.toHaveBeenCalled();
  });

  it("blocks saving headers borrowed from a template when a duplicate name slips in", async () => {
    const onSave = vi.fn().mockResolvedValue(undefined);
    renderPanel({ onSave });
    fireEvent.change(screen.getByLabelText("pi.form.key"), {
      target: { value: "relay" },
    });
    await selectTemplate("Codex");
    const nameInputs = screen.getAllByLabelText(/pi\.headerTemplates\.name/);
    fireEvent.change(nameInputs[0], { target: { value: "ACCEPT" } });
    expect(await screen.findByRole("alert")).toHaveTextContent(
      "pi.headerTemplates.errors.headerDuplicate",
    );
    fireEvent.click(screen.getByRole("button", { name: "common.save" }));
    expect(onSave).not.toHaveBeenCalled();
  });

  it("keeps the draft and reports failure when the save rejects", async () => {
    const onSave = vi.fn().mockRejectedValue(new Error("disk full"));
    const onOpenChange = vi.fn();
    renderPanel({ onOpenChange, onSave });
    fireEvent.change(screen.getByLabelText("pi.form.key"), {
      target: { value: "relay" },
    });
    await selectTemplate("Codex");
    fireEvent.click(screen.getByRole("button", { name: "common.save" }));
    await waitFor(() => expect(onSave).toHaveBeenCalled());
    expect(await screen.findByText("pi.saveFailed")).toBeInTheDocument();
    expect(onOpenChange).not.toHaveBeenCalledWith(false);
    expect(
      screen.getByDisplayValue(codexHeaders["User-Agent"]),
    ).toBeInTheDocument();
  });

  it("adds and removes header rows without dropping the template values", async () => {
    const onSave = vi.fn().mockResolvedValue(undefined);
    renderPanel({ onSave });
    fireEvent.change(screen.getByLabelText("pi.form.key"), {
      target: { value: "relay" },
    });
    await selectTemplate("Codex");
    fireEvent.click(screen.getByRole("button", { name: "common.add" }));
    fireEvent.click(screen.getByRole("button", { name: "common.delete 6" }));
    fireEvent.click(screen.getByRole("button", { name: "common.save" }));
    await waitFor(() => expect(onSave).toHaveBeenCalled());
    expect(savedConfig(onSave).headers).toEqual(codexHeaders);
  });
});
