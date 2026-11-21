import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { QueryClientProvider } from "@tanstack/react-query";
import type { ComponentProps } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { ClaudeDesktopProviderForm } from "@/components/providers/forms/ClaudeDesktopProviderForm";
import { createTestQueryClient } from "../utils/testQueryClient";

const { getClaudeDesktopDefaultRoutes } = vi.hoisted(() => ({
  getClaudeDesktopDefaultRoutes: vi.fn(),
}));

vi.mock("@/lib/api/providers", () => ({
  providersApi: {
    getClaudeDesktopDefaultRoutes,
  },
}));

const ORIGINAL_DESKTOP_ROUTES = [
  {
    routeId: "claude-sonnet-4-6",
    envKey: "ANTHROPIC_DEFAULT_SONNET_MODEL",
    supports1m: true,
  },
  {
    routeId: "claude-opus-4-7",
    envKey: "ANTHROPIC_DEFAULT_OPUS_MODEL",
    supports1m: true,
  },
  {
    routeId: "claude-haiku-4-5",
    envKey: "ANTHROPIC_DEFAULT_HAIKU_MODEL",
    supports1m: true,
  },
];

const FABLE_DESKTOP_ROUTES = [
  {
    routeId: "claude-fable-5",
    envKey: "ANTHROPIC_DEFAULT_FABLE_MODEL",
    supports1m: true,
  },
  ...ORIGINAL_DESKTOP_ROUTES,
];

function renderForm(
  initialData: ComponentProps<typeof ClaudeDesktopProviderForm>["initialData"],
) {
  const queryClient = createTestQueryClient();
  const rendered = render(
    <QueryClientProvider client={queryClient}>
      <ClaudeDesktopProviderForm
        submitLabel="保存"
        onSubmit={vi.fn()}
        onCancel={vi.fn()}
        initialData={initialData}
      />
    </QueryClientProvider>,
  );
  return { ...rendered, queryClient };
}

describe("ClaudeDesktopProviderForm", () => {
  beforeEach(() => {
    getClaudeDesktopDefaultRoutes.mockReset();
    getClaudeDesktopDefaultRoutes.mockResolvedValue(FABLE_DESKTOP_ROUTES);
  });

  it("编辑模型映射的菜单显示名时保持输入框焦点", () => {
    renderForm({
      name: "Proxy Provider",
      settingsConfig: {
        env: {
          ANTHROPIC_BASE_URL: "https://api.example.com",
          ANTHROPIC_AUTH_TOKEN: "sk-test",
        },
      },
      meta: {
        claudeDesktopMode: "proxy",
        claudeDesktopModelRoutes: {
          "claude-old": {
            model: "upstream-old",
          },
        },
      },
    });

    const input = screen.getByPlaceholderText(
      "DeepSeek V4 Pro",
    ) as HTMLInputElement;
    input.focus();

    fireEvent.change(input, { target: { value: "DeepSeek V4 Pro" } });

    const currentInput = screen.getByPlaceholderText(
      "DeepSeek V4 Pro",
    ) as HTMLInputElement;
    expect(currentInput).toHaveValue("DeepSeek V4 Pro");
    expect(document.activeElement).toBe(currentInput);
  });

  it("编辑直连模型列表的模型 ID 时保持输入框焦点", () => {
    renderForm({
      name: "Direct Provider",
      settingsConfig: {
        env: {
          ANTHROPIC_BASE_URL: "https://api.example.com",
          ANTHROPIC_AUTH_TOKEN: "sk-test",
        },
      },
      meta: {
        claudeDesktopMode: "direct",
        claudeDesktopModelRoutes: {
          "claude-old": {
            model: "claude-old",
          },
        },
      },
    });

    const input = screen.getByPlaceholderText(
      "claude-deepseek-chat",
    ) as HTMLInputElement;
    input.focus();

    fireEvent.change(input, { target: { value: "claude-12345" } });

    const currentInput = screen.getByPlaceholderText(
      "claude-deepseek-chat",
    ) as HTMLInputElement;
    expect(currentInput).toHaveValue("claude-12345");
    expect(document.activeElement).toBe(currentInput);
  });

  it("将已有 Fable 路由识别为 Fable 角色", async () => {
    renderForm({
      name: "Fable Provider",
      settingsConfig: {
        env: {
          ANTHROPIC_BASE_URL: "https://api.example.com",
          ANTHROPIC_AUTH_TOKEN: "sk-test",
        },
      },
      meta: {
        claudeDesktopMode: "proxy",
        claudeDesktopModelRoutes: {
          "claude-fable-5": {
            model: "upstream-fable",
          },
        },
      },
    });

    await waitFor(() => {
      expect(
        screen
          .getAllByRole("combobox")
          .some((combobox) => combobox.textContent === "Fable"),
      ).toBe(true);
    });
  });

  it("旧版或未知 Claude Desktop 保持原三角色", async () => {
    getClaudeDesktopDefaultRoutes.mockResolvedValue(ORIGINAL_DESKTOP_ROUTES);
    const { queryClient } = renderForm({
      name: "Unsupported Fable Provider",
      settingsConfig: {
        env: {
          ANTHROPIC_BASE_URL: "https://api.example.com",
          ANTHROPIC_AUTH_TOKEN: "sk-test",
        },
      },
      meta: {
        claudeDesktopMode: "proxy",
        claudeDesktopModelRoutes: {
          "claude-fable-5": {
            model: "upstream-fable",
          },
        },
      },
    });

    await waitFor(() => {
      expect(queryClient.getQueryData(["claudeDesktopDefaultRoutes"])).toEqual(
        ORIGINAL_DESKTOP_ROUTES,
      );
    });
    expect(
      screen
        .getAllByRole("combobox")
        .some((combobox) => combobox.textContent === "Fable"),
    ).toBe(false);
  });
});
