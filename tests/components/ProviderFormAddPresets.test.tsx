import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { QueryClientProvider } from "@tanstack/react-query";
import { describe, expect, it, vi } from "vitest";
import {
  ProviderForm,
  type ProviderFormValues,
} from "@/components/providers/forms/ProviderForm";
import { providersApi } from "@/lib/api";
import { AddProviderDialog } from "@/components/providers/AddProviderDialog";
import { createTestQueryClient } from "../utils/testQueryClient";

function renderAddForm(appId: Parameters<typeof ProviderForm>[0]["appId"]) {
  return render(
    <QueryClientProvider client={createTestQueryClient()}>
      <ProviderForm
        appId={appId}
        submitLabel="保存"
        onSubmit={vi.fn()}
        onCancel={vi.fn()}
      />
    </QueryClientProvider>,
  );
}

/** Collect the preset button labels rendered by the preset selector
 *  (everything except the "custom" entry). */
function presetButtonLabels(): string[] {
  const customBtn = screen.getByRole("button", {
    name: "providerPreset.custom",
  });
  // The selector wraps custom + preset buttons in a flex container.
  const wrapper = customBtn.parentElement;
  if (!wrapper) return [];
  const labels: string[] = [];
  for (const btn of wrapper.querySelectorAll("button")) {
    const text = (btn.textContent || "").trim();
    if (!text || text === "providerPreset.custom") continue;
    labels.push(text);
  }
  return labels;
}

describe("ProviderForm add-flow official preset filtering", () => {
  it("Claude shows only Custom and Claude Official", async () => {
    renderAddForm("claude");
    const labels = presetButtonLabels();
    expect(labels).toEqual(["Claude Official"]);
  });

  it("Codex shows only Custom and OpenAI Official (no Azure)", async () => {
    renderAddForm("codex");
    const labels = presetButtonLabels();
    expect(labels).toEqual(["OpenAI Official"]);
  });

  it("Gemini shows only Custom and Google Official", async () => {
    renderAddForm("gemini");
    const labels = presetButtonLabels();
    expect(labels).toEqual(["Google Official"]);
  });

  it("Hermes shows only Custom and Nous Research", async () => {
    renderAddForm("hermes");
    const labels = presetButtonLabels();
    expect(labels).toEqual(["Nous Research"]);
  });

  it("OpenCode, OpenClaw, and Claude Desktop show only Custom", async () => {
    for (const appId of ["opencode", "openclaw"] as const) {
      const { unmount } = renderAddForm(appId);
      expect(presetButtonLabels()).toEqual([]);
      unmount();
    }
  });

  it("does not offer universal provider presets or management in the add flow", () => {
    for (const appId of ["claude", "codex", "gemini"] as const) {
      const { unmount } = renderAddForm(appId);
      expect(screen.queryByText("universalProvider.manage")).toBeNull();
      unmount();
    }
  });
});

describe("ProviderForm new-provider profile references", () => {
  it.each([
    ["claude", "claude-default", "providerForm.apiEndpoint"],
    ["codex", "codex-default", "codexConfig.apiUrlLabel"],
    ["gemini", "gemini-default", "API 端点"],
  ] as const)(
    "%s saves with its global default profile after filling only connection fields",
    async (appId, expectedProfileId, endpointLabel) => {
      const onSubmit = vi.fn<(values: ProviderFormValues) => void>();
      const queryClient = createTestQueryClient();
      queryClient.setQueryDefaults(["settings"], { staleTime: Infinity });
      queryClient.setQueryData(["settings"], { commonConfigConfirmed: true });
      render(
        <QueryClientProvider client={queryClient}>
          <ProviderForm
            appId={appId}
            submitLabel="保存"
            onSubmit={onSubmit}
            onCancel={vi.fn()}
          />
        </QueryClientProvider>,
      );

      fireEvent.change(screen.getByLabelText("provider.name"), {
        target: { value: "New provider" },
      });
      fireEvent.change(screen.getByLabelText(endpointLabel), {
        target: { value: "https://provider.invalid/v1" },
      });
      fireEvent.change(screen.getByLabelText("API Key"), {
        target: { value: "synthetic-provider-key" },
      });
      fireEvent.click(screen.getByRole("button", { name: "保存" }));
      await waitFor(() => expect(onSubmit).toHaveBeenCalledOnce());

      const submitted = onSubmit.mock.calls[0][0];
      expect(submitted.meta?.commonConfigProfileId).toBe(expectedProfileId);
      const profiles = await providersApi.getCommonConfigProfiles(appId);
      expect(profiles).toContainEqual(
        expect.objectContaining({
          id: submitted.meta?.commonConfigProfileId,
          isDefault: true,
          kind: "global",
        }),
      );
      const provider = {
        id: "new-provider",
        name: submitted.name,
        settingsConfig: JSON.parse(submitted.settingsConfig),
        meta: submitted.meta,
      };
      await expect(providersApi.add(provider, appId)).resolves.toBe(true);
      expect((await providersApi.getAll(appId))[provider.id]).toEqual(provider);
    },
  );
});

describe.each([
  {
    appId: "claude" as const,
    defaultProfileId: "claude-default",
    settingsConfig: {
      env: {
        ANTHROPIC_BASE_URL: "https://provider.invalid/v1",
        ANTHROPIC_AUTH_TOKEN: "synthetic-provider-key",
      },
    },
  },
  {
    appId: "codex" as const,
    defaultProfileId: "codex-default",
    settingsConfig: {
      auth: { OPENAI_API_KEY: "synthetic-provider-key" },
      config:
        'model_provider = "custom"\n[model_providers.custom]\nname = "custom"\nbase_url = "https://provider.invalid/v1"\nwire_api = "responses"',
    },
  },
  {
    appId: "gemini" as const,
    defaultProfileId: "gemini-default",
    settingsConfig: {
      env: {
        GOOGLE_GEMINI_BASE_URL: "https://provider.invalid/v1",
        GEMINI_API_KEY: "synthetic-provider-key",
      },
      config: {},
    },
  },
])(
  "$appId existing profile bindings",
  ({ appId, defaultProfileId, settingsConfig }) => {
    it.each(["global", "custom", "none"] as const)(
      "preserves a %s binding when saving an initialized form",
      async (selection) => {
        const profileId =
          selection === "global"
            ? defaultProfileId
            : selection === "custom"
              ? "saved-profile"
              : undefined;
        const onSubmit = vi.fn<(values: ProviderFormValues) => void>();
        const queryClient = createTestQueryClient();
        queryClient.setQueryDefaults(["settings"], { staleTime: Infinity });
        queryClient.setQueryData(["settings"], { commonConfigConfirmed: true });
        render(
          <QueryClientProvider client={queryClient}>
            <ProviderForm
              appId={appId}
              submitLabel="保存"
              onSubmit={onSubmit}
              onCancel={vi.fn()}
              initialData={{
                name: "Existing provider",
                category: "custom",
                settingsConfig,
                meta: { commonConfigProfileId: profileId },
              }}
            />
          </QueryClientProvider>,
        );
        fireEvent.click(screen.getByRole("button", { name: "保存" }));
        await waitFor(() => expect(onSubmit).toHaveBeenCalledOnce());
        expect(onSubmit.mock.calls[0][0].meta?.commonConfigProfileId).toBe(
          profileId,
        );
      },
    );
  },
);

describe("AddProviderDialog focused add flow", () => {
  it("does not expose the universal provider tab for Claude, Codex, or Gemini", () => {
    for (const appId of ["claude", "codex", "gemini"] as const) {
      const { unmount } = render(
        <QueryClientProvider client={createTestQueryClient()}>
          <AddProviderDialog
            open
            onOpenChange={vi.fn()}
            appId={appId}
            onSubmit={vi.fn()}
          />
        </QueryClientProvider>,
      );
      expect(screen.queryByText("provider.tabUniversal")).toBeNull();
      unmount();
    }
  });
});
