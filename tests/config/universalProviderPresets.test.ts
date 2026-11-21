import { describe, expect, it } from "vitest";
import {
  createUniversalProviderFromPreset,
  universalProviderPresets,
} from "@/config/universalProviderPresets";

describe("createUniversalProviderFromPreset", () => {
  it("initializes a new unified Codex branch with the Lite runtime model", () => {
    const provider = createUniversalProviderFromPreset(
      universalProviderPresets[0],
      "provider-1",
      "https://example.com",
      "secret",
    );

    expect(provider.models.codex?.model).toBe("gpt-6-astra");
  });
});
