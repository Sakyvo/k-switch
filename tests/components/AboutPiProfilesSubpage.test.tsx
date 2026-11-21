import { readFileSync } from "node:fs";
import { resolve } from "node:path";

import { describe, expect, it } from "vitest";

const read = (p: string) => readFileSync(resolve(p), "utf8");

describe("关于页 pi 填入表转按钮 + 子页（119）", () => {
  it("关于页不再直接渲染表格，改为按钮入口", () => {
    const about = read("src/components/settings/AboutSection.tsx");
    expect(about).not.toMatch(/<table\b/);
    expect(about).toContain("<PiModelProfilesEntry");

    const entry = read("src/components/settings/PiModelProfilesEntry.tsx");
    expect(entry).toContain("settings.aboutLite.piProfilesOpen");
    expect(entry).toContain("<FullScreenPanel");
  });

  it("子页用目录快照作为解析源（ADR 0015）", () => {
    const entry = read("src/components/settings/PiModelProfilesEntry.tsx");
    expect(entry).toContain("getPiModelProfilesSnapshot");
    expect(entry).toContain("parsePiModelProfiles");
  });
});
