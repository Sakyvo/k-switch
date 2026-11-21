import { describe, expect, it } from "vitest";
import { mergeDiscoveredSkills } from "@/hooks/useSkills.helpers";
import type { InstalledSkill, SkillVariant } from "@/lib/api/skills";

const variant = (overrides: Partial<SkillVariant> = {}): SkillVariant => ({
  contentHash: "hash-a",
  name: "Alpha",
  description: "Alpha skill",
  directories: ["alpha"],
  hasDirectoryDifference: false,
  instances: [
    {
      location: "claude",
      directory: "alpha",
      path: "/home/user/.claude/skills/alpha",
      isSymlink: false,
      contentHash: "hash-a",
      name: "Alpha",
    },
  ],
  ...overrides,
});

const installed = (
  overrides: Partial<InstalledSkill> = {},
): InstalledSkill => ({
  id: "db-alpha",
  name: "Alpha",
  directory: "alpha",
  apps: {
    claude: true,
    codex: false,
    gemini: false,
    opencode: false,
    openclaw: false,
    hermes: false,
  },
  installedAt: 0,
  updatedAt: 0,
  ...overrides,
});

describe("mergeDiscoveredSkills", () => {
  it("derives rows from disk regardless of database records", () => {
    const rows = mergeDiscoveredSkills([variant()], []);

    expect(rows).toHaveLength(1);
    expect(rows[0].name).toBe("Alpha");
    expect(rows[0].isDiskOnly).toBe(true);
    expect(rows[0].paths).toEqual(["/home/user/.claude/skills/alpha"]);
    expect(rows[0].apps.claude).toBe(true);
  });

  it("omits a database record that has no disk instance", () => {
    const rows = mergeDiscoveredSkills([], [installed({ id: "ghost" })]);

    expect(rows).toEqual([]);
  });

  it("carries database auxiliary metadata onto the matching disk row", () => {
    const rows = mergeDiscoveredSkills(
      [variant()],
      [installed({ repoOwner: "acme", repoName: "skills" })],
    );

    expect(rows[0].id).toBe("db-alpha");
    expect(rows[0].repoOwner).toBe("acme");
    expect(rows[0].isDiskOnly).toBe(false);
  });

  it("reports every application and path of an aggregated variant", () => {
    const rows = mergeDiscoveredSkills(
      [
        variant({
          instances: [
            {
              location: "claude",
              directory: "alpha",
              path: "/home/user/.claude/skills/alpha",
              isSymlink: false,
              contentHash: "hash-a",
              name: "Alpha",
            },
            {
              location: "codex",
              directory: "alpha-renamed",
              path: "/home/user/.codex/skills/alpha-renamed",
              isSymlink: false,
              contentHash: "hash-a",
              name: "Alpha",
            },
          ],
          directories: ["alpha", "alpha-renamed"],
          hasDirectoryDifference: true,
        }),
      ],
      [],
    );

    expect(rows[0].apps.claude).toBe(true);
    expect(rows[0].apps.codex).toBe(true);
    expect(rows[0].paths).toEqual([
      "/home/user/.claude/skills/alpha",
      "/home/user/.codex/skills/alpha-renamed",
    ]);
    expect(rows[0].hasDirectoryDifference).toBe(true);
  });

  it("keeps same-name variants with different content apart", () => {
    const rows = mergeDiscoveredSkills(
      [
        variant(),
        variant({
          contentHash: "hash-b",
          instances: [
            {
              location: "codex",
              directory: "alpha",
              path: "/home/user/.codex/skills/alpha",
              isSymlink: false,
              contentHash: "hash-b",
              name: "Alpha",
            },
          ],
        }),
      ],
      [installed()],
    );

    expect(rows).toHaveLength(2);
    expect(new Set(rows.map((row) => row.contentHash)).size).toBe(2);
  });

  it("marks the shared location without treating it as an application", () => {
    const rows = mergeDiscoveredSkills(
      [
        variant({
          instances: [
            {
              location: "shared",
              directory: "alpha",
              path: "/home/user/.agents/skills/alpha",
              isSymlink: false,
              contentHash: "hash-a",
              name: "Alpha",
            },
          ],
        }),
      ],
      [],
    );

    expect(rows[0].locations).toEqual(["shared"]);
    expect(rows[0].apps.claude).toBe(false);
  });
});
