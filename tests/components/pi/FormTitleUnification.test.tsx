import { render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";

import { PiProviderFormPanel } from "@/components/pi/PiProviderFormPanel";
import { EditProviderDialog } from "@/components/providers/EditProviderDialog";
import type { Provider } from "@/types";

vi.mock("@/lib/api", () => ({
  providersApi: {
    checkProviderName: vi.fn().mockResolvedValue({ exists: false }),
    getCustomEndpoints: vi.fn().mockResolvedValue({}),
    getLiveProvider: vi.fn().mockResolvedValue(null),
    getCurrent: vi.fn().mockResolvedValue(null),
  },
  openclawApi: {},
  vscodeApi: {},
}));

const renderPiForm = () =>
  render(
    <PiProviderFormPanel
      open
      onOpenChange={vi.fn()}
      initial={{ key: "PM", config: { baseUrl: "https://a.example/v1" } }}
      originalKey="PM"
      existingKeys={["PM"]}
      onSave={vi.fn()}
    />,
  );

const claudeProvider = {
  id: "p1",
  name: "Any Akane",
  category: "custom",
  settingsConfig: {},
  meta: {},
} as unknown as Provider;

const renderWithQuery = (ui: React.ReactElement) => {
  const client = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  });
  return render(
    <QueryClientProvider client={client}>{ui}</QueryClientProvider>,
  );
};

describe("表单标题与字段统一(091)", () => {
  it("pi 表单无头像选框（100：preview 图标已拔除）", () => {
    renderPiForm();
    expect(screen.queryByTitle("PM")).toBeNull();
  });

  it("pi 表单字段名统一为 名称 / base url", () => {
    renderPiForm();
    expect(screen.getByText("pi.form.key")).toBeInTheDocument();
    expect(screen.getByText("pi.form.baseUrl")).toBeInTheDocument();
  });

  it("Claude 编辑标题带应用分类", () => {
    renderWithQuery(
      <EditProviderDialog
        open
        provider={claudeProvider}
        onOpenChange={vi.fn()}
        onSubmit={vi.fn()}
        appId="claude"
      />,
    );

    expect(screen.getByText("provider.editProviderNamed")).toBeInTheDocument();
  });

  it("Codex 编辑标题同样带应用分类", () => {
    renderWithQuery(
      <EditProviderDialog
        open
        provider={claudeProvider}
        onOpenChange={vi.fn()}
        onSubmit={vi.fn()}
        appId="codex"
      />,
    );

    expect(screen.getByText("provider.editProviderNamed")).toBeInTheDocument();
  });
});
