import {
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from "@testing-library/react";
import { beforeAll, beforeEach, expect, it, vi } from "vitest";

import { PiHeadersEditor } from "@/components/pi/PiHeadersEditor";
import { PiProviderFormPanel } from "@/components/pi/PiProviderFormPanel";
import {
  listPiHeaderTemplates,
  resetPiHeaderTemplates,
  setPiHeaderTemplatesBroken,
} from "../../msw/state";
import type { PiHeaderRow } from "@/utils/piHeaders";

beforeAll(() => {
  HTMLElement.prototype.scrollIntoView ??= vi.fn();
  HTMLElement.prototype.hasPointerCapture ??= () => false;
});

beforeEach(() => {
  resetPiHeaderTemplates();
});

async function openMenu() {
  fireEvent.keyDown(
    screen.getByRole("button", { name: "pi.headerTemplates.apply" }),
    { key: "Enter" },
  );
}

async function openManage() {
  await openMenu();
  fireEvent.click(
    await screen.findByRole("menuitem", {
      name: "pi.headerTemplates.manage",
    }),
  );
  return screen.findByText("pi.headerTemplates.manageTitle");
}

const nameInput = () =>
  screen.getByLabelText("pi.headerTemplates.nameLabel") as HTMLInputElement;

const rowName = (index: number) =>
  screen.getByLabelText(`pi.headerTemplates.name ${index}`) as HTMLInputElement;
const rowValue = (index: number) =>
  screen.getByLabelText(
    `pi.headerTemplates.value ${index}`,
  ) as HTMLInputElement;

it("creates, persists, reopens and applies a custom template to another provider", async () => {
  const onSave = vi.fn().mockResolvedValue(undefined);
  const { unmount } = render(
    <PiProviderFormPanel
      open
      onOpenChange={() => {}}
      existingKeys={[]}
      onSave={onSave}
    />,
  );

  await openManage();
  fireEvent.click(
    screen.getByRole("button", { name: "pi.headerTemplates.new" }),
  );
  fireEvent.change(nameInput(), { target: { value: "Relay A" } });
  fireEvent.change(rowName(1), { target: { value: "X-Relay" } });
  fireEvent.change(rowValue(1), { target: { value: "on" } });
  fireEvent.click(screen.getByRole("button", { name: "common.save" }));

  await waitFor(() =>
    expect(listPiHeaderTemplates().templates).toEqual([
      { name: "Relay A", headers: { "X-Relay": "on" } },
    ]),
  );
  expect(onSave).not.toHaveBeenCalled();

  unmount();

  // 重新打开应用（模拟重启后仍保留）
  render(
    <PiProviderFormPanel
      open
      onOpenChange={() => {}}
      existingKeys={[]}
      originalKey="second"
      initial={{ key: "second", config: {} }}
      onSave={onSave}
    />,
  );
  await openMenu();
  fireEvent.click(await screen.findByRole("menuitem", { name: "Relay A" }));
  expect(await screen.findByDisplayValue("X-Relay")).toBeInTheDocument();
  expect(screen.getByDisplayValue("on")).toBeInTheDocument();

  fireEvent.click(screen.getByRole("button", { name: "common.save" }));
  await waitFor(() => expect(onSave).toHaveBeenCalled());
  expect(onSave.mock.calls[0][0].config.headers).toEqual({ "X-Relay": "on" });
});

it("copies a builtin preset under an automatically unique name", async () => {
  render(
    <PiProviderFormPanel
      open
      onOpenChange={() => {}}
      existingKeys={[]}
      onSave={vi.fn()}
    />,
  );
  await openManage();
  fireEvent.click(
    screen.getByRole("button", { name: "pi.headerTemplates.new" }),
  );
  fireEvent.change(nameInput(), { target: { value: "Codex (copy)" } });
  fireEvent.change(rowName(1), { target: { value: "Accept" } });
  fireEvent.change(rowValue(1), { target: { value: "application/json" } });
  fireEvent.click(screen.getByRole("button", { name: "common.save" }));
  await waitFor(() =>
    expect(listPiHeaderTemplates().templates).toHaveLength(1),
  );

  fireEvent.click(
    screen.getByRole("button", { name: "pi.headerTemplates.new" }),
  );
  fireEvent.change(nameInput(), { target: { value: "Codex (copy 2)" } });
  fireEvent.change(rowName(1), { target: { value: "Accept" } });
  fireEvent.change(rowValue(1), { target: { value: "text/plain" } });
  fireEvent.click(screen.getByRole("button", { name: "common.save" }));
  await waitFor(() =>
    expect(listPiHeaderTemplates().templates.map((t) => t.name)).toEqual([
      "Codex (copy)",
      "Codex (copy 2)",
    ]),
  );
});

it("renames without touching providers and rejects duplicate names case-insensitively", async () => {
  render(
    <PiProviderFormPanel
      open
      onOpenChange={() => {}}
      existingKeys={[]}
      onSave={vi.fn()}
    />,
  );
  await openManage();

  const create = async (name: string) => {
    fireEvent.click(
      screen.getByRole("button", { name: "pi.headerTemplates.new" }),
    );
    fireEvent.change(nameInput(), { target: { value: name } });
    fireEvent.change(rowName(1), { target: { value: "Accept" } });
    fireEvent.change(rowValue(1), { target: { value: "application/json" } });
    fireEvent.click(screen.getByRole("button", { name: "common.save" }));
    await waitFor(() =>
      expect(listPiHeaderTemplates().templates.map((t) => t.name)).toContain(
        name,
      ),
    );
  };

  await create("Alpha");
  await create("Beta");

  fireEvent.click(
    within(screen.getAllByRole("listitem")[0]).getByRole("button", {
      name: "common.edit",
    }),
  );
  fireEvent.change(nameInput(), { target: { value: "BETA" } });
  fireEvent.click(screen.getByRole("button", { name: "common.save" }));
  expect(await screen.findByRole("alert")).toHaveTextContent(
    "pi.headerTemplates.errors.nameDuplicate",
  );
  fireEvent.click(screen.getByRole("button", { name: "common.cancel" }));

  fireEvent.click(
    within(screen.getAllByRole("listitem")[0]).getByRole("button", {
      name: "common.edit",
    }),
  );
  fireEvent.change(nameInput(), { target: { value: "Alpha renamed" } });
  fireEvent.click(screen.getByRole("button", { name: "common.save" }));
  await waitFor(() =>
    expect(listPiHeaderTemplates().templates.map((t) => t.name)).toEqual([
      "Alpha renamed",
      "Beta",
    ]),
  );
});

it("deletes a template without rewriting an already applied provider draft", async () => {
  const onSave = vi.fn().mockResolvedValue(undefined);
  render(
    <PiProviderFormPanel
      open
      onOpenChange={() => {}}
      existingKeys={[]}
      onSave={onSave}
    />,
  );
  await openManage();
  fireEvent.click(
    screen.getByRole("button", { name: "pi.headerTemplates.new" }),
  );
  fireEvent.change(nameInput(), { target: { value: "Temp" } });
  fireEvent.change(rowName(1), { target: { value: "X-Temp" } });
  fireEvent.change(rowValue(1), { target: { value: "1" } });
  fireEvent.click(screen.getByRole("button", { name: "common.save" }));
  await waitFor(() =>
    expect(listPiHeaderTemplates().templates).toHaveLength(1),
  );

  // 关闭管理弹窗，应用模板到草稿
  fireEvent.click(screen.getByRole("button", { name: "common.close" }));
  await openMenu();
  fireEvent.click(await screen.findByRole("menuitem", { name: "Temp" }));
  expect(await screen.findByDisplayValue("X-Temp")).toBeInTheDocument();

  // 删除模板后草稿不变
  await openManage();
  fireEvent.click(screen.getByRole("button", { name: "common.delete" }));
  fireEvent.click(
    await screen.findByRole("button", { name: "common.confirm" }),
  );
  await waitFor(() =>
    expect(listPiHeaderTemplates().templates).toHaveLength(0),
  );
  fireEvent.click(screen.getByRole("button", { name: "common.close" }));
  expect(screen.getByDisplayValue("X-Temp")).toBeInTheDocument();
});

it("parses pasted headers by first colon and reports a missing colon line", async () => {
  render(
    <PiProviderFormPanel
      open
      onOpenChange={() => {}}
      existingKeys={[]}
      onSave={vi.fn()}
    />,
  );
  await openManage();
  fireEvent.click(
    screen.getByRole("button", { name: "pi.headerTemplates.new" }),
  );

  const paste = screen.getByLabelText(
    "pi.headerTemplates.paste",
  ) as HTMLTextAreaElement;
  fireEvent.change(paste, {
    target: { value: "# note\nUser-Agent: a:b:c\n\nAccept: application/json" },
  });
  fireEvent.click(
    screen.getByRole("button", { name: "pi.headerTemplates.pasteApply" }),
  );
  await waitFor(() =>
    expect(screen.getByDisplayValue("a:b:c")).toBeInTheDocument(),
  );
  expect(screen.getByDisplayValue("application/json")).toBeInTheDocument();

  fireEvent.change(paste, { target: { value: "Accept: ok\nbroken line" } });
  fireEvent.click(
    screen.getByRole("button", { name: "pi.headerTemplates.pasteApply" }),
  );
  expect(await screen.findByRole("alert")).toHaveTextContent(
    "pi.headerTemplates.errors.headerNameInvalid",
  );
});

it("refuses credential and transport headers without leaking values", async () => {
  render(
    <PiProviderFormPanel
      open
      onOpenChange={() => {}}
      existingKeys={[]}
      onSave={vi.fn()}
    />,
  );
  await openManage();
  fireEvent.click(
    screen.getByRole("button", { name: "pi.headerTemplates.new" }),
  );
  fireEvent.change(nameInput(), { target: { value: "Leaky" } });
  fireEvent.change(rowName(1), { target: { value: "Authorization" } });
  fireEvent.change(rowValue(1), { target: { value: "Bearer super-secret" } });
  fireEvent.click(screen.getByRole("button", { name: "common.save" }));

  const alert = await screen.findByRole("alert");
  expect(alert).toHaveTextContent("pi.headerTemplates.errors.headerForbidden");
  expect(alert.textContent).not.toContain("super-secret");
  expect(listPiHeaderTemplates().templates).toHaveLength(0);
});

it("keeps the draft and reports failure when the template store is broken", async () => {
  setPiHeaderTemplatesBroken("unreadable");
  render(
    <PiProviderFormPanel
      open
      onOpenChange={() => {}}
      existingKeys={[]}
      onSave={vi.fn()}
    />,
  );
  await openManage();
  expect(await screen.findByRole("alert")).toHaveTextContent(
    "pi.headerTemplates.broken",
  );
  expect(
    screen.getByRole("button", { name: "pi.headerTemplates.new" }),
  ).toBeDisabled();
});

it("saves the current provider headers as a template", async () => {
  const rows: PiHeaderRow[] = [{ id: "1", name: "X-Current", value: "kept" }];
  render(<PiHeadersEditor rows={rows} onChange={vi.fn()} />);
  await openManage();
  fireEvent.click(
    screen.getByRole("button", { name: "pi.headerTemplates.saveAsCurrent" }),
  );
  fireEvent.change(nameInput(), { target: { value: "From draft" } });
  fireEvent.click(screen.getByRole("button", { name: "common.save" }));
  await waitFor(() =>
    expect(listPiHeaderTemplates().templates).toEqual([
      { name: "From draft", headers: { "X-Current": "kept" } },
    ]),
  );
});

describe("管理模板弹窗层级（082 同因回归）", () => {
  it("由 FullScreenPanel(z-60) 内打开时，管理弹窗及其删除确认都高于面板", async () => {
    render(
      <PiProviderFormPanel
        open
        onOpenChange={() => {}}
        existingKeys={[]}
        onSave={vi.fn()}
      />,
    );

    await openManage();
    const dialog = screen.getByRole("dialog");
    // 低于 FullScreenPanel(z-60) 会让 Radix 夺走滚动/焦点锁却不可见 → 面板假死
    expect(dialog.className).toContain("z-[110]");

    // 建一个模板后才能点删除
    fireEvent.click(
      screen.getByRole("button", { name: "pi.headerTemplates.new" }),
    );
    fireEvent.change(nameInput(), { target: { value: "Layer" } });
    fireEvent.change(rowName(1), { target: { value: "Accept" } });
    fireEvent.change(rowValue(1), { target: { value: "application/json" } });
    fireEvent.click(screen.getByRole("button", { name: "common.save" }));
    await waitFor(() =>
      expect(listPiHeaderTemplates().templates).toHaveLength(1),
    );

    fireEvent.click(screen.getByRole("button", { name: "common.delete" }));
    const confirm = await screen.findByRole("dialog", { name: /deleteTitle/i });
    expect(confirm.className).toContain("z-[110]");
  });
});
