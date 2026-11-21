import { http, HttpResponse } from "msw";
import type { AppId } from "@/lib/api/types";
import type { McpServer, Provider, Settings } from "@/types";
import {
  addProvider,
  deleteProvider,
  deleteSession,
  getCurrentProviderId,
  getCommonConfigProfiles,
  getLiveProviderIds,
  getSessionMessages,
  getProviders,
  listProviders,
  listSessions,
  resetProviderState,
  listPiHeaderTemplates,
  upsertPiHeaderTemplate,
  removePiHeaderTemplate,
  parseMockPastedHeaders,
  validateMockTemplate,
  setCurrentProviderId,
  updateProvider,
  updateSortOrder,
  getSettings,
  setSettings,
  getMcpConfig,
  setMcpServerEnabled,
  upsertMcpServer,
  deleteMcpServer,
  getPromptSnapshot,
  getPiPromptSnapshot,
  savePiPromptSnapshot,
  nextPromptWatchId,
  savePromptSnapshot,
  setPromptDirty,
  createCommonConfigProfile,
  saveCommonConfigProfile,
  deleteCommonConfigProfile,
  setProviderCommonConfigProfile,
  getNewProviderCommonConfigPolicy,
  setNewProviderCommonConfigPolicy,
  getCodexDefaultModel,
  setCodexDefaultModel,
  getStreamCheckConfigState,
  setStreamCheckConfigState,
  getSkillVariants,
  getMcpVariants,
  setSkillVariants,
  setMcpVariants,
} from "./state";

const TAURI_ENDPOINT = "http://tauri.local";

const withJson = async <T>(request: Request): Promise<T> => {
  try {
    const body = await request.text();
    if (!body) return {} as T;
    return JSON.parse(body) as T;
  } catch {
    return {} as T;
  }
};

const success = <T>(payload: T) => HttpResponse.json(payload as any);

const extractClaudeCommonConfig = (settingsConfig: string) => {
  const config = JSON.parse(settingsConfig) as Record<string, unknown>;
  const env = config.env;

  if (env && typeof env === "object" && !Array.isArray(env)) {
    const envConfig = env as Record<string, unknown>;
    for (const key of [
      "ANTHROPIC_API_KEY",
      "ANTHROPIC_AUTH_TOKEN",
      "ANTHROPIC_MODEL",
      "ANTHROPIC_REASONING_MODEL",
      "ANTHROPIC_DEFAULT_FABLE_MODEL",
      "ANTHROPIC_DEFAULT_FABLE_MODEL_NAME",
      "ANTHROPIC_DEFAULT_OPUS_MODEL",
      "ANTHROPIC_DEFAULT_OPUS_MODEL_NAME",
      "ANTHROPIC_DEFAULT_SONNET_MODEL",
      "ANTHROPIC_DEFAULT_SONNET_MODEL_NAME",
      "ANTHROPIC_DEFAULT_HAIKU_MODEL",
      "ANTHROPIC_DEFAULT_HAIKU_MODEL_NAME",
      "ANTHROPIC_BASE_URL",
    ]) {
      delete envConfig[key];
    }
    if (Object.keys(envConfig).length === 0) delete config.env;
  }

  delete config.apiBaseUrl;
  delete config.primaryModel;
  delete config.smallFastModel;
  return Object.keys(config).length === 0
    ? "{}"
    : JSON.stringify(config, null, 2);
};

export const handlers = [
  http.post(`${TAURI_ENDPOINT}/get_official_migration_preflight`, () =>
    success({ status: "notRequired", sources: [] }),
  ),
  http.post(`${TAURI_ENDPOINT}/get_official_migration_gate`, () =>
    success({ status: "notRequired", sources: [] }),
  ),
  http.post(`${TAURI_ENDPOINT}/get_migration_result`, () => success(false)),
  http.post(`${TAURI_ENDPOINT}/get_skills_migration_result`, () =>
    success(null),
  ),
  http.post(`${TAURI_ENDPOINT}/get_providers`, async ({ request }) => {
    const { app } = await withJson<{ app: AppId }>(request);
    return success(getProviders(app));
  }),

  // --- pi 供应商母配置快照（磁盘真相） ---
  http.post(`${TAURI_ENDPOINT}/pi_get_models_snapshot`, () =>
    success({
      path: "C:\\Users\\mock\\.pi\\agent\\models.json",
      state: "loaded",
      providers: [
        {
          key: "胖猫商店",
          config: {
            api: "openai-completions",
            baseUrl: "https://a.example/v1",
            models: [{ id: "m1" }],
          },
          builtinInheritance: false,
          modelsCount: 1,
        },
      ],
    }),
  ),
  http.post(`${TAURI_ENDPOINT}/pi_watch_models`, () => success({ watchId: 1 })),
  http.post(`${TAURI_ENDPOINT}/pi_unwatch_models`, () => success(null)),

  http.post(`${TAURI_ENDPOINT}/get_current_provider`, async ({ request }) => {
    const { app } = await withJson<{ app: AppId }>(request);
    return success(getCurrentProviderId(app));
  }),

  http.post(`${TAURI_ENDPOINT}/get_codex_default_model`, () =>
    success(getCodexDefaultModel()),
  ),

  http.post(
    `${TAURI_ENDPOINT}/set_codex_default_model`,
    async ({ request }) => {
      const { model } = await withJson<{ model: string }>(request);
      return success(setCodexDefaultModel(model));
    },
  ),

  http.post(
    `${TAURI_ENDPOINT}/get_common_config_profiles`,
    async ({ request }) => {
      const { app } = await withJson<{ app: AppId }>(request);
      return success(getCommonConfigProfiles(app));
    },
  ),

  http.post(
    `${TAURI_ENDPOINT}/create_common_config_profile`,
    async ({ request }) => {
      const { app } = await withJson<{ app: AppId }>(request);
      return success(createCommonConfigProfile(app));
    },
  ),

  http.post(
    `${TAURI_ENDPOINT}/save_common_config_profile`,
    async ({ request }) => {
      const { app, id, name, content } = await withJson<{
        app: AppId;
        id: string;
        name: string;
        content: string;
      }>(request);
      return success(saveCommonConfigProfile(app, id, name, content));
    },
  ),

  http.post(
    `${TAURI_ENDPOINT}/delete_common_config_profile`,
    async ({ request }) => {
      const { app, id } = await withJson<{ app: AppId; id: string }>(request);
      return success(deleteCommonConfigProfile(app, id));
    },
  ),

  http.post(
    `${TAURI_ENDPOINT}/set_provider_common_config_profile`,
    async ({ request }) => {
      const { app, providerId, profileId } = await withJson<{
        app: AppId;
        providerId: string;
        profileId: string | null;
      }>(request);
      return success(
        setProviderCommonConfigProfile(app, providerId, profileId),
      );
    },
  ),

  http.post(`${TAURI_ENDPOINT}/get_new_provider_common_config_policy`, () =>
    success(getNewProviderCommonConfigPolicy()),
  ),

  http.post(
    `${TAURI_ENDPOINT}/save_new_provider_common_config_policy`,
    async ({ request }) => {
      const { policy } = await withJson<{
        policy: import("@/types").NewProviderCommonConfigPolicy;
      }>(request);
      return success(setNewProviderCommonConfigPolicy(policy));
    },
  ),

  http.post(
    `${TAURI_ENDPOINT}/extract_common_config_snippet`,
    async ({ request }) => {
      const { appType, settingsConfig } = await withJson<{
        appType: AppId;
        settingsConfig?: string;
      }>(request);
      if (appType !== "claude" || !settingsConfig?.trim()) {
        return success("{}");
      }
      try {
        return success(extractClaudeCommonConfig(settingsConfig));
      } catch {
        return HttpResponse.text("Invalid JSON format", { status: 400 });
      }
    },
  ),

  http.post(
    `${TAURI_ENDPOINT}/update_providers_sort_order`,
    async ({ request }) => {
      const { updates = [], app } = await withJson<{
        updates: { id: string; sortIndex: number }[];
        app: AppId;
      }>(request);
      updateSortOrder(app, updates);
      return success(true);
    },
  ),

  http.post(`${TAURI_ENDPOINT}/update_tray_menu`, () => success(true)),

  http.post(`${TAURI_ENDPOINT}/read_global_prompt`, async ({ request }) => {
    const { app } = await withJson<{ app: AppId }>(request);
    return success(getPromptSnapshot(app));
  }),

  // pi 三文件提示词(ADR 0004 磁盘真相)
  http.post(`${TAURI_ENDPOINT}/pi_read_prompt`, async ({ request }) => {
    const { name } = await withJson<{ name: string }>(request);
    return success(getPiPromptSnapshot(name));
  }),

  http.post(`${TAURI_ENDPOINT}/pi_save_prompt`, async ({ request }) => {
    const { name, content } = await withJson<{ name: string; content: string }>(
      request,
    );
    return success(savePiPromptSnapshot(name, content));
  }),

  http.post(`${TAURI_ENDPOINT}/pi_watch_prompt`, async ({ request }) => {
    const { name } = await withJson<{ name: string }>(request);
    return success({
      watchId: nextPromptWatchId(),
      snapshot: getPiPromptSnapshot(name),
    });
  }),

  http.post(`${TAURI_ENDPOINT}/pi_unwatch_prompt`, () => success(null)),

  // --- 178: pi 请求头自定义模板库 ---
  http.post(`${TAURI_ENDPOINT}/pi_header_templates_list`, () =>
    success(listPiHeaderTemplates()),
  ),
  http.post(
    `${TAURI_ENDPOINT}/pi_header_templates_upsert`,
    async ({ request }) => {
      const { name, originalName, headers } = await withJson<{
        name: string;
        originalName: string | null;
        headers: Record<string, string>;
      }>(request);
      const result = upsertPiHeaderTemplate(name, originalName, headers);
      if (!result.ok) return new HttpResponse(result.code, { status: 400 });
      return success(result.snapshot);
    },
  ),
  http.post(
    `${TAURI_ENDPOINT}/pi_header_templates_delete`,
    async ({ request }) => {
      const { name } = await withJson<{ name: string }>(request);
      const result = removePiHeaderTemplate(name);
      if (!result.ok) return new HttpResponse(result.code, { status: 400 });
      return success(result.snapshot);
    },
  ),
  http.post(
    `${TAURI_ENDPOINT}/pi_header_templates_parse_paste`,
    async ({ request }) => {
      const { text } = await withJson<{ text: string }>(request);
      const result = parseMockPastedHeaders(text);
      if (!result.ok) return new HttpResponse(result.code, { status: 400 });
      return success(result.rows);
    },
  ),
  http.post(
    `${TAURI_ENDPOINT}/pi_header_templates_validate`,
    async ({ request }) => {
      const { name, headers, existingNames } = await withJson<{
        name: string;
        headers: Record<string, string>;
        existingNames?: string[];
      }>(request);
      const issue = validateMockTemplate(name, headers, existingNames ?? []);
      if (issue) return new HttpResponse(issue, { status: 400 });
      return success(null);
    },
  ),

  http.post(`${TAURI_ENDPOINT}/save_global_prompt`, async ({ request }) => {
    const { app, content } = await withJson<{ app: AppId; content: string }>(
      request,
    );
    return success(savePromptSnapshot(app, content));
  }),

  http.post(`${TAURI_ENDPOINT}/watch_global_prompt`, async ({ request }) => {
    const { appType } = await withJson<{ appType: AppId }>(request);
    return success({
      watchId: nextPromptWatchId(),
      snapshot: getPromptSnapshot(appType),
    });
  }),

  http.post(`${TAURI_ENDPOINT}/unwatch_global_prompt`, () => success(null)),

  http.post(
    `${TAURI_ENDPOINT}/set_global_prompt_dirty`,
    async ({ request }) => {
      const { dirty } = await withJson<{ dirty: boolean }>(request);
      setPromptDirty(dirty);
      return success(null);
    },
  ),

  http.post(`${TAURI_ENDPOINT}/confirm_global_prompt_exit`, () => {
    setPromptDirty(false);
    return success(null);
  }),

  http.post(`${TAURI_ENDPOINT}/get_opencode_live_provider_ids`, () =>
    success(getLiveProviderIds("opencode")),
  ),

  http.post(`${TAURI_ENDPOINT}/get_openclaw_live_provider_ids`, () =>
    success(getLiveProviderIds("openclaw")),
  ),

  http.post(`${TAURI_ENDPOINT}/get_openclaw_default_model`, () =>
    success({ primary: null, fallback: [] }),
  ),

  http.post(`${TAURI_ENDPOINT}/scan_openclaw_config_health`, () => success([])),

  http.post(`${TAURI_ENDPOINT}/switch_provider`, async ({ request }) => {
    const { id, app } = await withJson<{ id: string; app: AppId }>(request);
    const providers = listProviders(app);
    if (!providers[id]) {
      return HttpResponse.json(false, { status: 404 });
    }
    setCurrentProviderId(app, id);
    return success(true);
  }),

  http.post(`${TAURI_ENDPOINT}/add_provider`, async ({ request }) => {
    const { provider, app } = await withJson<{
      provider: Provider & { id?: string };
      app: AppId;
    }>(request);

    const profileId = provider.meta?.commonConfigProfileId;
    if (
      profileId != null &&
      !getCommonConfigProfiles(app).some((profile) => profile.id === profileId)
    ) {
      return HttpResponse.text(
        "Common-config profile does not exist for this application",
        { status: 400 },
      );
    }
    const newId = provider.id ?? `mock-${Date.now()}`;
    addProvider(app, { ...provider, id: newId });
    return success(true);
  }),

  http.post(`${TAURI_ENDPOINT}/update_provider`, async ({ request }) => {
    const { provider, app } = await withJson<{
      provider: Provider;
      app: AppId;
    }>(request);
    updateProvider(app, provider);
    return success(true);
  }),

  http.post(`${TAURI_ENDPOINT}/delete_provider`, async ({ request }) => {
    const { id, app } = await withJson<{ id: string; app: AppId }>(request);
    deleteProvider(app, id);
    return success(true);
  }),

  http.post(`${TAURI_ENDPOINT}/import_default_config`, async () => {
    resetProviderState();
    return success(true);
  }),

  http.post(`${TAURI_ENDPOINT}/open_external`, () => success(true)),

  http.post(`${TAURI_ENDPOINT}/list_sessions`, () => success(listSessions())),

  http.post(`${TAURI_ENDPOINT}/get_session_messages`, async ({ request }) => {
    const { providerId, sourcePath } = await withJson<{
      providerId: string;
      sourcePath: string;
    }>(request);
    return success(getSessionMessages(providerId, sourcePath));
  }),

  http.post(`${TAURI_ENDPOINT}/delete_session`, async ({ request }) => {
    const { providerId, sessionId, sourcePath } = await withJson<{
      providerId: string;
      sessionId: string;
      sourcePath: string;
    }>(request);
    return success(deleteSession(providerId, sessionId, sourcePath));
  }),

  http.post(`${TAURI_ENDPOINT}/delete_sessions`, async ({ request }) => {
    const { items = [] } = await withJson<{
      items?: {
        providerId: string;
        sessionId: string;
        sourcePath: string;
      }[];
    }>(request);

    return success(
      items.map((item) => ({
        providerId: item.providerId,
        sessionId: item.sessionId,
        sourcePath: item.sourcePath,
        success: deleteSession(
          item.providerId,
          item.sessionId,
          item.sourcePath,
        ),
      })),
    );
  }),

  // MCP APIs
  http.post(`${TAURI_ENDPOINT}/get_mcp_config`, async ({ request }) => {
    const { app } = await withJson<{ app: AppId }>(request);
    return success(getMcpConfig(app));
  }),

  http.post(`${TAURI_ENDPOINT}/import_mcp_from_claude`, () => success(1)),
  http.post(`${TAURI_ENDPOINT}/import_mcp_from_codex`, () => success(1)),

  http.post(`${TAURI_ENDPOINT}/set_mcp_enabled`, async ({ request }) => {
    const { app, id, enabled } = await withJson<{
      app: AppId;
      id: string;
      enabled: boolean;
    }>(request);
    setMcpServerEnabled(app, id, enabled);
    return success(true);
  }),

  http.post(
    `${TAURI_ENDPOINT}/upsert_mcp_server_in_config`,
    async ({ request }) => {
      const { app, id, spec } = await withJson<{
        app: AppId;
        id: string;
        spec: McpServer;
      }>(request);
      upsertMcpServer(app, id, spec);
      return success(true);
    },
  ),

  http.post(
    `${TAURI_ENDPOINT}/delete_mcp_server_in_config`,
    async ({ request }) => {
      const { app, id } = await withJson<{ app: AppId; id: string }>(request);
      deleteMcpServer(app, id);
      return success(true);
    },
  ),

  http.post(`${TAURI_ENDPOINT}/restart_app`, () => success(true)),

  http.post(`${TAURI_ENDPOINT}/get_settings`, () => success(getSettings())),

  http.post(`${TAURI_ENDPOINT}/get_stream_check_config`, () =>
    success(getStreamCheckConfigState()),
  ),

  http.post(
    `${TAURI_ENDPOINT}/save_stream_check_config`,
    async ({ request }) => {
      const { config } = await withJson<{
        config: Parameters<typeof setStreamCheckConfigState>[0];
      }>(request);
      setStreamCheckConfigState(config);
      return success(true);
    },
  ),

  http.post(`${TAURI_ENDPOINT}/check_env_conflicts`, () => success([])),

  http.post(`${TAURI_ENDPOINT}/save_settings`, async ({ request }) => {
    const { settings } = await withJson<{ settings: Settings }>(request);
    setSettings(settings);
    return success(true);
  }),

  http.post(`${TAURI_ENDPOINT}/get_app_config_dir`, () =>
    success("/home/mock/.k-switch"),
  ),

  http.post(`${TAURI_ENDPOINT}/get_data_dir_fallback_reason`, () =>
    success(null),
  ),

  http.post(`${TAURI_ENDPOINT}/apply_claude_plugin_config`, () =>
    success(true),
  ),

  http.post(`${TAURI_ENDPOINT}/apply_claude_onboarding_skip`, () =>
    success(true),
  ),

  http.post(`${TAURI_ENDPOINT}/clear_claude_onboarding_skip`, () =>
    success(true),
  ),

  http.post(`${TAURI_ENDPOINT}/get_config_dir`, async ({ request }) => {
    const { app } = await withJson<{ app: AppId }>(request);
    return success(app === "claude" ? "/default/claude" : "/default/codex");
  }),

  http.post(`${TAURI_ENDPOINT}/get_pi_config_dir`, () =>
    success("/home/mock/.pi/agent"),
  ),

  http.post(`${TAURI_ENDPOINT}/get_app_config_path`, () =>
    success("/mock/.k-switch/config.json"),
  ),

  http.post(`${TAURI_ENDPOINT}/get_tool_versions`, async ({ request }) => {
    const { tools = [] } = await withJson<{ tools?: string[] }>(request);
    return success(
      tools.map((name) => ({
        name,
        version: `test-${name}`,
        latest_version: `test-${name}`,
        error: null,
        env_type: "linux",
        wsl_distro: null,
      })),
    );
  }),

  http.post(`${TAURI_ENDPOINT}/set_window_theme`, () => success(true)),

  http.post(`${TAURI_ENDPOINT}/get_installed_skills`, () => success([])),

  http.post(`${TAURI_ENDPOINT}/discover_skill_variants`, () =>
    success(getSkillVariants()),
  ),

  http.post(`${TAURI_ENDPOINT}/watch_skill_discovery`, () => success(1)),

  http.post(`${TAURI_ENDPOINT}/unwatch_skill_discovery`, () => success(null)),

  http.post(`${TAURI_ENDPOINT}/get_mcp_servers`, () => success({})),

  http.post(`${TAURI_ENDPOINT}/discover_mcp_variants`, () =>
    success(getMcpVariants()),
  ),

  http.post(`${TAURI_ENDPOINT}/toggle_mcp_instance`, async ({ request }) => {
    const { app, name, enabled, spec } = await withJson<{
      app: string;
      name: string;
      enabled: boolean;
      spec: Record<string, unknown>;
    }>(request);

    const variants = getMcpVariants().map((v) => ({
      ...v,
      instances: [...v.instances],
    }));

    if (!enabled) {
      for (const v of variants) {
        if (v.name !== name) continue;
        v.instances = v.instances.filter((i) => i.app !== app);
      }
      setMcpVariants(variants.filter((v) => v.instances.length > 0));
      return success(null);
    }

    let target = variants.find((v) => v.name === name);
    if (target) {
      if (!target.instances.some((i) => i.app === app)) {
        target.instances.push({
          app: app as never,
          name,
          configPath: `/mock/${app}/config`,
          contentHash: target.contentHash,
          server: spec as never,
        });
      }
      setMcpVariants(variants);
    } else {
      setMcpVariants([
        ...variants,
        {
          name,
          contentHash: "hash-new",
          instances: [
            {
              app: app as never,
              name,
              configPath: `/mock/${app}/config`,
              contentHash: "hash-new",
              server: spec as never,
            },
          ],
        },
      ]);
    }
    return success(null);
  }),

  http.post(`${TAURI_ENDPOINT}/watch_mcp_discovery`, () => success(1)),

  http.post(`${TAURI_ENDPOINT}/unwatch_mcp_discovery`, () => success(null)),

  http.post(
    `${TAURI_ENDPOINT}/delete_skill_variant_everywhere`,
    async ({ request }) => {
      const { contentHash } = await withJson<{ contentHash: string }>(request);
      setSkillVariants(
        getSkillVariants().filter((v) => v.contentHash !== contentHash),
      );
      return success({ removed: [], backupDir: "/tmp/backup" });
    },
  ),

  http.post(
    `${TAURI_ENDPOINT}/delete_mcp_variant_everywhere`,
    async ({ request }) => {
      const { name, contentHash } = await withJson<{
        name: string;
        contentHash: string;
      }>(request);
      setMcpVariants(
        getMcpVariants().filter(
          (v) => !(v.name === name && v.contentHash === contentHash),
        ),
      );
      return success({ removed: [], backupDir: "/tmp/backup" });
    },
  ),

  http.post(
    `${TAURI_ENDPOINT}/select_config_directory`,
    async ({ request }) => {
      const { defaultPath, default_path } = await withJson<{
        defaultPath?: string;
        default_path?: string;
      }>(request);
      const initial = defaultPath ?? default_path;
      return success(initial ? `${initial}/picked` : "/mock/selected-dir");
    },
  ),

  http.post(`${TAURI_ENDPOINT}/pick_directory`, async ({ request }) => {
    const { defaultPath, default_path } = await withJson<{
      defaultPath?: string;
      default_path?: string;
    }>(request);
    const initial = defaultPath ?? default_path;
    return success(initial ? `${initial}/picked` : "/mock/selected-dir");
  }),

  http.post(`${TAURI_ENDPOINT}/open_file_dialog`, () =>
    success("/mock/import-settings.json"),
  ),

  http.post(
    `${TAURI_ENDPOINT}/import_config_from_file`,
    async ({ request }) => {
      const { filePath } = await withJson<{ filePath: string }>(request);
      if (!filePath) {
        return success({ success: false, message: "Missing file" });
      }
      setSettings({ language: "en" });
      return success({ success: true, backupId: "backup-123" });
    },
  ),

  http.post(`${TAURI_ENDPOINT}/export_config_to_file`, async ({ request }) => {
    const { filePath } = await withJson<{ filePath: string }>(request);
    if (!filePath) {
      return success({ success: false, message: "Invalid destination" });
    }
    return success({ success: true, filePath });
  }),

  http.post(`${TAURI_ENDPOINT}/save_file_dialog`, () =>
    success("/mock/export-settings.json"),
  ),

  // Sync current providers live (no-op success)
  http.post(`${TAURI_ENDPOINT}/sync_current_providers_live`, () =>
    success({ success: true }),
  ),

  // Proxy status (for SettingsPage / ProxyPanel hooks)
  http.post(`${TAURI_ENDPOINT}/get_proxy_status`, () =>
    success({
      running: false,
      address: "127.0.0.1",
      port: 0,
      active_connections: 0,
      total_requests: 0,
      success_requests: 0,
      failed_requests: 0,
      success_rate: 0,
      uptime_seconds: 0,
      current_provider: null,
      current_provider_id: null,
      last_request_at: null,
      last_error: null,
      failover_count: 0,
      active_targets: [],
    }),
  ),

  http.post(`${TAURI_ENDPOINT}/get_proxy_takeover_status`, () =>
    success({
      claude: false,
      codex: false,
      gemini: false,
      opencode: false,
      openclaw: false,
      claudeOwnership: "none",
      codexOwnership: "none",
      geminiOwnership: "none",
    }),
  ),

  http.post(`${TAURI_ENDPOINT}/is_live_takeover_active`, () => success(false)),

  // Failover / circuit breaker defaults
  http.post(`${TAURI_ENDPOINT}/get_failover_queue`, () => success([])),
  http.post(`${TAURI_ENDPOINT}/get_available_providers_for_failover`, () =>
    success([]),
  ),
  http.post(`${TAURI_ENDPOINT}/add_to_failover_queue`, () => success(true)),
  http.post(`${TAURI_ENDPOINT}/remove_from_failover_queue`, () =>
    success(true),
  ),
  http.post(`${TAURI_ENDPOINT}/reorder_failover_queue`, () => success(true)),
  http.post(`${TAURI_ENDPOINT}/set_failover_item_enabled`, () => success(true)),

  http.post(`${TAURI_ENDPOINT}/get_circuit_breaker_config`, () =>
    success({
      failureThreshold: 3,
      successThreshold: 2,
      timeoutSeconds: 60,
      errorRateThreshold: 50,
      minRequests: 5,
    }),
  ),
  http.post(`${TAURI_ENDPOINT}/update_circuit_breaker_config`, () =>
    success(true),
  ),
  http.post(`${TAURI_ENDPOINT}/get_provider_health`, () =>
    success({
      provider_id: "mock-provider",
      app_type: "claude",
      is_healthy: true,
      consecutive_failures: 0,
      last_success_at: null,
      last_failure_at: null,
      last_error: null,
      updated_at: new Date().toISOString(),
    }),
  ),
  http.post(`${TAURI_ENDPOINT}/reset_circuit_breaker`, () => success(true)),
  http.post(`${TAURI_ENDPOINT}/get_circuit_breaker_stats`, () => success(null)),
  http.post(
    `${TAURI_ENDPOINT}/list_common_config_profiles_live`,
    async ({ request }) => {
      const { app } = await withJson<{ app: AppId }>(request);
      return success(getCommonConfigProfiles(app));
    },
  ),
  http.post(`${TAURI_ENDPOINT}/apply_common_config_profile`, () =>
    success(null),
  ),
  http.post(
    `${TAURI_ENDPOINT}/classify_common_config_content`,
    async ({ request }) => {
      const { content } = await withJson<{ content: string }>(request);
      const warnings = content.includes("API_KEY")
        ? [{ path: "mcp_servers.tavily.env.TAVILY_API_KEY" }]
        : [];
      return success({ errors: [], warnings });
    },
  ),
  http.post(`${TAURI_ENDPOINT}/watch_live_config`, () => success(1)),
  http.post(`${TAURI_ENDPOINT}/unwatch_live_config`, () => success(null)),
  http.post(`${TAURI_ENDPOINT}/distribute_skill_variant_to`, () =>
    success({ written: [], skipped: [], kept: [], backupDir: "/tmp/backup" }),
  ),
  http.post(`${TAURI_ENDPOINT}/remove_skill_instance`, () =>
    success({ removed: [], backupDir: "/tmp/backup" }),
  ),
  http.post(`${TAURI_ENDPOINT}/retry_skill_retarget`, () =>
    success({
      retargeted: [],
      conflicts: [],
      failed: [],
      alreadyCompleted: true,
    }),
  ),
  http.post(
    `${TAURI_ENDPOINT}/split_provider_config_text`,
    async ({ request }) => {
      const { text } = await withJson<{ text: string }>(request);
      const routing = text.includes("model_provider")
        ? { model_provider: "custom" }
        : {};
      const common = text.includes("model =") ? { model: "gpt-6-astra" } : {};
      return success({
        routing,
        common,
        routingText: Object.keys(routing).length
          ? 'model_provider = "custom"\n'
          : "",
        commonText: Object.keys(common).length ? 'model = "gpt-6-astra"\n' : "",
      });
    },
  ),
  http.post(
    `${TAURI_ENDPOINT}/merge_provider_config_text`,
    async ({ request }) => {
      const { routingText, commonText } = await withJson<{
        routingText: string;
        commonText: string;
      }>(request);
      return success(`${routingText}${commonText}`);
    },
  ),
  http.post(
    `${TAURI_ENDPOINT}/compose_provider_layered_config`,
    async ({ request }) => {
      const { routing, common } = await withJson<{
        routing: Record<string, unknown>;
        common?: Record<string, unknown>;
      }>(request);
      return success({
        routing,
        common: common ?? {},
        merged: { ...(common ?? {}), ...routing },
        provenance: [
          ...Object.keys(common ?? {}).map((path) => ({
            path,
            source: "common",
          })),
          ...Object.keys(routing).map((path) => ({ path, source: "routing" })),
        ],
      });
    },
  ),
  http.post(`${TAURI_ENDPOINT}/effective_files`, async ({ request }) => {
    const { routing, common } = await withJson<{
      routing: Record<string, unknown>;
      common?: Record<string, unknown>;
    }>(request);
    const routingKeys = new Set(Object.keys(routing ?? {}));
    const commonKeys = new Set(Object.keys(common ?? {}));
    const merged = { ...(common ?? {}), ...routing } as Record<string, unknown>;
    const content = JSON.stringify(merged, null, 2);
    const lines = content.split("\n").map((line) => {
      const trimmed = line.trimStart();
      if (!trimmed.startsWith('"')) return { source: null };
      const after = trimmed.slice(1);
      const end = after.indexOf('"');
      if (end < 0) return { source: null };
      const key = after.slice(0, end);
      if (routingKeys.has(key)) return { source: "routing" };
      if (commonKeys.has(key)) return { source: "common" };
      return { source: null };
    });
    return success([
      {
        label: "settings.json",
        language: "json",
        content,
        missing: false,
        lines,
      },
    ]);
  }),
];
