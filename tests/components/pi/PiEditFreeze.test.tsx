import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import PiPage from "@/components/pi/PiPage";
import { piApi } from "@/lib/api/pi";

vi.mock("@/lib/api/pi", () => ({
  piApi: {
    getSnapshot: vi.fn(),
    getRawText: vi.fn(),
    saveRawText: vi.fn(),
    watch: vi.fn(),
    unwatch: vi.fn(),
    onModelsChanged: vi.fn(),
  },
  piHeaderTemplatesApi: {
    list: vi.fn().mockResolvedValue({ templates: [] }),
    upsert: vi.fn(),
    remove: vi.fn(),
    parsePaste: vi.fn(),
    validate: vi.fn(),
  },
}));

vi.mock("@/lib/api/settings", () => ({
  settingsApi: {
    pickDirectory: vi.fn(),
    openExternal: vi.fn(),
  },
}));

const mockedPi = vi.mocked(piApi, true);

const loadedSnapshot = {
  path: "C:\\Users\\tester\\.pi\\agent\\models.json",
  state: "loaded" as const,
  providers: [
    {
      key: "胖猫商店",
      config: {
        api: "openai-completions",
        apiKey: "sk-1",
        baseUrl: "https://a.example/v1",
        models: [{ id: "gpt-4o" }],
      },
      builtinInheritance: false,
      modelsCount: 1,
    },
  ],
};

const renderPage = () => {
  const client = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  });
  return render(
    <QueryClientProvider client={client}>
      <PiPage />
    </QueryClientProvider>,
  );
};

describe("PiPage 编辑供应商的假死（071）", () => {
  it("点击编辑后表单应打开并可交互", async () => {
    mockedPi.watch.mockResolvedValue({ watchId: 1, snapshot: loadedSnapshot });
    mockedPi.unwatch.mockResolvedValue(undefined);
    mockedPi.onModelsChanged.mockResolvedValue(() => {});
    mockedPi.getSnapshot.mockResolvedValue(loadedSnapshot);

    renderPage();

    await waitFor(() => {
      expect(screen.getAllByText("胖猫商店").length).toBeGreaterThan(0);
    });

    fireEvent.click(screen.getByTitle("common.edit"));

    // 若渲染进入死循环，这两条断言会超时
    await waitFor(() => {
      expect(screen.getByText("pi.form.editTitle")).toBeInTheDocument();
    });

    const nameField = document.getElementById("pi-key") as HTMLInputElement;
    await waitFor(() => {
      expect(nameField.value).toBe("胖猫商店");
    });

    fireEvent.change(nameField, { target: { value: "胖猫改" } });
    expect(nameField.value).toBe("胖猫改");
  });
});
