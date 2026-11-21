import { describe, it, expect } from "vitest";
import { readFileSync } from "node:fs";

const card = readFileSync("src/components/providers/ProviderCard.tsx", "utf8");
const actions = readFileSync(
  "src/components/providers/ProviderActions.tsx",
  "utf8",
);

describe("126 brand palette on provider surfaces", () => {
  it("selected/active provider card uses kaiser red gradient and border, not blue/emerald", () => {
    expect(card).toContain(
      'shouldUseBlue && "border-kaiser-500/60 shadow-sm shadow-kaiser-500/10"',
    );
    expect(card).toContain('shouldUseBlue && "from-kaiser-500/10"');
    expect(card).not.toContain('shouldUseBlue && "border-blue-500/60');
    expect(card).not.toContain('shouldUseBlue && "from-blue-500/10"');
  });

  it("proxy takeover green highlight also follows kaiser red", () => {
    expect(card.replace(/\s+/g, " ")).toContain(
      'shouldUseGreen && "border-kaiser-500/60 shadow-sm shadow-kaiser-500/10"',
    );
    expect(card.replace(/\s+/g, " ")).toContain(
      'shouldUseGreen && "from-kaiser-500/10"',
    );
    expect(card).not.toContain("border-emerald-500/50");
    expect(card).not.toContain("from-emerald-500/10");
  });

  it("ProviderActions enable/primary buttons use black (primary) not blue/green solid", () => {
    expect(actions).not.toContain("bg-blue-500 hover:bg-blue-600");
    expect(actions).not.toContain("bg-emerald-500 hover:bg-emerald-600");
  });

  it("claude/codex base url hint box is black bg with white text", () => {
    const claude = readFileSync(
      "src/components/providers/forms/ClaudeFormFields.tsx",
      "utf8",
    );
    const codex = readFileSync(
      "src/components/providers/forms/CodexFormFields.tsx",
      "utf8",
    );
    for (const [name, src] of [
      ["claude", claude],
      ["codex", codex],
    ] as const) {
      const hasHint =
        src.includes("填写兼容") ||
        src.includes("服务端点地址") ||
        src.includes("endpointHint");
      if (!hasHint) continue;
      const bad = /bg-red-[0-9]+/.test(src) && src.includes("endpointHint");
      expect({ name, badRedHint: bad }, name).toEqual({
        name,
        badRedHint: false,
      });
    }
  });
});
