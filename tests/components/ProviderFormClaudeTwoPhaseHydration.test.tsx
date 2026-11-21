import { useEffect, useState } from "react";
import { render, screen, waitFor } from "@testing-library/react";
import { QueryClientProvider } from "@tanstack/react-query";
import { describe, expect, it, vi } from "vitest";
import { ProviderForm } from "@/components/providers/forms/ProviderForm";
import { createTestQueryClient } from "../utils/testQueryClient";

const dbConfig = {
  env: {
    ANTHROPIC_AUTH_TOKEN: "db-token",
    ANTHROPIC_BASE_URL: "https://db.example.com",
  },
};
const liveConfig = {
  alwaysThinkingEnabled: true,
  env: {
    ANTHROPIC_AUTH_TOKEN: "live-token",
    ANTHROPIC_BASE_URL: "https://live.example.com",
    ENABLE_TOOL_SEARCH: "1",
  },
};

function TwoPhaseForm({
  onDirtyChange,
}: {
  onDirtyChange: (v: boolean) => void;
}) {
  const [phase, setPhase] = useState<"db" | "live">("db");
  useEffect(() => {
    const t = setTimeout(() => setPhase("live"), 60);
    return () => clearTimeout(t);
  }, []);
  const initialData = {
    name: "Live provider",
    category: "custom" as const,
    settingsConfig: phase === "db" ? dbConfig : liveConfig,
    meta: { endpointAutoSelect: true, apiFormat: "anthropic" as const },
  };
  return (
    <ProviderForm
      appId="claude"
      providerId="claude-live"
      submitLabel="s"
      onSubmit={vi.fn()}
      onCancel={vi.fn()}
      onDirtyChange={onDirtyChange}
      initialData={initialData}
      showButtons={false}
    />
  );
}

describe("ProviderForm Claude two-phase (db then live) hydration", () => {
  it("stays clean and reflects the live Base URL after the live config arrives", async () => {
    const onDirtyChange = vi.fn();
    render(
      <QueryClientProvider client={createTestQueryClient()}>
        <TwoPhaseForm onDirtyChange={onDirtyChange} />
      </QueryClientProvider>,
    );

    await waitFor(() => expect(onDirtyChange).toHaveBeenLastCalledWith(false), {
      timeout: 3000,
    });
    const baseUrlInput = (await screen.findByDisplayValue(
      "https://live.example.com",
      {},
      { timeout: 3000 },
    )) as HTMLInputElement;
    expect(baseUrlInput.id).toBe("baseUrl");
  });
});
