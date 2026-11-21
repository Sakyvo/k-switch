import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { describe, expect, it, vi } from "vitest";
import { render, screen } from "@testing-library/react";
import GeminiConfigEditor from "@/components/providers/forms/GeminiConfigEditor";
import { ClaudeLayeredConfigEditor } from "@/components/providers/forms/ClaudeLayeredConfigEditor";
import { MergedConfigPreview } from "@/components/providers/forms/MergedConfigPreview";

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

const withClient = (ui: React.ReactElement) => {
  const client = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  });
  return render(
    <QueryClientProvider client={client}>{ui}</QueryClientProvider>,
  );
};

const follows = (first: Element, second: Element) =>
  Boolean(
    first.compareDocumentPosition(second) & Node.DOCUMENT_POSITION_FOLLOWING,
  );

describe("Claude and Gemini layered editors", () => {
  it("stacks routing, common and effective sections in the Claude editor", async () => {
    withClient(
      <ClaudeLayeredConfigEditor
        value="{}"
        onChange={vi.fn()}
        commonText="{}"
      />,
    );

    // 113：编辑器内不再重复“通用配置”标题（由表单按钮行统一承担），
    // 段落顺序断言改为「路由配置 → 有效配置预览」。
    const routing = (await screen.findAllByText("供应商配置"))[0];
    const effective = screen.getAllByText("有效配置")[0];

    expect(follows(routing, effective)).toBe(true);
    expect(
      await screen.findByRole("region", { name: "有效配置" }),
    ).toHaveAttribute("aria-readonly", "true");
  });

  it("stacks routing, common and merged sections in the Gemini editor", async () => {
    withClient(
      <GeminiConfigEditor
        envValue="{}"
        configValue="{}"
        commonText="{}"
        onEnvChange={vi.fn()}
        onConfigChange={vi.fn()}
        envError=""
        configError=""
      />,
    );

    const routing = (await screen.findAllByText("供应商配置"))[0];
    const common = screen.getAllByText("通用配置")[0];
    const effective = screen.getAllByText("有效配置")[0];

    expect(follows(routing, common)).toBe(true);
    expect(follows(common, effective)).toBe(true);
    expect(
      await screen.findByRole("region", { name: "有效配置" }),
    ).toHaveAttribute("aria-readonly", "true");
  });
});

describe("merged view local-route overlay", () => {
  it("marks overlaid fields distinctly from routing and common", () => {
    render(
      <MergedConfigPreview
        layered={{
          routing: { model_provider: "custom" },
          common: { model: "gpt-5.6-sol" },
          merged: { model_provider: "cc-switch-proxy", model: "gpt-5.6-sol" },
          provenance: [
            { path: "model_provider", source: "localRouteOverlay" },
            { path: "model", source: "common" },
          ],
        }}
      />,
    );

    const overlay = document.querySelector('[data-source="localRouteOverlay"]');
    const common = document.querySelector('[data-source="common"]');

    expect(overlay).not.toBeNull();
    expect(common).not.toBeNull();
    expect(overlay?.className).not.toEqual(common?.className);
    expect(overlay?.textContent).toContain("model_provider");
  });
});
