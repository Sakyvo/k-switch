import { readFile } from "node:fs/promises";
import path from "node:path";
import { describe, expect, it } from "vitest";

const root = path.resolve(__dirname, "../../..");

const readSrc = (relativePath: string) =>
  readFile(path.join(root, relativePath), "utf8");

/** 从源文件里抽一个具名组件的 forwardRef 类名片段 */
const sectionOf = (source: string, exportName: string): string => {
  const start = source.indexOf(`const ${exportName}`);
  expect(start, `未找到组件 ${exportName}`).toBeGreaterThan(-1);
  const end = source.indexOf(`${exportName}.displayName`, start);
  return source.slice(start, end === -1 ? start + 800 : end);
};

describe("097 下拉样式统一:触发器与选项 hover 为手型光标", () => {
  it("Select Trigger/Item 使用 cursor-pointer", async () => {
    const source = await readSrc("src/components/ui/select.tsx");
    expect(sectionOf(source, "SelectTrigger")).toContain("cursor-pointer");
    const item = sectionOf(source, "SelectItem");
    expect(item).toContain("cursor-pointer");
    expect(item).not.toContain("cursor-default");
  });

  it("DropdownMenu Trigger/Item 使用 cursor-pointer", async () => {
    const source = await readSrc("src/components/ui/dropdown-menu.tsx");
    const item = sectionOf(source, "DropdownMenuItem");
    expect(item).toContain("cursor-pointer");
    expect(item).not.toContain("cursor-default");
    const checkItem = sectionOf(source, "DropdownMenuCheckboxItem");
    expect(checkItem).toContain("cursor-pointer");
  });

  it("Popover 触发器使用 cursor-pointer", async () => {
    const source = await readSrc("src/components/ui/popover.tsx");
    expect(source).toContain("cursor-pointer");
  });
});
