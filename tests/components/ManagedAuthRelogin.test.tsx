import { render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { CopilotAuthSection } from "@/components/providers/forms/CopilotAuthSection";
import { CodexOAuthSection } from "@/components/providers/forms/CodexOAuthSection";

const sharedState = {
  defaultAccountId: "needs-login",
  migrationError: null,
  migrationOrigin: "official-cc-switch",
  hasAnyAccount: true,
  pollingState: "idle" as const,
  deviceCode: null,
  error: null,
  isPolling: false,
  isAddingAccount: false,
  isRemovingAccount: false,
  isSettingDefaultAccount: false,
  addAccount: vi.fn(),
  removeAccount: vi.fn(),
  setDefaultAccount: vi.fn(),
  cancelAuth: vi.fn(),
  logout: vi.fn(),
};

const accounts = [
  {
    id: "needs-login",
    provider: "github_copilot" as const,
    login: "needs-login@example.com",
    avatar_url: null,
    authenticated_at: 1,
    is_default: true,
    github_domain: "github.com",
    needs_relogin: true,
  },
  {
    id: "healthy",
    provider: "github_copilot" as const,
    login: "healthy@example.com",
    avatar_url: null,
    authenticated_at: 2,
    is_default: false,
    github_domain: "github.com",
    needs_relogin: false,
  },
];

vi.mock("@/components/providers/forms/hooks/useCopilotAuth", () => ({
  useCopilotAuth: () => ({ ...sharedState, accounts }),
}));

vi.mock("@/components/providers/forms/hooks/useCodexOauth", () => ({
  useCodexOauth: () => ({
    ...sharedState,
    accounts: accounts.map((account) => ({
      ...account,
      provider: "codex_oauth" as const,
    })),
  }),
}));

describe("managed OAuth re-login state", () => {
  it("marks only the affected Copilot account", () => {
    render(<CopilotAuthSection />);

    expect(screen.getAllByText("copilot.reloginRequired")).toHaveLength(1);
    expect(screen.getByText("needs-login@example.com")).toBeInTheDocument();
    expect(screen.getByText("healthy@example.com")).toBeInTheDocument();
  });

  it("marks only the affected Codex OAuth account", () => {
    render(<CodexOAuthSection />);

    expect(screen.getAllByText("codexOauth.reloginRequired")).toHaveLength(1);
    expect(screen.getByText("needs-login@example.com")).toBeInTheDocument();
    expect(screen.getByText("healthy@example.com")).toBeInTheDocument();
  });
});
