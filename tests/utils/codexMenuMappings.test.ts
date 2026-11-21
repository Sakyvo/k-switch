import { describe, expect, it } from "vitest";
import { buildCodexSettingsWithMenuMappings } from "@/utils/codexMenuMappings";

describe("buildCodexSettingsWithMenuMappings", () => {
  it("stores ordered pairs and initializes the base model from the first actual model", () => {
    const settings = buildCodexSettingsWithMenuMappings(
      { OPENAI_API_KEY: "secret" },
      'model_provider = "custom"\nmodel = "gpt-5.6-sol"\n',
      [
        { displayName: " gpt-5.6-sol ", model: " grok-4.5 " },
        { displayName: "gpt-5.5", model: "grok-4.3" },
        { displayName: "", model: "ignored" },
      ],
    );

    expect(settings.modelCatalog).toEqual({
      models: [
        { displayName: "gpt-5.6-sol", model: "grok-4.5" },
        { displayName: "gpt-5.5", model: "grok-4.3" },
      ],
    });
    expect(settings.config).toMatch(/^model = "grok-4\.5"$/m);
    expect(settings.config).toMatch(/^model_provider = "custom"$/m);
  });
});
