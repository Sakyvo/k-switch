import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";
import { CommonConfigProfiles } from "@/components/providers/forms/CommonConfigProfiles";

vi.mock("sonner", () => ({
  toast: { success: vi.fn(), error: vi.fn(), info: vi.fn() },
}));

vi.mock("@/components/providers/forms/CommonConfigEditor", () => ({
  CommonConfigEditor: ({
    value,
    onChange,
  }: {
    value: string;
    onChange: (value: string) => void;
  }) => (
    <textarea
      aria-label="profile-content"
      value={value}
      onChange={(event) => onChange(event.target.value)}
    />
  ),
}));

const openManager = async () => {
  render(
    <CommonConfigProfiles
      appId="codex"
      profileId={null}
      onProfileIdChange={vi.fn()}
      settingsConfig="{}"
    />,
  );
  fireEvent.click(
    await screen.findByRole("button", { name: /commonConfigProfiles\.manage/ }),
  );
};

describe("CommonConfigProfiles template actions", () => {
  it("keeps the apply action unavailable for the default profile", async () => {
    await openManager();

    const apply = await screen.findByRole("button", { name: "应用到磁盘" });
    expect(apply).toBeDisabled();
  });

  it("does not offer a copy-default action", async () => {
    await openManager();

    expect(screen.queryByText(/复制 default 为新档案/)).toBeNull();
  });
});
