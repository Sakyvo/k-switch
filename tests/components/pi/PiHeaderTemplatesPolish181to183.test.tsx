import fs from "node:fs";
import path from "node:path";

import {
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from "@testing-library/react";
import { beforeAll, beforeEach, describe, expect, it, vi } from "vitest";

import { PiHeadersEditor } from "@/components/pi/PiHeadersEditor";
import { PiProviderFormPanel } from "@/components/pi/PiProviderFormPanel";
import {
  listPiHeaderTemplates,
  resetPiHeaderTemplates,
  setPiHeaderTemplatesBroken,
  setPiHeaderTemplatesDeleteFailure,
} from "../../msw/state";

beforeAll(() => {
  HTMLElement.prototype.scrollIntoView ??= vi.fn();
  HTMLElement.prototype.hasPointerCapture ??= () => false;
});

beforeEach(() => {
  resetPiHeaderTemplates();
});

const root = process.cwd();
const locale = (name: string) =>
  JSON.parse(
    fs.readFileSync(
      path.join(root, "src", "i18n", "locales", `${name}.json`),
      "utf8",
    ),
  ) as { pi: { headerTemplates: Record<string, string> } };

async function openManage() {
  fireEvent.keyDown(
    screen.getByRole("button", { name: "pi.headerTemplates.apply" }),
    { key: "Enter" },
  );
  fireEvent.click(
    await screen.findByRole("menuitem", {
      name: "pi.headerTemplates.manage",
    }),
  );
  return screen.findByText("pi.headerTemplates.manageTitle");
}

const dlg = () => within(screen.getByRole("dialog"));
const nameInput = () =>
  dlg().getByLabelText("pi.headerTemplates.nameLabel") as HTMLInputElement;
const rowName = (index: number) =>
  dlg().getByLabelText(`pi.headerTemplates.name ${index}`) as HTMLInputElement;
const rowValue = (index: number) =>
  dlg().getByLabelText(`pi.headerTemplates.value ${index}`) as HTMLInputElement;

async function seedTemplate(name: string, header: string, value: string) {
  fireEvent.click(
    dlg().getByRole("button", { name: "pi.headerTemplates.new" }),
  );
  fireEvent.change(nameInput(), { target: { value: name } });
  fireEvent.change(rowName(1), { target: { value: header } });
  fireEvent.change(rowValue(1), { target: { value: value } });
  fireEvent.click(dlg().getByRole("button", { name: "common.save" }));
  await waitFor(() =>
    expect(listPiHeaderTemplates().templates.map((t) => t.name)).toContain(
      name,
    ),
  );
}

describe("181 弹窗骨架与单一操作轴", () => {
  it("标题三语均为「自定义模板」语义，不再自称请求头模板", () => {
    expect(locale("zh").pi.headerTemplates.manageTitle).toBe("自定义模板");
    expect(locale("en").pi.headerTemplates.manageTitle).toBe(
      "Custom templates",
    );
    expect(locale("ja").pi.headerTemplates.manageTitle).toBe(
      "カスタムテンプレート",
    );
  });

  it("正文有 px-6 内边距并成为唯一滚动区", async () => {
    render(
      <PiProviderFormPanel
        open
        onOpenChange={() => {}}
        existingKeys={[]}
        onSave={vi.fn()}
      />,
    );
    await openManage();

    const body = document.querySelector("[data-pi-template-body]");
    expect(body).not.toBeNull();
    expect(body!.className).toContain("px-6");
    expect(body!.className).toContain("overflow-y-auto");
    expect(body!.className).toContain("flex-1");
    expect(body!.className).toContain("min-h-0");

    // 标题所在头部同样是 px-6，正文不得比标题左移
    const header = screen
      .getByText("pi.headerTemplates.manageTitle")
      .closest("div");
    expect(header!.className).toContain("px-6");
  });

  it("新建、另存、关闭同处底部一条操作轴", async () => {
    render(
      <PiProviderFormPanel
        open
        onOpenChange={() => {}}
        existingKeys={[]}
        onSave={vi.fn()}
      />,
    );
    await openManage();

    const create = screen.getByRole("button", {
      name: "pi.headerTemplates.new",
    });
    const saveAs = screen.getByRole("button", {
      name: "pi.headerTemplates.saveAsCurrent",
    });
    const close = dlg().getByRole("button", { name: "common.close" });

    const axis = create.closest("div")!.parentElement!;
    expect(axis.contains(saveAs)).toBe(true);
    expect(axis.contains(close)).toBe(true);
    expect(axis.className).toContain("border-t");
  });

  it("列表行操作是带 aria-label 与 title 的图标按钮，不含文字标签", async () => {
    render(
      <PiProviderFormPanel
        open
        onOpenChange={() => {}}
        existingKeys={[]}
        onSave={vi.fn()}
      />,
    );
    await openManage();
    await seedTemplate("Icon", "Accept", "application/json");

    for (const name of [
      "common.edit",
      "pi.headerTemplates.copy",
      "common.delete",
    ]) {
      const button = screen.getByRole("button", { name });
      expect(button.getAttribute("title")).toBe(name);
      expect(button.textContent?.trim()).toBe("");
      expect(button.querySelector("svg")).not.toBeNull();
    }
  });

  it("列表行显示条目数", async () => {
    render(
      <PiProviderFormPanel
        open
        onOpenChange={() => {}}
        existingKeys={[]}
        onSave={vi.fn()}
      />,
    );
    await openManage();
    await seedTemplate("Counted", "Accept", "application/json");

    expect(dlg().getByText("pi.headerTemplates.itemCount")).toBeInTheDocument();
  });

  it("空状态居中且只有一处新建入口", async () => {
    render(
      <PiProviderFormPanel
        open
        onOpenChange={() => {}}
        existingKeys={[]}
        onSave={vi.fn()}
      />,
    );
    await openManage();

    const empty = dlg().getByText("pi.headerTemplates.empty");
    expect(empty.className).toContain("text-center");
    // 空态里不再重复放「新建模板」，底部轴是唯一入口
    expect(
      dlg().getAllByRole("button", { name: "pi.headerTemplates.new" }),
    ).toHaveLength(1);
  });
});

describe("182 键值行栅格与列标题", () => {
  it("编辑态有列标题行，且栅格为 w-1/3 + flex-1 + h-8 w-8", async () => {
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
      dlg().getByRole("button", { name: "pi.headerTemplates.new" }),
    );

    // 列标题复用既有头名称/值文案（此时不再只是 aria-label）
    expect(
      dlg().getByText("pi.headerTemplates.name", { selector: "span" }),
    ).toBeInTheDocument();
    expect(
      dlg().getByText("pi.headerTemplates.value", { selector: "span" }),
    ).toBeInTheDocument();

    expect(rowName(1).className).toContain("w-1/3");
    expect(rowValue(1).className).toContain("flex-1");

    const rowDelete = screen.getByRole("button", {
      name: `common.delete 1`,
    });
    expect(rowDelete.className).toContain("h-8");
    expect(rowDelete.className).toContain("w-8");
    // 删除动作一律图标，不再出现 × 字符
    expect(rowDelete.textContent?.trim()).toBe("");
    expect(rowDelete.querySelector("svg")).not.toBeNull();
  });

  it("键值行无内层嵌套滚动，正文是唯一滚动区", async () => {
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
      dlg().getByRole("button", { name: "pi.headerTemplates.new" }),
    );

    const body = document.querySelector("[data-pi-template-body]");
    expect(body!.querySelector(".max-h-64")).toBeNull();
    expect(body!.querySelectorAll(".overflow-y-auto")).toHaveLength(0);
  });

  it("粘贴区按钮右对齐，与底部操作轴同侧", async () => {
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
      dlg().getByRole("button", { name: "pi.headerTemplates.new" }),
    );

    const apply = screen.getByRole("button", {
      name: "pi.headerTemplates.pasteApply",
    });
    expect(apply.parentElement!.className).toContain("justify-end");
  });

  it("保存前过滤头名与值同时为空的空白行", async () => {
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
      dlg().getByRole("button", { name: "pi.headerTemplates.new" }),
    );
    fireEvent.change(nameInput(), { target: { value: "Blankish" } });
    fireEvent.change(rowName(1), { target: { value: "Accept" } });
    fireEvent.change(rowValue(1), { target: { value: "application/json" } });
    // 再追加一行完全空白的行
    fireEvent.click(dlg().getByRole("button", { name: "common.add" }));
    fireEvent.click(dlg().getByRole("button", { name: "common.save" }));

    await waitFor(() =>
      expect(listPiHeaderTemplates().templates).toEqual([
        { name: "Blankish", headers: { Accept: "application/json" } },
      ]),
    );
  });

  it("只有值没有头名时仍交后端报错，不静默丢弃", async () => {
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
      dlg().getByRole("button", { name: "pi.headerTemplates.new" }),
    );
    fireEvent.change(nameInput(), { target: { value: "Half" } });
    fireEvent.change(rowValue(1), { target: { value: "orphan-value" } });
    fireEvent.click(dlg().getByRole("button", { name: "common.save" }));

    expect(await screen.findByRole("alert")).toHaveTextContent(
      "pi.headerTemplates.errors",
    );
    expect(listPiHeaderTemplates().templates).toHaveLength(0);
  });

  it("供应商表单内行内编辑器使用同一栅格与列标题", () => {
    render(
      <PiHeadersEditor
        rows={[{ id: "1", name: "Accept", value: "text/plain" }]}
        onChange={vi.fn()}
      />,
    );

    expect(
      screen.getByText("pi.headerTemplates.name", { selector: "span" }),
    ).toBeInTheDocument();
    expect(
      screen.getByLabelText("pi.headerTemplates.name 1").className,
    ).toContain("w-1/3");
    const rowDelete = screen.getByRole("button", { name: `common.delete 1` });
    expect(rowDelete.textContent?.trim()).toBe("");
    expect(rowDelete.querySelector("svg")).not.toBeNull();
  });
});

describe("183 错误可见性", () => {
  it("列表态删除失败时出现可见错误，不再静默", async () => {
    render(
      <PiProviderFormPanel
        open
        onOpenChange={() => {}}
        existingKeys={[]}
        onSave={vi.fn()}
      />,
    );
    await openManage();
    await seedTemplate("Doomed", "Accept", "application/json");

    setPiHeaderTemplatesDeleteFailure("generic");
    fireEvent.click(dlg().getByRole("button", { name: "common.delete" }));
    fireEvent.click(
      await screen.findByRole("button", { name: "common.confirm" }),
    );

    const alert = await screen.findByRole("alert");
    expect(alert).toHaveTextContent("pi.headerTemplates.errors.generic");
    // 失败后模板仍在
    expect(listPiHeaderTemplates().templates).toHaveLength(1);
  });

  it("编辑态保存失败时错误同样可见，且草稿保留", async () => {
    render(
      <PiProviderFormPanel
        open
        onOpenChange={() => {}}
        existingKeys={[]}
        onSave={vi.fn()}
      />,
    );
    await openManage();
    await seedTemplate("Alpha", "Accept", "application/json");

    fireEvent.click(
      dlg().getByRole("button", { name: "pi.headerTemplates.new" }),
    );
    fireEvent.change(nameInput(), { target: { value: "ALPHA" } });
    fireEvent.change(rowName(1), { target: { value: "Accept" } });
    fireEvent.change(rowValue(1), { target: { value: "text/plain" } });
    fireEvent.click(dlg().getByRole("button", { name: "common.save" }));

    const alert = await screen.findByRole("alert");
    expect(alert).toHaveTextContent("pi.headerTemplates.errors.nameDuplicate");
    // 草稿仍在，名称输入未丢失
    expect(nameInput().value).toBe("ALPHA");
  });

  it("错误消息只含行号与头名语义，不回显请求头的值", async () => {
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
      dlg().getByRole("button", { name: "pi.headerTemplates.new" }),
    );
    fireEvent.change(nameInput(), { target: { value: "Leaky2" } });
    fireEvent.change(rowName(1), { target: { value: "Cookie" } });
    fireEvent.change(rowValue(1), { target: { value: "session=topsecret" } });
    fireEvent.click(dlg().getByRole("button", { name: "common.save" }));

    const alert = await screen.findByRole("alert");
    expect(alert.textContent).not.toContain("topsecret");
  });

  it("模板库损坏提示仍可见且新建被禁用", async () => {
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
      dlg().getByRole("button", { name: "pi.headerTemplates.new" }),
    ).toBeDisabled();
  });
});

describe("182 焦点与行序稳定性", () => {
  it("连续输入头名不失焦，删除中间行后其余行保持内容与顺序", async () => {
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
      dlg().getByRole("button", { name: "pi.headerTemplates.new" }),
    );
    fireEvent.change(nameInput(), { target: { value: "Stable" } });

    // 建三行
    fireEvent.change(rowName(1), { target: { value: "A" } });
    fireEvent.change(rowValue(1), { target: { value: "1" } });
    fireEvent.click(dlg().getByRole("button", { name: "common.add" }));
    fireEvent.change(rowName(2), { target: { value: "B" } });
    fireEvent.change(rowValue(2), { target: { value: "2" } });
    fireEvent.click(dlg().getByRole("button", { name: "common.add" }));
    fireEvent.change(rowName(3), { target: { value: "C" } });
    fireEvent.change(rowValue(3), { target: { value: "3" } });

    // 逐字符连续输入，每步后仍持有光标
    const target = rowName(2);
    target.focus();
    for (const ch of "BCD") {
      fireEvent.change(target, { target: { value: target.value + ch } });
      expect(document.activeElement).toBe(rowName(2));
    }

    // 删除中间行，其余行内容与顺序不变
    fireEvent.click(dlg().getByRole("button", { name: "common.delete 2" }));
    expect(dlg().getByLabelText("pi.headerTemplates.name 1")).toHaveProperty(
      "value",
      "A",
    );
    expect(dlg().getByLabelText("pi.headerTemplates.name 2")).toHaveProperty(
      "value",
      "C",
    );
    expect(dlg().getByLabelText("pi.headerTemplates.value 2")).toHaveProperty(
      "value",
      "3",
    );
  });
});

describe("183 错误滚动到可见", () => {
  it("错误出现时调用 scrollIntoView，避免落在滚动区外", async () => {
    const spy = vi.spyOn(HTMLElement.prototype, "scrollIntoView");
    spy.mockClear();

    render(
      <PiProviderFormPanel
        open
        onOpenChange={() => {}}
        existingKeys={[]}
        onSave={vi.fn()}
      />,
    );
    await openManage();
    await seedTemplate("Scroll", "Accept", "application/json");

    setPiHeaderTemplatesDeleteFailure("generic");
    fireEvent.click(dlg().getByRole("button", { name: "common.delete" }));
    fireEvent.click(
      await screen.findByRole("button", { name: "common.confirm" }),
    );

    await screen.findByRole("alert");
    await waitFor(() => expect(spy).toHaveBeenCalled());
    spy.mockRestore();
  });
});
