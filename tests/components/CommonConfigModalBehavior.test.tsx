import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import CodexConfigEditor from "@/components/providers/forms/CodexConfigEditor";
import GeminiConfigEditor from "@/components/providers/forms/GeminiConfigEditor";

vi.mock("@/components/JsonEditor", () => ({
  default: ({
    value,
    onChange,
  }: {
    value: string;
    onChange: (value: string) => void;
  }) => (
    <textarea
      value={value}
      onChange={(event) => onChange(event.target.value)}
      aria-label="mock-editor"
    />
  ),
}));

describe("Legacy common config controls", () => {
  it("does not expose the removed Codex single-slot controls", () => {
    const client = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    });
    render(
      <QueryClientProvider client={client}>
        <CodexConfigEditor
          authValue="{}"
          configValue=""
          commonText=""
          onAuthChange={() => {}}
          onRoutingChange={() => {}}
          authError=""
          configError=""
        />
      </QueryClientProvider>,
    );
    expect(
      screen.queryByRole("button", {
        name: /codexConfig\.editCommonConfig|编辑通用配置/,
      }),
    ).not.toBeInTheDocument();
    expect(screen.queryByRole("checkbox")).not.toBeInTheDocument();
  });

  it("does not expose the removed Gemini single-slot controls", () => {
    const client = new QueryClient({
      defaultOptions: { queries: { retry: false } },
    });
    render(
      <QueryClientProvider client={client}>
        <GeminiConfigEditor
          envValue="{}"
          configValue="{}"
          commonText="{}"
          onEnvChange={() => {}}
          onConfigChange={() => {}}
          envError=""
          configError=""
        />
      </QueryClientProvider>,
    );
    expect(
      screen.queryByRole("button", {
        name: /geminiConfig\.editCommonConfig|编辑通用配置/,
      }),
    ).not.toBeInTheDocument();
    expect(screen.queryByRole("checkbox")).not.toBeInTheDocument();
  });
});
