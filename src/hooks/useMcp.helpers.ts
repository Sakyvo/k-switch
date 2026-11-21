import type { McpVariant } from "@/lib/api/mcp";
import type { AppId } from "@/lib/api/types";
import type { McpApps, McpServer, McpServersMap } from "@/types";

/** 磁盘行：由 MCP 变体派生，数据库只补充辅助元数据 */
export interface DiskMcpRow extends McpServer {
  contentHash: string;
  configPaths: string[];
  /** 与 configPaths 一一对应的应用，用于精确删除 */
  instanceApps: AppId[];
  /** 没有对应数据库记录 */
  isDiskOnly: boolean;
}

const EMPTY_APPS = (): McpApps => ({
  claude: false,
  codex: false,
  gemini: false,
  opencode: false,
  openclaw: false,
  pi: false,
  hermes: false,
});

/**
 * 由磁盘变体派生 MCP 列表行。
 *
 * 磁盘是唯一的内容真相来源：在任何应用配置里都不存在的数据库记录不会出现在列表中；
 * 有同名记录时只借用其描述、标签等辅助元数据。
 * ADR-0013：行身份恒为磁盘变体本身（名称 + 内容哈希），不再借用数据库 id——
 * 行操作（启停/编辑/删除）以「应用 + 磁盘条目名」直通磁盘。
 */
export function mergeDiscoveredMcp(
  variants: McpVariant[],
  serversMap: McpServersMap | undefined,
): Array<[string, DiskMcpRow]> {
  const byName = new Map<string, McpServer>();
  for (const record of Object.values(serversMap ?? {})) {
    if (!byName.has(record.name)) {
      byName.set(record.name, record);
    }
  }
  const claimed = new Set<string>();

  return variants.map((variant) => {
    const apps = EMPTY_APPS();
    const configPaths: string[] = [];
    const instanceApps: AppId[] = [];

    for (const instance of variant.instances) {
      configPaths.push(instance.configPath);
      instanceApps.push(instance.app);
      if (instance.app !== "claude-desktop") {
        apps[instance.app] = true;
      }
    }

    const match = byName.get(variant.name);
    const record = match && !claimed.has(match.id) ? match : undefined;
    if (record) claimed.add(record.id);

    const id = `variant:${variant.name}:${variant.contentHash}`;

    return [
      id,
      {
        ...record,
        id,
        name: variant.name,
        server: variant.instances[0]?.server ?? {},
        apps,
        contentHash: variant.contentHash,
        configPaths,
        instanceApps,
        isDiskOnly: !record,
      },
    ];
  });
}
