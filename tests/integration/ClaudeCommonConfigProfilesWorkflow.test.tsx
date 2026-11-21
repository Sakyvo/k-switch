import type { ReactNode } from "react";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { ClaudeCommonConfigProfiles } from "@/components/providers/forms/ClaudeCommonConfigProfiles";
import { providersApi } from "@/lib/api";

vi.mock("@/components/JsonEditor", () => ({
  default: ({
    value,
    onChange,
  }: {
    value: string;
    onChange: (value: string) => void;
  }) => (
    <textarea
      aria-label="profile-content-editor"
      value={value}
      onChange={(event) => onChange(event.target.value)}
    />
  ),
}));

vi.mock("@/components/common/FullScreenPanel", () => ({
  FullScreenPanel: ({
    isOpen,
    children,
    footer,
  }: {
    isOpen: boolean;
    children: ReactNode;
    footer?: ReactNode;
  }) =>
    isOpen ? (
      <div data-testid="profile-manager">
        {children}
        {footer}
      </div>
    ) : null,
}));

describe("Claude common-config profile React workflow", () => {
  it("creates, extracts, and saves through the real Tauri API boundary", async () => {
    const onProfileIdChange = vi.fn();
    render(
      <ClaudeCommonConfigProfiles
        profileId="claude-default"
        onProfileIdChange={onProfileIdChange}
        settingsConfig={JSON.stringify({
          env: {
            ANTHROPIC_API_KEY: "must-not-be-extracted",
            ANTHROPIC_BASE_URL: "https://provider.example",
            ANTHROPIC_MODEL: "provider-model",
            ANTHROPIC_DEFAULT_FABLE_MODEL: "provider-fable",
            SAFE_SHARED_SETTING: "keep-me",
          },
          permissions: { allow: ["Read"] },
        })}
      />,
    );

    await screen.findByRole("combobox");
    fireEvent.click(
      screen.getByRole("button", { name: "commonConfigProfiles.manage" }),
    );
    fireEvent.click(
      screen.getByRole("button", { name: "commonConfigProfiles.create" }),
    );

    expect(await screen.findByDisplayValue("new-config")).toBeInTheDocument();
    fireEvent.click(
      screen.getByRole("button", { name: "commonConfigProfiles.extract" }),
    );

    const extracted = await screen.findByLabelText("profile-content-editor");
    await waitFor(() =>
      expect(JSON.parse((extracted as HTMLTextAreaElement).value)).toEqual({
        env: { SAFE_SHARED_SETTING: "keep-me" },
        permissions: { allow: ["Read"] },
      }),
    );
    fireEvent.click(
      screen.getByRole("button", { name: "commonConfigProfiles.saveProfile" }),
    );

    await waitFor(async () => {
      const saved = (await providersApi.getCommonConfigProfiles("claude")).find(
        (profile) => profile.name === "new-config",
      );
      expect(saved).toBeDefined();
      expect(JSON.parse(saved!.content)).toEqual({
        env: { SAFE_SHARED_SETTING: "keep-me" },
        permissions: { allow: ["Read"] },
      });
    });
    expect(onProfileIdChange).not.toHaveBeenCalled();
  });
});
