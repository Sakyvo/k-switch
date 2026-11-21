import { invoke } from "@tauri-apps/api/core";
import type {
  McpConfigResponse,
  McpServer,
  McpServerSpec,
  McpServersMap,
  McpStatus,
} from "@/types";
import type { AppId } from "./types";

export const mcpApi = {
  async getStatus(): Promise<McpStatus> {
    return await invoke("get_claude_mcp_status");
  },

  async readConfig(): Promise<string | null> {
    return await invoke("read_claude_mcp_config");
  },

  async upsertServer(
    id: string,
    spec: McpServerSpec | Record<string, any>,
  ): Promise<boolean> {
    return await invoke("upsert_claude_mcp_server", { id, spec });
  },

  async deleteServer(id: string): Promise<boolean> {
    return await invoke("delete_claude_mcp_server", { id });
  },

  async validateCommand(cmd: string): Promise<boolean> {
    return await invoke("validate_mcp_command", { cmd });
  },

  /**
   * @deprecated 使用 getAllServers() 代替（v3.7.0+）
   */
  async getConfig(app: AppId = "claude"): Promise<McpConfigResponse> {
    return await invoke("get_mcp_config", { app });
  },

  /**
   * @deprecated 使用 upsertUnifiedServer() 代替（v3.7.0+）
   */
  async upsertServerInConfig(
    app: AppId,
    id: string,
    spec: McpServer,
    options?: { syncOtherSide?: boolean },
  ): Promise<boolean> {
    const payload = {
      app,
      id,
      spec,
      ...(options?.syncOtherSide !== undefined
        ? { syncOtherSide: options.syncOtherSide }
        : {}),
    };
    return await invoke("upsert_mcp_server_in_config", payload);
  },

  /**
   * @deprecated 使用 deleteUnifiedServer() 代替（v3.7.0+）
   */
  async deleteServerInConfig(
    app: AppId,
    id: string,
    options?: { syncOtherSide?: boolean },
  ): Promise<boolean> {
    const payload = {
      app,
      id,
      ...(options?.syncOtherSide !== undefined
        ? { syncOtherSide: options.syncOtherSide }
        : {}),
    };
    return await invoke("delete_mcp_server_in_config", payload);
  },

  /**
   * @deprecated 使用 toggleApp() 代替（v3.7.0+）
   */
  async setEnabled(app: AppId, id: string, enabled: boolean): Promise<boolean> {
    return await invoke("set_mcp_enabled", { app, id, enabled });
  },

  // ========================================================================
  // v3.7.0 新增：统一 MCP 管理 API
  // ========================================================================

  /**
   * 获取所有 MCP 服务器（统一结构）
   */
  async getAllServers(): Promise<McpServersMap> {
    return await invoke("get_mcp_servers");
  },

  /**
   * 添加或更新 MCP 服务器（统一结构）
   */
  async upsertUnifiedServer(server: McpServer): Promise<void> {
    return await invoke("upsert_mcp_server", { server });
  },

  /**
   * 删除 MCP 服务器
   */
  async deleteUnifiedServer(id: string): Promise<boolean> {
    return await invoke("delete_mcp_server", { id });
  },

  /**
   * 切换 MCP 服务器在指定应用的启用状态
   * @deprecated 磁盘直行改用 toggleInstance()（ADR-0013）
   */
  async toggleApp(
    serverId: string,
    app: AppId,
    enabled: boolean,
  ): Promise<void> {
    return await invoke("toggle_mcp_app", { serverId, app, enabled });
  },

  /** ADR-0013：磁盘直行启停——按「应用 + 磁盘条目名」操作，spec 为行级变体定义 */
  async toggleInstance(
    app: AppId,
    name: string,
    enabled: boolean,
    spec: Record<string, unknown>,
  ): Promise<void> {
    return await invoke("toggle_mcp_instance", { app, name, enabled, spec });
  },

  /**
   * 从所有应用导入 MCP 服务器
   */
  async importFromApps(): Promise<number> {
    return await invoke("import_mcp_from_apps");
  },

  // ========== 磁盘发现 ==========

  /** 读取磁盘上的 MCP 变体 */
  async discoverVariants(): Promise<McpVariant[]> {
    return await invoke("discover_mcp_variants");
  },

  /** 开始监听 MCP 磁盘变化，返回监听 id */
  async watchDiscovery(): Promise<number> {
    return await invoke("watch_mcp_discovery");
  },

  /** 停止监听 */
  async unwatchDiscovery(watchId: number): Promise<void> {
    await invoke("unwatch_mcp_discovery", { watchId });
  },

  /** 彻底删除一个变体在所有应用配置中的该服务器条目 */
  async deleteVariantEverywhere(
    name: string,
    contentHash: string,
    expected: Array<[AppId, string]>,
  ): Promise<{ removed: string[]; backupDir: string }> {
    return await invoke("delete_mcp_variant_everywhere", {
      name,
      contentHash,
      expected,
    });
  },
};

/** 一个 MCP 磁盘发现项 */
export interface DiscoveredMcp {
  app: AppId;
  name: string;
  configPath: string;
  contentHash: string;
  server: McpServerSpec;
}

/** 名称与内容都一致的 MCP 发现项聚合成的变体 */
export interface McpVariant {
  name: string;
  contentHash: string;
  instances: DiscoveredMcp[];
}
