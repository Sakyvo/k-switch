// pi 供应商母配置 API（ADR 0008：磁盘真相直读直写）
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export interface PiProviderEntry {
  key: string;
  config: Record<string, unknown>;
  builtinInheritance: boolean;
  modelsCount: number;
}

export interface PiModelsSnapshot {
  path: string;
  state: "missing" | "loaded" | "broken";
  providers: PiProviderEntry[];
  broken?: { message: string; line: number; column: number };
}

export interface PiRawText {
  path: string;
  content: string;
  exists: boolean;
}

export interface PiWatchRegistration {
  watchId: number;
  snapshot: PiModelsSnapshot;
}

export const piApi = {
  getSnapshot: (): Promise<PiModelsSnapshot> =>
    invoke("pi_get_models_snapshot"),
  getRawText: (): Promise<PiRawText> => invoke("pi_get_raw_text"),
  saveRawText: (content: string): Promise<PiModelsSnapshot> =>
    invoke("pi_save_raw_text", { content }),
  watch: (): Promise<PiWatchRegistration> => invoke("pi_watch_models"),
  unwatch: (watchId: number): Promise<void> =>
    invoke("pi_unwatch_models", { watchId }),
  reorderProviders: (order: string[]): Promise<PiModelsSnapshot> =>
    invoke("pi_reorder_providers", { order }),
  saveProvider: (
    key: string,
    config: Record<string, unknown>,
    originalKey?: string,
  ): Promise<PiModelsSnapshot> =>
    invoke("pi_save_provider", {
      key,
      originalKey: originalKey ?? null,
      config,
    }),
  checkRename: (key: string): Promise<{ isDefaultProvider: boolean }> =>
    invoke("pi_check_rename", { key }),
  deleteProvider: (key: string): Promise<PiModelsSnapshot> =>
    invoke("pi_delete_provider", { key }),
  saveModel: (
    providerKey: string,
    model: Record<string, unknown>,
    originalModelId?: string,
  ): Promise<PiModelsSnapshot> =>
    invoke("pi_save_model", {
      providerKey,
      model,
      originalModelId: originalModelId ?? null,
    }),
  deleteModel: (
    providerKey: string,
    modelId: string,
  ): Promise<PiModelsSnapshot> =>
    invoke("pi_delete_model", { providerKey, modelId }),
  reorderModels: (
    providerKey: string,
    order: string[],
  ): Promise<PiModelsSnapshot> =>
    invoke("pi_reorder_models", { providerKey, order }),
  newModelDefaults: (modelId: string): Promise<Record<string, unknown>> =>
    invoke("pi_new_model_defaults", { modelId }),
  /** 画像判定：命中画像目录返回画像初值，未命中返回 null（重置默认用） */
  profileDefaults: (modelId: string): Promise<Record<string, unknown> | null> =>
    invoke("pi_model_profile_defaults", { modelId }),
  checkModel: (params: {
    baseUrl: string;
    apiKey: string;
    apiType: string;
    headers?: Record<string, unknown>;
    modelId: string;
  }): Promise<{
    status: string;
    success: boolean;
    message: string;
    responseTimeMs?: number;
    httpStatus?: number;
    modelUsed?: string;
    retryCount?: number;
  }> => invoke("pi_check_model", params),
  fetchModels: (
    baseUrl: string,
    apiKey: string,
    apiType: string,
    headers?: Record<string, string>,
  ): Promise<{ id: string; owned_by?: string | null }[]> =>
    invoke("pi_fetch_models", {
      baseUrl,
      apiKey,
      apiType,
      headers: headers ?? null,
    }),
  onModelsChanged: (callback: () => void): Promise<UnlistenFn> =>
    listen("pi-models-changed", callback),
};

/** 178：自定义请求头模板库（K Switch 私有数据，不属于 pi 母配置） */
export interface PiHeaderTemplateEntry {
  name: string;
  headers: Record<string, string>;
}

export interface PiHeaderTemplatesSnapshot {
  templates: PiHeaderTemplateEntry[];
  broken?: string | null;
}

export const piHeaderTemplatesApi = {
  list: (): Promise<PiHeaderTemplatesSnapshot> =>
    invoke("pi_header_templates_list"),
  upsert: (
    name: string,
    originalName: string | null,
    headers: Record<string, string>,
  ): Promise<PiHeaderTemplatesSnapshot> =>
    invoke("pi_header_templates_upsert", { name, originalName, headers }),
  remove: (name: string): Promise<PiHeaderTemplatesSnapshot> =>
    invoke("pi_header_templates_delete", { name }),
  parsePaste: (text: string): Promise<[string, string][]> =>
    invoke("pi_header_templates_parse_paste", { text }),
  validate: (
    name: string,
    headers: Record<string, string>,
    existingNames: string[] = [],
  ): Promise<void> =>
    invoke("pi_header_templates_validate", { name, headers, existingNames }),
};
