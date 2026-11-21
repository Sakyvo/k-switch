import { readFileSync } from "node:fs";
import { resolve } from "node:path";

import { describe, expect, it } from "vitest";

describe("主窗口默认尺寸（109）", () => {
  const conf = JSON.parse(
    readFileSync(resolve("src-tauri/tauri.conf.json"), "utf8"),
  ) as {
    app: {
      windows: Array<{
        label: string;
        width: number;
        height: number;
        minWidth: number;
        minHeight: number;
      }>;
    };
  };
  const main = conf.app.windows.find((w) => w.label === "main")!;

  it("默认 1030x780，下限 940x640", () => {
    expect(main.width).toBe(1030);
    expect(main.height).toBe(780);
    expect(main.minWidth).toBe(940);
    expect(main.minHeight).toBe(640);
  });

  it("下限不超过默认尺寸", () => {
    expect(main.minWidth).toBeLessThanOrEqual(main.width);
    expect(main.minHeight).toBeLessThanOrEqual(main.height);
  });
});
