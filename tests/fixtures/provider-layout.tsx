import { useState } from "react";
import { createRoot } from "react-dom/client";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { mockIPC } from "@tauri-apps/api/mocks";
import { ProviderForm } from "@/components/providers/forms/ProviderForm";
import { FullScreenPanel } from "@/components/common/FullScreenPanel";
import { PiProviderFormPanel } from "@/components/pi/PiProviderFormPanel";
import i18n from "@/i18n";
import "@/index.css";

const app = new URLSearchParams(location.search).get("app") ?? "claude";
const mode = new URLSearchParams(location.search).get("mode") ?? "edit";
const fixture = {
  claude: {
    env: {
      ANTHROPIC_BASE_URL: "https://fixture.example/v1",
      ANTHROPIC_AUTH_TOKEN: "fixture-only",
      ANTHROPIC_MODEL: "fixture-model",
      ANTHROPIC_DEFAULT_OPUS_MODEL: "fixture-opus",
    },
  },
  codex: {
    auth: { OPENAI_API_KEY: "fixture-only" },
    config:
      'model_provider = "fixture"\nmodel = "fixture-model"\n[model_providers.fixture]\nbase_url = "https://fixture.example/v1"\nwire_api = "responses"',
  },
  gemini: {
    env: {
      GOOGLE_GEMINI_BASE_URL: "https://fixture.example/v1",
      GEMINI_API_KEY: "fixture-only",
      GEMINI_MODEL: "fixture-model",
    },
  },
  opencode: {
    npm: "@ai-sdk/openai-compatible",
    options: {
      baseURL: "https://fixture.example/v1",
      apiKey: "fixture-only",
      timeout: 100,
    },
    models: { "fixture-model": { name: "Fixture" } },
  },
  openclaw: {
    baseUrl: "https://fixture.example/v1",
    apiKey: "fixture-only",
    api: "openai-completions",
    models: [
      {
        id: "fixture-model",
        name: "Fixture",
        contextWindow: 65536,
        maxTokens: 8192,
      },
    ],
  },
  hermes: {
    name: "fixture",
    base_url: "https://fixture.example/v1",
    api_key: "fixture-only",
    api_mode: "chat_completions",
    models: [{ id: "fixture-model", name: "Fixture", context_length: 65536 }],
  },
};
mockIPC((command, args) => {
  const payload = args as Record<string, unknown>;
  if (command === "get_settings")
    return { commonConfigConfirmed: true, language: "zh" };
  if (command === "get_common_config_profiles") return [];
  if (command === "get_new_provider_common_config_policy")
    return { claude: null, codex: null, gemini: null };
  if (command === "get_codex_default_model") return "fixture-default";
  if (command === "get_config_dir") return "C:/fixture";
  if (command === "auth_get_status") return { authenticated: false };
  if (
    /get_custom_endpoints|get_models|list_accounts|live_provider_ids/.test(
      command,
    )
  )
    return [];
  if (command === "get_providers") return {};
  if (command === "split_provider_config_text") {
    const text = String(payload.text ?? "");
    return {
      routing: {},
      common: {},
      routingText: text,
      commonText: payload.app === "codex" ? "" : "{}",
    };
  }
  if (command === "validate_provider_config_text")
    return { valid: true, errors: [], warnings: [], softIssues: [] };
  if (command === "get_default_common_config_snapshot")
    return { content: "{}", state: "loaded" };
  if (command.startsWith("plugin:event|")) return 1;
  if (/preview|effective/.test(command)) return { files: [], content: "{}" };
  return null;
});
await i18n.changeLanguage("zh");
const queryClient = new QueryClient({
  defaultOptions: { queries: { retry: false, refetchOnWindowFocus: false } },
});
function Fixture() {
  const [saved, setSaved] = useState<unknown>(null);
  const [open, setOpen] = useState(true);
  return (
    <QueryClientProvider client={queryClient}>
      <output id="saved">{saved ? JSON.stringify(saved) : "not-saved"}</output>
      {app === "pi" ? (
        <PiProviderFormPanel
          open={open}
          onOpenChange={setOpen}
          existingKeys={[]}
          initial={
            mode === "add"
              ? null
              : {
                  key: "fixture",
                  config: {
                    api: "openai-completions",
                    baseUrl: "https://fixture.example/v1",
                    compat: {
                      supportsDeveloperRole: false,
                      thinkingFormat: "deepseek",
                    },
                    models: [],
                  },
                }
          }
          originalKey={mode === "add" ? null : "fixture"}
          onSave={async (value) => {
            setSaved(value);
          }}
        />
      ) : (
        <FullScreenPanel
          isOpen={open}
          title="编辑供应商"
          onClose={() => setOpen(false)}
          showCloseButton
        >
          <ProviderForm
            appId={app as keyof typeof fixture}
            onSubmit={async (value) => {
              setSaved(value);
            }}
            onCancel={() => setOpen(false)}
            submitLabel="保存"
            initialData={
              mode === "add"
                ? undefined
                : {
                    name: "Fixture provider",
                    category: "custom",
                    settingsConfig: fixture[app as keyof typeof fixture],
                  }
            }
          />
        </FullScreenPanel>
      )}
    </QueryClientProvider>
  );
}
createRoot(document.getElementById("root")!).render(<Fixture />);
