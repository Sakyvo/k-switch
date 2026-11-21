import { render, screen, waitFor } from "@testing-library/react";
import { QueryClientProvider } from "@tanstack/react-query";
import { http, HttpResponse } from "msw";
import { describe, expect, it } from "vitest";
import { EffectiveConfigPreview } from "@/components/providers/forms/EffectiveConfigPreview";
import { createTestQueryClient } from "../utils/testQueryClient";
import { server } from "../msw/server";

const TAURI_ENDPOINT = "http://tauri.local";

const sampleFiles = [
  {
    label: "settings.json",
    language: "json" as const,
    content: [
      "{",
      '  "env": {',
      '    "ANTHROPIC_BASE_URL": "https://api.example.com",',
      '    "ANTHROPIC_AUTH_TOKEN": "***"',
      "  },",
      '  "includeCoAuthoredBy": false',
      "}",
    ].join("\n"),
    missing: false,
    lines: [
      { source: null },
      { source: null },
      { source: "routing" as const },
      { source: "routing" as const },
      { source: null },
      { source: "common" as const },
      { source: null },
    ],
  },
];

describe("EffectiveConfigPreview", () => {
  it("renders line-numbered native content with source backgrounds", async () => {
    server.use(
      http.post(`${TAURI_ENDPOINT}/effective_files`, () =>
        HttpResponse.json(sampleFiles),
      ),
    );
    render(
      <QueryClientProvider client={createTestQueryClient()}>
        <EffectiveConfigPreview app="claude" routing={{}} />
      </QueryClientProvider>,
    );

    const region = await screen.findByRole("region", {
      name: "有效配置",
    });
    expect(region).toHaveAttribute("aria-readonly", "true");

    // native content + masked secret visible
    expect(region.textContent).toContain("https://api.example.com");
    expect(region.textContent).toContain("***");

    // routing + common source backgrounds present
    expect(document.querySelector('[data-source="routing"]')).toBeTruthy();
    expect(document.querySelector('[data-source="common"]')).toBeTruthy();

    // line numbers present (gutter)
    expect(document.querySelector('[data-line-number="1"]')).toBeTruthy();
  });

  it("renders the effective-config label, not the old merged-config wording", async () => {
    server.use(
      http.post(`${TAURI_ENDPOINT}/effective_files`, () =>
        HttpResponse.json(sampleFiles),
      ),
    );
    render(
      <QueryClientProvider client={createTestQueryClient()}>
        <EffectiveConfigPreview app="claude" routing={{}} />
      </QueryClientProvider>,
    );
    expect(
      await screen.findByRole("heading", {
        name: "有效配置",
      }),
    ).toBeTruthy();
    expect(screen.queryByText("合并配置")).toBeNull();
  });

  // 046: Codex 有效配置预览不再重复 auth.json 卡片
  it("does not render auth.json as a separate card for codex", async () => {
    const codexFiles = [
      {
        label: "config.toml",
        language: "toml" as const,
        content: 'model_provider = "custom"\n',
        missing: false,
        lines: [{ source: "routing" as const }],
      },
    ];
    server.use(
      http.post(`${TAURI_ENDPOINT}/effective_files`, () =>
        HttpResponse.json(codexFiles),
      ),
    );
    render(
      <QueryClientProvider client={createTestQueryClient()}>
        <EffectiveConfigPreview
          app="codex"
          routing={{ model_provider: "custom" }}
        />
      </QueryClientProvider>,
    );

    // 只能出现 config.toml 卡，不出现 auth.json
    expect(await screen.findByText("config.toml")).toBeTruthy();
    expect(screen.queryByText("auth.json")).toBeNull();
  });

  // 045 AC4: 覆盖层（本地路由覆盖）的行背景颜色独立于 routing/common
  it("colors local-route-overlay lines distinctly from routing", async () => {
    const overlayFiles = [
      {
        label: "config.toml",
        language: "toml" as const,
        content: 'model_provider = "cc-switch-proxy"\nmodel = "gpt-5"\n',
        missing: false,
        lines: [
          { source: "localRouteOverlay" as const },
          { source: "common" as const },
        ],
      },
    ];
    server.use(
      http.post(`${TAURI_ENDPOINT}/effective_files`, () =>
        HttpResponse.json(overlayFiles),
      ),
    );
    render(
      <QueryClientProvider client={createTestQueryClient()}>
        <EffectiveConfigPreview
          app="codex"
          routing={{ model_provider: "custom" }}
        />
      </QueryClientProvider>,
    );

    await waitFor(() =>
      expect(
        document.querySelector('[data-source="localRouteOverlay"]'),
      ).toBeTruthy(),
    );
    const overlayRow = document.querySelector(
      '[data-source="localRouteOverlay"]',
    );
    const commonRow = document.querySelector('[data-source="common"]');
    expect(overlayRow).toBeTruthy();
    expect(commonRow).toBeTruthy();
    expect(overlayRow!.className).toContain("bg-kaiser-500/15");
    expect(commonRow!.className).toContain("bg-emerald-500/10");
    expect(overlayRow!.className).not.toEqual(commonRow!.className);
  });
});
