import type { CodexMenuMapping } from "@/types";
import { setCodexModelName } from "@/utils/providerConfigUtils";

export interface CodexSettingsWithMenuMappings {
  auth: Record<string, unknown>;
  config: string;
  modelCatalog?: { models: CodexMenuMapping[] };
}

export function normalizeCodexMenuMappings(
  mappings: CodexMenuMapping[],
): CodexMenuMapping[] {
  const seenModels = new Set<string>();

  return mappings.flatMap((mapping) => {
    const displayName = mapping.displayName.trim();
    const model = mapping.model.trim();
    if (!displayName || !model || seenModels.has(model)) return [];
    seenModels.add(model);
    return [{ displayName, model }];
  });
}

export function buildCodexSettingsWithMenuMappings(
  auth: Record<string, unknown>,
  config: string,
  mappings: CodexMenuMapping[],
): CodexSettingsWithMenuMappings {
  const models = normalizeCodexMenuMappings(mappings);
  if (models.length === 0) return { auth, config };

  return {
    auth,
    config: setCodexModelName(config, models[0].model),
    modelCatalog: { models },
  };
}
