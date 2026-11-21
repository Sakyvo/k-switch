import { readFileSync } from "node:fs";
import { resolve } from "node:path";

import { describe, expect, it } from "vitest";

const read = (p: string) => readFileSync(resolve(p), "utf8");

describe("提示词管理磁盘来源（114）", () => {
  it("不再渲染 diskSourceTitle 堆头，仅保留路径行", () => {
    const src = read("src/components/prompts/PromptPanel.tsx");
    expect(src).not.toContain('t("prompts.diskSourceTitle")');
    expect(src).toContain("{path}");
  });

  it("三语不再保留已移除的 diskSourceTitle 键", () => {
    for (const loc of ["zh", "en", "ja"]) {
      const json = JSON.parse(
        readFileSync(resolve(`src/i18n/locales/${loc}.json`), "utf8"),
      ) as { prompts?: Record<string, unknown> };
      expect(json.prompts?.diskSourceTitle, loc).toBeUndefined();
    }
  });
});
