import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { OfficialMigrationDialog } from "@/components/OfficialMigrationDialog";
import type { MigrationGate } from "@/types/migration";

const migrateMock = vi.fn();
const freshStartMock = vi.fn();
const restartMock = vi.fn();

vi.mock("@/lib/api/migration", () => ({
  migrationApi: {
    migrate: (...args: unknown[]) => migrateMock(...args),
    chooseFreshStart: (...args: unknown[]) => freshStartMock(...args),
  },
}));

vi.mock("@/lib/api/settings", () => ({
  settingsApi: {
    restart: (...args: unknown[]) => restartMock(...args),
  },
}));

const gate: MigrationGate = {
  status: "decisionRequired",
  sources: [
    {
      id: "sqlite-source",
      format: "sqlite",
      displayPath: "C:/Users/Test/.cc-switch/cc-switch.db",
      schemaVersion: 11,
      hasUserData: true,
    },
  ],
};

describe("OfficialMigrationDialog", () => {
  beforeEach(() => {
    migrateMock.mockReset();
    freshStartMock.mockReset();
    restartMock.mockReset();
  });

  it("retries safely and reports a successful migration without source values", async () => {
    migrateMock
      .mockRejectedValueOnce(new Error("SENTINEL_SECRET_FROM_SOURCE"))
      .mockResolvedValueOnce({
        providersImported: 4,
        universalProvidersImported: 1,
        currentSelectionMismatch: true,
        needsCredentialCount: 2,
        oauthAccountsImported: 3,
        oauthReloginRequired: true,
        omittedFieldPaths: ["commonConfig.codex.auth", "skills.symbolic-link"],
      });

    render(<OfficialMigrationDialog gate={gate} />);
    fireEvent.click(
      screen.getByRole("button", {
        name: "migration.official.actionMigrate",
      }),
    );

    expect(
      await screen.findByText("migration.official.failureTitle"),
    ).toBeInTheDocument();
    expect(screen.queryByText(/SENTINEL_SECRET_FROM_SOURCE/)).toBeNull();

    fireEvent.click(
      screen.getByRole("button", { name: "migration.official.actionRetry" }),
    );
    expect(
      await screen.findByText("migration.official.successTitle"),
    ).toBeInTheDocument();
    expect(
      screen.getByText("migration.official.selectionMismatch"),
    ).toBeInTheDocument();
    expect(screen.getByText("4")).toBeInTheDocument();
    expect(screen.getByText("1")).toBeInTheDocument();
    expect(screen.getByText("2")).toBeInTheDocument();
    expect(screen.getByText("3")).toBeInTheDocument();
    expect(
      screen.getByText("migration.official.needsCredentialWarning"),
    ).toBeInTheDocument();
    expect(
      screen.getByText("migration.official.oauthIndependenceWarning"),
    ).toBeInTheDocument();
    expect(
      screen.getByText("migration.official.oauthReloginWarning"),
    ).toBeInTheDocument();
    expect(screen.getByText("commonConfig.codex.auth")).toBeInTheDocument();
    expect(screen.getByText("skills.symbolic-link")).toBeInTheDocument();

    fireEvent.click(
      screen.getByRole("button", { name: "migration.official.actionRestart" }),
    );
    await waitFor(() => expect(restartMock).toHaveBeenCalledTimes(1));
  });

  it("retries a failed fresh-start decision without starting migration", async () => {
    freshStartMock
      .mockRejectedValueOnce(new Error("SENTINEL_FRESH_START_SECRET"))
      .mockResolvedValueOnce(true);

    render(<OfficialMigrationDialog gate={gate} />);
    fireEvent.click(
      screen.getByRole("button", {
        name: "migration.official.actionFreshStart",
      }),
    );
    fireEvent.click(
      screen.getByRole("button", {
        name: "migration.official.actionConfirmFresh",
      }),
    );

    expect(
      await screen.findByText("migration.official.failureTitle"),
    ).toBeInTheDocument();
    expect(screen.queryByText(/SENTINEL_FRESH_START_SECRET/)).toBeNull();

    fireEvent.click(
      screen.getByRole("button", { name: "migration.official.actionRetry" }),
    );

    expect(
      await screen.findByText("migration.official.freshSuccessTitle"),
    ).toBeInTheDocument();
    expect(freshStartMock).toHaveBeenCalledTimes(2);
    expect(migrateMock).not.toHaveBeenCalled();
  });

  it("reports skipped MCP servers and skills by name only without any configuration values", async () => {
    migrateMock.mockResolvedValueOnce({
      providersImported: 1,
      universalProvidersImported: 0,
      currentSelectionMismatch: false,
      needsCredentialCount: 0,
      oauthAccountsImported: 0,
      oauthReloginRequired: false,
      omittedFieldPaths: [],
      skippedMcpCount: 2,
      skippedMcpNames: ["Orphan MCP One", "Orphan MCP Two"],
      skippedSkillCount: 1,
      skippedSkillNames: ["Orphan Skill"],
    });

    render(<OfficialMigrationDialog gate={gate} />);
    fireEvent.click(
      screen.getByRole("button", { name: "migration.official.actionMigrate" }),
    );

    expect(
      await screen.findByText("migration.official.successTitle"),
    ).toBeInTheDocument();
    // 跳过的 MCP 名称与计数可见
    expect(screen.getByText("Orphan MCP One")).toBeInTheDocument();
    expect(screen.getByText("Orphan MCP Two")).toBeInTheDocument();
    // 跳过的 Skill 名称与计数可见
    expect(screen.getByText("Orphan Skill")).toBeInTheDocument();
    // 跳过说明出现
    expect(
      screen.getAllByText("migration.official.skippedHint").length,
    ).toBeGreaterThanOrEqual(1);

    fireEvent.click(
      screen.getByRole("button", { name: "migration.official.actionRestart" }),
    );
    await waitFor(() => expect(restartMock).toHaveBeenCalledTimes(1));
  });
});
