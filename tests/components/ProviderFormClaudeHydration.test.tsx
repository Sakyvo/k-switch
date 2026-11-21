import { render, screen, waitFor, fireEvent } from "@testing-library/react";
import { QueryClientProvider } from "@tanstack/react-query";
import { describe, expect, it, vi } from "vitest";
import { ProviderForm } from "@/components/providers/forms/ProviderForm";
import { createTestQueryClient } from "../utils/testQueryClient";

const claudeProviderWithBaseUrl = {
  name: "Claude provider",
  category: "custom" as const,
  settingsConfig: {
    env: {
      ANTHROPIC_AUTH_TOKEN: "synthetic-token",
      ANTHROPIC_BASE_URL: "https://api.example.com",
    },
  },
};

function renderClaudeForm(onDirtyChange: ReturnType<typeof vi.fn>) {
  return render(
    <QueryClientProvider client={createTestQueryClient()}>
      <ProviderForm
        appId="claude"
        providerId="provider-1"
        submitLabel="保存"
        onSubmit={vi.fn()}
        onCancel={vi.fn()}
        onDirtyChange={onDirtyChange}
        initialData={claudeProviderWithBaseUrl}
      />
    </QueryClientProvider>,
  );
}

describe("ProviderForm Claude hydration and Base URL", () => {
  it("does not mark the form dirty and keeps Base URL after loading an existing provider", async () => {
    const onDirtyChange = vi.fn();
    renderClaudeForm(onDirtyChange);

    await waitFor(() => expect(onDirtyChange).toHaveBeenLastCalledWith(false));
    const baseUrlInput = screen.getByDisplayValue(
      "https://api.example.com",
    ) as HTMLInputElement;
    expect(baseUrlInput.id).toBe("baseUrl");
  });

  it("a deliberate Base URL edit marks the form dirty", async () => {
    const onDirtyChange = vi.fn();
    renderClaudeForm(onDirtyChange);

    await waitFor(() => expect(onDirtyChange).toHaveBeenLastCalledWith(false));
    fireEvent.change(screen.getByDisplayValue("https://api.example.com"), {
      target: { value: "https://api.example.com/v2" },
    });
    await waitFor(() => expect(onDirtyChange).toHaveBeenLastCalledWith(true));
  });
});
