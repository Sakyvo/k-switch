import { readFileSync } from "node:fs";
import { resolve } from "node:path";

import { describe, expect, it } from "vitest";

const read = (p: string) => readFileSync(resolve(p), "utf8");

describe("编辑图标统一（112）", () => {
  it("claude/codex/pi 卡片编辑按钮同为 SquarePen（带方框画笔）", () => {
    const actions = read("src/components/providers/ProviderActions.tsx");
    const pi = read("src/components/pi/SortablePiProviderCard.tsx");
    expect(actions).toContain("<SquarePen");
    expect(pi).toContain("<SquarePen");
    expect(actions).not.toMatch(/<Edit\s/);
    expect(pi).not.toContain("<Pencil ");
  });
});
