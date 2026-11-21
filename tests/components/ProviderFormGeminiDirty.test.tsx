import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { QueryClientProvider } from "@tanstack/react-query";
import { describe, expect, it, vi } from "vitest";
import { ProviderForm } from "@/components/providers/forms/ProviderForm";
import { createTestQueryClient } from "../utils/testQueryClient";

describe("ProviderForm Gemini draft tracking", () => {
  it("reports Gemini model edits as an outer dirty draft", async () => {
    const onDirtyChange = vi.fn();
    render(
      <QueryClientProvider client={createTestQueryClient()}>
        <ProviderForm
          appId="gemini"
          providerId="provider-1"
          submitLabel="保存"
          onSubmit={vi.fn()}
          onCancel={vi.fn()}
          onDirtyChange={onDirtyChange}
          initialData={{
            name: "Gemini provider",
            category: "custom",
            settingsConfig: {
              env: {
                GEMINI_API_KEY: "synthetic-key",
                GEMINI_MODEL: "gemini-old",
              },
              config: {},
            },
          }}
        />
      </QueryClientProvider>,
    );

    await waitFor(() => expect(onDirtyChange).toHaveBeenLastCalledWith(false));
    fireEvent.change(screen.getByLabelText("模型"), {
      target: { value: "gemini-new" },
    });
    await waitFor(() => expect(onDirtyChange).toHaveBeenLastCalledWith(true));
  });

  it("does not mark a new form dirty when the forced default profile initializes", async () => {
    const onDirtyChange = vi.fn();
    const queryClient = createTestQueryClient();
    render(
      <QueryClientProvider client={queryClient}>
        <ProviderForm
          appId="gemini"
          submitLabel="保存"
          onSubmit={vi.fn()}
          onCancel={vi.fn()}
          onDirtyChange={onDirtyChange}
        />
      </QueryClientProvider>,
    );

    // 105：策略查询已拔除，表单初始化强制 default 档案且不触发 dirty
    await waitFor(() => expect(onDirtyChange).toHaveBeenLastCalledWith(false));
  });
});
