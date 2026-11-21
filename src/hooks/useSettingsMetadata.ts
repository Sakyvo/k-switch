import { useCallback, useEffect, useState } from "react";
import { settingsApi } from "@/lib/api";

export interface UseSettingsMetadataResult {
  /** 当前生效的数据目录(ADR 0011:跟随程序位置) */
  dataDir: string | null;
  /** 非空表示已回退到用户主目录,值为原因 */
  dataDirFallbackReason: string | null;
  requiresRestart: boolean;
  isLoading: boolean;
  acknowledgeRestart: () => void;
  setRequiresRestart: (value: boolean) => void;
}

/**
 * useSettingsMetadata - 元数据管理
 * 负责:
 * - dataDir / dataDirFallbackReason(数据目录与回退原因)
 * - requiresRestart(需要重启标志)
 */
export function useSettingsMetadata(): UseSettingsMetadataResult {
  const [dataDir, setDataDir] = useState<string | null>(null);
  const [dataDirFallbackReason, setDataDirFallbackReason] = useState<
    string | null
  >(null);
  const [requiresRestart, setRequiresRestart] = useState(false);
  const [isLoading, setIsLoading] = useState(true);

  // 加载元数据
  useEffect(() => {
    let active = true;
    setIsLoading(true);

    const load = async () => {
      try {
        const [dir, reason] = await Promise.all([
          settingsApi.getDataDir(),
          settingsApi.getDataDirFallbackReason(),
        ]);

        if (!active) return;

        setDataDir(dir);
        setDataDirFallbackReason(reason);
      } catch (error) {
        console.error("[useSettingsMetadata] Failed to load metadata", error);
      } finally {
        if (active) {
          setIsLoading(false);
        }
      }
    };

    void load();
    return () => {
      active = false;
    };
  }, []);

  const acknowledgeRestart = useCallback(() => {
    setRequiresRestart(false);
  }, []);

  return {
    dataDir,
    dataDirFallbackReason,
    requiresRestart,
    isLoading,
    acknowledgeRestart,
    setRequiresRestart,
  };
}
