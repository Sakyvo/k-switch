import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { describe, expect, it, vi } from "vitest";
import { render, screen, waitFor } from "@testing-library/react";
import CodexConfigEditor from "@/components/providers/forms/CodexConfigEditor";

const renderEditor = () => {
  const client = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  });
  return render(
    <QueryClientProvider client={client}>
      <CodexConfigEditor
        authValue='{"OPENAI_API_KEY":"placeholder"}'
        configValue={`model_provider = "custom"
model = "gpt-5.6-sol"
`}
        commonText={`model = "gpt-5.6-sol"
`}
        onAuthChange={vi.fn()}
        onRoutingChange={vi.fn()}
        authError=""
        configError=""
      />
    </QueryClientProvider>,
  );
};

const follows = (first: Element, second: Element) =>
  Boolean(
    first.compareDocumentPosition(second) & Node.DOCUMENT_POSITION_FOLLOWING,
  );

describe("CodexConfigEditor layered sections", () => {
  it("stacks routing, common, effective preview and the credential file in order", async () => {
    renderEditor();

    const routing = (await screen.findAllByText("供应商配置"))[0];
    const common = screen.getAllByText("通用配置")[0];
    const effective = screen.getAllByText("有效配置")[0];
    const credential = screen.getByText("codexConfig.authJson");

    expect(follows(routing, common)).toBe(true);
    expect(follows(common, effective)).toBe(true);
    expect(follows(effective, credential)).toBe(true);
  });

  it("renders the effective view as a read-only region", async () => {
    renderEditor();

    const region = await screen.findByRole("region", { name: "有效配置" });
    expect(region).toHaveAttribute("aria-readonly", "true");
  });

  it("distinguishes routing and common entries by background", async () => {
    renderEditor();

    await waitFor(
      () =>
        expect(
          document.querySelector('[data-source="routing"]'),
        ).toBeInTheDocument(),
      { timeout: 5000 },
    );

    const routingRow = document.querySelector('[data-source="routing"]');
    const commonRow = document.querySelector('[data-source="common"]');

    expect(routingRow).not.toBeNull();
    expect(commonRow).not.toBeNull();
    expect(routingRow?.className).not.toEqual(commonRow?.className);
  });
});
