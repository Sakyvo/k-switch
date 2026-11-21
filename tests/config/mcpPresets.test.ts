import { describe, expect, it } from "vitest";

import { mcpPresets } from "@/config/mcpPresets";
import zh from "@/i18n/locales/zh.json";
import en from "@/i18n/locales/en.json";
import ja from "@/i18n/locales/ja.json";

describe("mcpPresets 契约（096）", () => {
  it("药丸集合与顺序：fetch → context7 → server-sequential-thinking", () => {
    expect(mcpPresets.map((p) => p.id)).toEqual([
      "fetch",
      "context7",
      "server-sequential-thinking",
    ]);
  });

  it("sequential-thinking 预设 id 与 npm 包名对齐", () => {
    const preset = mcpPresets.find(
      (p) => p.id === "server-sequential-thinking",
    );
    expect(preset).toBeDefined();
    expect(preset!.name).toBe(
      "@modelcontextprotocol/server-sequential-thinking",
    );
    // stdio 命令指向该包（平台包装随 isWindows，参数中必含包名）
    expect(JSON.stringify(preset!.server)).toContain(
      "server-sequential-thinking",
    );
  });

  it("time / memory 预设已移除", () => {
    expect(mcpPresets.some((p) => p.id === "time")).toBe(false);
    expect(mcpPresets.some((p) => p.id === "memory")).toBe(false);
  });

  it("每个预设在三种语言都有 description 键，且无 time/memory 残留", () => {
    for (const locale of [zh, en, ja]) {
      const presets = (locale as any).mcp.presets as Record<string, unknown>;
      for (const preset of mcpPresets) {
        const entry = presets[preset.id] as { description?: string };
        expect(entry, `${preset.id} missing description`).toBeDefined();
        expect(entry.description).toBeTruthy();
      }
      expect(presets.time).toBeUndefined();
      expect(presets.memory).toBeUndefined();
      expect(presets["sequential-thinking"]).toBeUndefined();
    }
  });
});
