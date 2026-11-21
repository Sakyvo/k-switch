import { render } from "@testing-library/react";
import { QueryClientProvider } from "@tanstack/react-query";
import { describe, expect, it, vi } from "vitest";
import { ProviderForm } from "@/components/providers/forms/ProviderForm";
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

describe("ProviderForm 图标选择区拔除（098）", () => {
  it.each(["claude", "codex"] as const)("%s 表单无图标选择与选色入口", (id) => {
    const { container } = renderAddForm(id);
    expect(container.textContent).not.toContain("providerIcon.");
  });
});
