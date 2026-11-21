import { render, renderHook, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { ModelTestConfigPanel } from "@/components/modeltest/ModelTestConfigPanel";
import { useModelTestConfigDraft } from "@/hooks/useModelTestConfigDraft";
import { getStreamCheckConfig } from "@/lib/api/model-test";

vi.mock("@/lib/api/model-test", () => ({
  getStreamCheckConfig: vi.fn(),
  saveStreamCheckConfig: vi.fn(),
}));

const draft = {
  timeoutSecs: "45",
  maxRetries: "2",
  degradedThresholdMs: "6000",
  claudeModel: "claude-haiku-4-5-20251001",
  codexModel: "gpt-6-astra@low",
  geminiModel: "gemini-3-flash-preview",
  testPrompt: "Who are you?",
};

describe("ModelTestConfigPanel", () => {
  it("renders the supplied draft and carries no inline save action", () => {
    render(
      <ModelTestConfigPanel
        draft={draft}
        onChange={vi.fn()}
        isLoading={false}
        error={null}
      />,
    );

    expect(screen.getByLabelText("streamCheck.codexModel")).toHaveValue(
      "gpt-6-astra@low",
    );
    expect(screen.queryByText("common.save")).not.toBeInTheDocument();
  });
});

describe("useModelTestConfigDraft defaults", () => {
  beforeEach(() => {
    vi.mocked(getStreamCheckConfig).mockRejectedValue(new Error("unavailable"));
  });

  it("keeps the current Codex target when stored settings cannot be loaded", async () => {
    const { result } = renderHook(() => useModelTestConfigDraft(true));

    await waitFor(() => expect(result.current.isLoading).toBe(false));

    expect(result.current.draft.codexModel).toBe("gpt-6-astra@low");
    expect(result.current.error).toContain("unavailable");
    expect(result.current.isDirty).toBe(false);
  });
});
