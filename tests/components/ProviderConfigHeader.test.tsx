import {
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from "@testing-library/react";
import { QueryClientProvider } from "@tanstack/react-query";
import { beforeAll, describe, expect, it, vi } from "vitest";
import { ProviderForm } from "@/components/providers/forms/ProviderForm";
import { FullScreenPanel } from "@/components/common/FullScreenPanel";
import { createTestQueryClient } from "../utils/testQueryClient";

beforeAll(() => {
  Range.prototype.getClientRects ??= () => [] as unknown as DOMRectList;
  Range.prototype.getBoundingClientRect ??= () => new DOMRect();
});

describe("provider configuration header", () => {
  it.each([
    ["claude", "edit"],
    ["codex", "edit"],
    ["gemini", "edit"],
    ["claude", "add"],
    ["codex", "add"],
    ["gemini", "add"],
  ] as const)(
    "opens %s %s configuration from a single icon without closing its parent",
    async (appId, mode) => {
      const onClose = vi.fn();
      const client = createTestQueryClient();
      render(
        <QueryClientProvider client={client}>
          <FullScreenPanel
            isOpen
            title="Provider"
            onClose={onClose}
            showCloseButton
          >
            <ProviderForm
              appId={appId}
              submitLabel="Save provider"
              onSubmit={vi.fn()}
              onCancel={onClose}
              initialData={
                mode === "add"
                  ? undefined
                  : {
                      name: "Fixture",
                      category: "custom",
                      settingsConfig:
                        appId === "codex" ? { auth: {}, config: "" } : {},
                    }
              }
            />
          </FullScreenPanel>
        </QueryClientProvider>,
      );
      const entry = await screen.findByTestId("config-manage-entry");
      expect(entry).toHaveAccessibleName("配置管理");
      expect(entry.textContent).toBe("");
      const title = screen.getByRole("heading", { name: "Provider" });
      expect(
        within(title.parentElement!).getByTestId("config-manage-entry"),
      ).toBe(entry);
      fireEvent.click(entry);
      expect(
        await screen.findByRole("tab", {
          name: "layeredConfig.routingSection",
        }),
      ).toBeInTheDocument();
      fireEvent.keyDown(window, { key: "Escape" });
      await waitFor(() =>
        expect(
          screen.queryByRole("tab", { name: "layeredConfig.routingSection" }),
        ).not.toBeInTheDocument(),
      );
      expect(onClose).not.toHaveBeenCalled();
      expect(screen.getAllByTestId("config-manage-entry")).toHaveLength(1);
    },
  );
});
