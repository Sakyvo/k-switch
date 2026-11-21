import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useQuery } from "@tanstack/react-query";
import {
  composeLayeredConfig,
  type AppType,
  type LayeredConfig,
} from "@/lib/api/config";

type LayeredApp = Exclude<AppType, "omo" | "omo_slim">;

/** 编辑期间每次输入都重算合并预览，用防抖压掉中间态 */
function useDebounced<T>(value: T, delay = 150): T {
  const [debounced, setDebounced] = useState(value);
  useEffect(() => {
    const timer = setTimeout(() => setDebounced(value), delay);
    return () => clearTimeout(timer);
  }, [value, delay]);
  return debounced;
}

export interface UseLayeredConfigOptions {
  app: LayeredApp;
  routing: Record<string, unknown>;
  /** 省略表示使用 `default`，由后端读取磁盘实时视图 */
  common?: Record<string, unknown>;
  enabled?: boolean;
}

/**
 * 合并配置由后端从最新磁盘内容计算，前端只渲染。
 *
 * 前端不缓存磁盘通用配置，因此不存在与磁盘漂移的第二份副本。
 */
export function useLayeredConfig({
  app,
  routing,
  common,
  enabled = true,
}: UseLayeredConfigOptions) {
  const routingKey = JSON.stringify(routing ?? {});
  const commonKey = common === undefined ? null : JSON.stringify(common);
  const debouncedRouting = useDebounced(routingKey);
  const debouncedCommon = useDebounced(commonKey);

  return useQuery<LayeredConfig>({
    queryKey: ["layeredConfig", app, debouncedRouting, debouncedCommon],
    queryFn: () =>
      composeLayeredConfig(
        app,
        JSON.parse(debouncedRouting),
        debouncedCommon === null ? undefined : JSON.parse(debouncedCommon),
      ),
    enabled,
    staleTime: 0,
  });
}

/**
 * 监听 Harness 实际配置
 *
 * 编辑器打开期间存活，卸载即停。外部修改时磁盘版本立即取代 Lite 未保存草稿，
 * 与全局提示词遵循同一条「磁盘优先」规则。
 */
export function useLiveConfigWatch(
  app: LayeredApp,
  onExternalChange: () => void,
) {
  const handler = useRef(onExternalChange);
  handler.current = onExternalChange;

  useEffect(() => {
    let disposed = false;
    let watchId: number | null = null;
    let unlisten: (() => void) | undefined;

    const start = async () => {
      unlisten = await listen<string>("live-config-changed", (event) => {
        if (event.payload === app) handler.current();
      });
      if (disposed) {
        unlisten?.();
        unlisten = undefined;
        return;
      }
      watchId = await invoke<number>("watch_live_config", { app });
      if (disposed && watchId !== null) {
        void invoke("unwatch_live_config", { watchId });
        watchId = null;
      }
    };

    void start();

    return () => {
      disposed = true;
      unlisten?.();
      if (watchId !== null) {
        void invoke("unwatch_live_config", { watchId });
      }
    };
  }, [app]);
}
