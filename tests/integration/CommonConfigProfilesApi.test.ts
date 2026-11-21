import { describe, expect, it } from "vitest";
import { providersApi } from "@/lib/api";

describe("common-config profile Tauri boundary", () => {
  it.each(["default", "claude-default", "missing-profile"])(
    "rejects a Codex provider referencing invalid profile %s without saving it",
    async (profileId) => {
      const provider = {
        id: "invalid-profile-provider",
        name: "Invalid profile provider",
        settingsConfig: {
          auth: { OPENAI_API_KEY: "synthetic-provider-key" },
          config:
            'model_provider = "custom"\n[model_providers.custom]\nname = "custom"\nbase_url = "https://provider.invalid/v1"\nwire_api = "responses"',
        },
        meta: { commonConfigProfileId: profileId },
      };
      await expect(providersApi.add(provider, "codex")).rejects.toThrow(
        "Common-config profile does not exist for this application",
      );
      expect((await providersApi.getAll("codex"))[provider.id]).toBeUndefined();
    },
  );

  it("persists the Claude profile lifecycle and stable provider reference", async () => {
    const initial = await providersApi.getCommonConfigProfiles("claude");
    expect(initial).toEqual([
      expect.objectContaining({
        id: "claude-default",
        name: "default",
        content: '{"includeCoAuthoredBy":false}',
        isDefault: true,
      }),
    ]);

    const created = await providersApi.createCommonConfigProfile("claude");
    expect(created.name).toBe("new-config");
    const saved = await providersApi.saveCommonConfigProfile("claude", {
      id: created.id,
      name: "shared",
      content: '{"includeCoAuthoredBy":true}',
    });
    expect(saved.id).toBe(created.id);
    expect(saved.name).toBe("shared");

    await providersApi.setCommonConfigProfile("claude", "claude-1", created.id);
    expect(
      (await providersApi.getAll("claude"))["claude-1"].meta,
    ).toMatchObject({ commonConfigProfileId: created.id });

    await providersApi.setCommonConfigProfile("claude", "claude-1", null);
    expect(
      (await providersApi.getAll("claude"))["claude-1"].meta
        ?.commonConfigProfileId,
    ).toBeUndefined();
    await expect(
      providersApi.deleteCommonConfigProfile("claude", created.id),
    ).resolves.toBe(true);
    expect(
      (await providersApi.getCommonConfigProfiles("claude")).map(
        (profile) => profile.id,
      ),
    ).toEqual(["claude-default"]);
  });
});
