import { describe, expect, it } from "vitest";
import { mergeDiscoveredMcp } from "@/hooks/useMcp.helpers";
import type { McpVariant } from "@/lib/api/mcp";
import type { McpServer } from "@/types";

const variant = (overrides: Partial<McpVariant> = {}): McpVariant => ({
  name: "context7",
  contentHash: "hash-a",
  instances: [
    {
      app: "claude",
      name: "context7",
      configPath: "/home/user/.claude.json",
      contentHash: "hash-a",
      server: { command: "npx", args: ["-y", "ctx"] },
    },
  ],
  ...overrides,
});

const record = (overrides: Partial<McpServer> = {}): McpServer => ({
  id: "db-context7",
  name: "context7",
  server: { command: "npx" },
  apps: {
    claude: true,
    codex: false,
    gemini: false,
    opencode: false,
    openclaw: false,
    pi: false,
    hermes: false,
  },
  ...overrides,
});

describe("mergeDiscoveredMcp", () => {
  it("derives rows from disk regardless of database records", () => {
    const rows = mergeDiscoveredMcp([variant()], {});

    expect(rows).toHaveLength(1);
    expect(rows[0][1].name).toBe("context7");
    expect(rows[0][1].apps.claude).toBe(true);
    expect(rows[0][1].configPaths).toEqual(["/home/user/.claude.json"]);
    expect(rows[0][1].isDiskOnly).toBe(true);
  });

  it("omits a database record that exists in no application config", () => {
    const rows = mergeDiscoveredMcp([], { ghost: record({ id: "ghost" }) });

    expect(rows).toEqual([]);
  });

  it("行身份来自磁盘变体（名称+内容哈希），数据库仅补充展示元数据", () => {
    const rows = mergeDiscoveredMcp([variant()], {
      "db-context7": record({ description: "文档工具", tags: ["stdio"] }),
    });

    // 行 id 不再借用数据库记录 id（ADR-0013：操作以磁盘发现项为身份）
    expect(rows[0][0]).toBe("variant:context7:hash-a");
    expect(rows[0][1].isDiskOnly).toBe(false);
    expect(rows[0][1].description).toBe("文档工具");
    expect(rows[0][1].tags).toEqual(["stdio"]);
    // 行的内容与启用态仍全部来自磁盘
    expect(rows[0][1].server).toEqual({ command: "npx", args: ["-y", "ctx"] });
    expect(rows[0][1].apps.claude).toBe(true);
  });

  it("reports every application and holding file of an aggregated variant", () => {
    const rows = mergeDiscoveredMcp(
      [
        variant({
          instances: [
            {
              app: "claude",
              name: "context7",
              configPath: "/home/user/.claude.json",
              contentHash: "hash-a",
              server: { command: "npx" },
            },
            {
              app: "codex",
              name: "context7",
              configPath: "/home/user/.codex/config.toml",
              contentHash: "hash-a",
              server: { command: "npx" },
            },
          ],
        }),
      ],
      {},
    );

    expect(rows[0][1].apps.claude).toBe(true);
    expect(rows[0][1].apps.codex).toBe(true);
    expect(rows[0][1].configPaths).toEqual([
      "/home/user/.claude.json",
      "/home/user/.codex/config.toml",
    ]);
  });

  it("keeps same-name servers with different content apart", () => {
    const rows = mergeDiscoveredMcp(
      [
        variant(),
        variant({
          contentHash: "hash-b",
          instances: [
            {
              app: "codex",
              name: "context7",
              configPath: "/home/user/.codex/config.toml",
              contentHash: "hash-b",
              server: { command: "other" },
            },
          ],
        }),
      ],
      { "db-context7": record() },
    );

    expect(rows).toHaveLength(2);
    expect(new Set(rows.map(([, row]) => row.contentHash)).size).toBe(2);
  });
});
