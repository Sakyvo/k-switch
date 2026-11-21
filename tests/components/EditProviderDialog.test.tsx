import { act, fireEvent, render, screen } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { EditProviderDialog } from "@/components/providers/EditProviderDialog";
import type { Provider } from "@/types";

const { getCurrentMock, getLiveSettingsMock } = vi.hoisted(() => ({
  getCurrentMock: vi.fn(),
  getLiveSettingsMock: vi.fn(),
}));

vi.mock("@/lib/api", async (importOriginal) => {
  const actual = await importOriginal<typeof import("@/lib/api")>();
  return {
    ...actual,
    providersApi: {
      ...actual.providersApi,
      getCurrent: (...args: unknown[]) => getCurrentMock(...args),
    },
    vscodeApi: {
      ...actual.vscodeApi,
      getLiveProviderSettings: (...args: unknown[]) =>
        getLiveSettingsMock(...args),
    },
  };
});

vi.mock("@/components/providers/forms/ProviderForm", () => ({
  ProviderForm: ({
    onDirtyChange,
    initialData,
  }: {
    onDirtyChange?: (isDirty: boolean) => void;
    initialData: { settingsConfig: Record<string, unknown> };
  }) => (
    <div>
      <button type="button" onClick={() => onDirtyChange?.(true)}>
        mark-provider-dirty
      </button>
      <output data-testid="initial-settings">
        {JSON.stringify(initialData.settingsConfig)}
      </output>
    </div>
  ),
}));

const provider: Provider = {
  id: "provider-1",
  name: "Profiled provider",
  category: "custom",
  settingsConfig: { baseOnly: true },
  meta: { commonConfigProfileId: "profile-a" },
};

describe("EditProviderDialog", () => {
  beforeEach(() => {
    vi.clearAllMocks();
    getCurrentMock.mockResolvedValue(null);
  });

  it("guards cancel, back, and Escape while the Claude provider draft is dirty", () => {
    const handleOpenChange = vi.fn();
    render(
      <EditProviderDialog
        open
        provider={provider}
        onOpenChange={handleOpenChange}
        onSubmit={vi.fn()}
        appId="claude"
      />,
    );

    fireEvent.click(
      screen.getByRole("button", { name: "mark-provider-dirty" }),
    );
    fireEvent.click(screen.getByRole("button", { name: "common.cancel" }));
    expect(
      screen.getByText("providerForm.unsavedExitTitle"),
    ).toBeInTheDocument();
    expect(handleOpenChange).not.toHaveBeenCalled();
    fireEvent.click(
      screen.getByRole("button", { name: "providerForm.continueEditing" }),
    );

    fireEvent.click(screen.getByRole("button", { name: "" }));
    expect(
      screen.getByText("providerForm.unsavedExitTitle"),
    ).toBeInTheDocument();
    fireEvent.click(
      screen.getByRole("button", { name: "providerForm.continueEditing" }),
    );

    fireEvent.keyDown(window, { key: "Escape" });
    expect(
      screen.getByText("providerForm.unsavedExitTitle"),
    ).toBeInTheDocument();
    fireEvent.click(
      screen.getByRole("button", { name: "providerForm.discardChanges" }),
    );
    expect(handleOpenChange).toHaveBeenCalledWith(false);
  });

  it("guards the same outer draft for Gemini", () => {
    const handleOpenChange = vi.fn();
    render(
      <EditProviderDialog
        open
        provider={provider}
        onOpenChange={handleOpenChange}
        onSubmit={vi.fn()}
        appId="gemini"
      />,
    );

    fireEvent.click(
      screen.getByRole("button", { name: "mark-provider-dirty" }),
    );
    fireEvent.click(screen.getByRole("button", { name: "common.cancel" }));
    expect(
      screen.getByText("providerForm.unsavedExitTitle"),
    ).toBeInTheDocument();
    expect(handleOpenChange).not.toHaveBeenCalled();
  });

  it("guards header close X while the draft is dirty, closes immediately when clean", () => {
    const handleOpenChange = vi.fn();
    render(
      <EditProviderDialog
        open
        provider={provider}
        onOpenChange={handleOpenChange}
        onSubmit={vi.fn()}
        appId="claude"
      />,
    );

    // 干净状态：X 直接关闭
    fireEvent.click(screen.getByRole("button", { name: "common.close" }));
    expect(handleOpenChange).toHaveBeenCalledWith(false);

    handleOpenChange.mockClear();

    // 脏状态：X 与取消/返回同语义，先弹放弃确认
    fireEvent.click(
      screen.getByRole("button", { name: "mark-provider-dirty" }),
    );
    fireEvent.click(screen.getByRole("button", { name: "common.close" }));
    expect(
      screen.getByText("providerForm.unsavedExitTitle"),
    ).toBeInTheDocument();
    expect(handleOpenChange).not.toHaveBeenCalled();
    fireEvent.click(
      screen.getByRole("button", { name: "providerForm.discardChanges" }),
    );
    expect(handleOpenChange).toHaveBeenCalledWith(false);
  });

  it("uses the database base instead of live effective settings for a profiled provider", async () => {
    getCurrentMock.mockResolvedValue("provider-1");
    getLiveSettingsMock.mockResolvedValue({
      baseOnly: true,
      profileOnly: true,
    });

    render(
      <EditProviderDialog
        open
        provider={provider}
        onOpenChange={vi.fn()}
        onSubmit={vi.fn()}
        appId="claude"
      />,
    );
    await act(async () => {
      await Promise.resolve();
      await Promise.resolve();
    });

    expect(screen.getByTestId("initial-settings")).toHaveTextContent(
      '{"baseOnly":true}',
    );
    expect(getLiveSettingsMock).not.toHaveBeenCalled();
  });
});
