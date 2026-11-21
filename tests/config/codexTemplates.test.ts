import { describe, expect, it } from "vitest";
import { getCodexCustomTemplate } from "@/config/codexTemplates";

describe("getCodexCustomTemplate", () => {
  it("initializes a new custom provider with the Lite runtime model", () => {
    const template = getCodexCustomTemplate();

    expect(template.config).toMatch(/^model = "gpt-6-astra"$/m);
  });
});
