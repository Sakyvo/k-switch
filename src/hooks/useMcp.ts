import { useEffect } from "react";
import { listen } from "@tauri-apps/api/event";
import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { mcpApi, type McpVariant } from "@/lib/api/mcp";
import type { McpServer } from "@/types";
import type { AppId } from "@/lib/api/types";

export const MCP_DISCOVERY_QUERY_KEY = ["mcp", "discovered"] as const;

const MCP_DISCOVERY_CHANGED_EVENT = "mcp-discovery-changed";

/**
 * 磁盘上的 MCP 变体
 *
 * 页面挂载即读盘，可见期间监听外部变化，卸载时停止监听——不在后台常驻扫描。
 */
export function useDiscoveredMcpVariants() {
  const queryClient = useQueryClient();

  const query = useQuery<McpVariant[]>({
    queryKey: [...MCP_DISCOVERY_QUERY_KEY],
    queryFn: () => mcpApi.discoverVariants(),
    staleTime: 0,
  });

  useEffect(() => {
    let disposed = false;
    let watchId: number | null = null;
    let unlisten: (() => void) | undefined;

    const start = async () => {
      unlisten = await listen(MCP_DISCOVERY_CHANGED_EVENT, () => {
        void queryClient.invalidateQueries({
          queryKey: [...MCP_DISCOVERY_QUERY_KEY],
        });
      });
      if (disposed) {
        unlisten?.();
        unlisten = undefined;
        return;
      }
      watchId = await mcpApi.watchDiscovery();
      if (disposed && watchId !== null) {
        void mcpApi.unwatchDiscovery(watchId);
        watchId = null;
      }
    };

    void start();

    return () => {
      disposed = true;
      unlisten?.();
      if (watchId !== null) {
        void mcpApi.unwatchDiscovery(watchId);
      }
    };
  }, [queryClient]);

  return query;
}

/**
 * 彻底删除一个 MCP 变体：移除它在所有应用配置中的该服务器条目
 */
export function useDeleteMcpVariant() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({
      name,
      contentHash,
      expected,
    }: {
      name: string;
      contentHash: string;
      expected: Array<[AppId, string]>;
    }) => mcpApi.deleteVariantEverywhere(name, contentHash, expected),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: [...MCP_DISCOVERY_QUERY_KEY] });
      queryClient.invalidateQueries({ queryKey: ["mcp", "all"] });
    },
  });
}

/**
 * 查询所有 MCP 服务器（统一管理）
 */
export function useAllMcpServers() {
  return useQuery({
    queryKey: ["mcp", "all"],
    queryFn: () => mcpApi.getAllServers(),
  });
}

/**
 * 添加或更新 MCP 服务器
 */
export function useUpsertMcpServer() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (server: McpServer) => mcpApi.upsertUnifiedServer(server),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ["mcp", "all"] });
    },
  });
}

/**
 * 切换 MCP 服务器在特定应用的启用状态
 * @deprecated 磁盘直行改用 useToggleMcpInstance（ADR-0013）
 */
export function useToggleMcpApp() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({
      serverId,
      app,
      enabled,
    }: {
      serverId: string;
      app: AppId;
      enabled: boolean;
    }) => mcpApi.toggleApp(serverId, app, enabled),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ["mcp", "all"] });
    },
  });
}

/** ADR-0013：磁盘直行启停——行内图标操作直接落到该应用的磁盘配置 */
export function useToggleMcpInstance() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({
      app,
      name,
      enabled,
      spec,
    }: {
      app: AppId;
      name: string;
      enabled: boolean;
      spec: Record<string, unknown>;
    }) => mcpApi.toggleInstance(app, name, enabled, spec),
    onSuccess: () => {
      queryClient.invalidateQueries({
        queryKey: [...MCP_DISCOVERY_QUERY_KEY],
      });
      queryClient.invalidateQueries({ queryKey: ["mcp", "all"] });
    },
  });
}

/**
 * 删除 MCP 服务器
 */
export function useDeleteMcpServer() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (id: string) => mcpApi.deleteUnifiedServer(id),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ["mcp", "all"] });
    },
  });
}

/**
 * 从所有应用导入 MCP 服务器
 */
export function useImportMcpFromApps() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: () => mcpApi.importFromApps(),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ["mcp", "all"] });
    },
  });
}
