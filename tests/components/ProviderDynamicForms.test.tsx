import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { QueryClientProvider } from "@tanstack/react-query";
import { http, HttpResponse } from "msw";
import { server } from "../msw/server";
import { beforeAll, describe, expect, it, vi } from "vitest";
import { ProviderForm } from "@/components/providers/forms/ProviderForm";
import { createTestQueryClient } from "../utils/testQueryClient";

beforeAll(() => {
  Range.prototype.getClientRects ??= () => [] as unknown as DOMRectList;
  Range.prototype.getBoundingClientRect ??= () => new DOMRect();
});

const providers = {
  opencode: {
    npm: "@ai-sdk/openai-compatible",
    options: {
      baseURL: "https://fixture.example/v1",
      apiKey: "fixture-only",
      timeout: 125,
    },
    models: { first: { name: "First", futureModel: true } },
    future: { preserve: 1 },
  },
  openclaw: {
    baseUrl: "https://fixture.example/v1",
    apiKey: "fixture-only",
    api: "openai-completions",
    models: [{ id: "first", name: "First", futureModel: true }],
    future: { preserve: 1 },
  },
  hermes: {
    name: "fixture",
    base_url: "https://fixture.example/v1",
    api_key: "fixture-only",
    api_mode: "chat_completions",
    models: [{ id: "first", name: "First", futureModel: true }],
    rate_limit_delay: 0.5,
    future: { preserve: 1 },
  },
};

describe("dynamic provider form saving after column regrouping", () => {
  it.each(["opencode", "openclaw", "hermes"] as const)(
    "keeps %s model order and unknown fields while editing connection and model fields",
    async (appId) => {
      server.use(
        http.post("http://tauri.local/get_hermes_live_provider_ids", () =>
          HttpResponse.json([]),
        ),
      );
      const onSubmit = vi.fn().mockResolvedValue(undefined);
      const client = createTestQueryClient();
      client.setQueryDefaults(["settings"], { staleTime: Infinity });
      client.setQueryData(["settings"], { commonConfigConfirmed: true });
      render(
        <QueryClientProvider client={client}>
          <ProviderForm
            appId={appId}
            providerId="fixture"
            onSubmit={onSubmit}
            onCancel={vi.fn()}
            submitLabel="Save fixture"
            initialData={{
              name: "Fixture",
              category: "custom",
              settingsConfig: providers[appId],
            }}
          />
        </QueryClientProvider>,
      );
      const base = document.getElementById(`${appId}-baseurl`)!;
      await waitFor(() =>
        expect(base).toHaveValue("https://fixture.example/v1"),
      );
      await waitFor(() =>
        expect(document.getElementById(`${appId}-key`)).not.toBeDisabled(),
      );
      fireEvent.change(base, {
        target: { value: "https://changed.example/v1" },
      });
      fireEvent.change(screen.getByDisplayValue("First"), {
        target: { value: "Renamed" },
      });
      fireEvent.click(screen.getByRole("button", { name: "Save fixture" }));
      await waitFor(() => expect(onSubmit).toHaveBeenCalled());
      const saved = JSON.parse(onSubmit.mock.calls[0][0].settingsConfig);
      expect(saved.future).toEqual({ preserve: 1 });
      if (appId === "opencode") {
        expect(saved.options).toEqual({
          baseURL: "https://changed.example/v1",
          apiKey: "fixture-only",
          timeout: 125,
        });
        expect(saved.models.first).toMatchObject({
          name: "Renamed",
          futureModel: true,
        });
      } else {
        expect(saved[appId === "hermes" ? "base_url" : "baseUrl"]).toBe(
          "https://changed.example/v1",
        );
        expect(saved.models[0]).toMatchObject({
          id: "first",
          name: "Renamed",
          futureModel: true,
        });
        if (appId === "hermes") expect(saved.rate_limit_delay).toBe(0.5);
      }
    },
  );
});
