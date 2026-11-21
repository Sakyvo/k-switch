import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import type { ConfigSource, LayeredConfig } from "@/lib/api/config";

const SOURCE_BACKGROUND: Record<ConfigSource, string> = {
  routing: "bg-sky-500/10",
  common: "bg-emerald-500/10",
  localRouteOverlay: "bg-kaiser-500/15",
};

const SOURCE_LABEL_KEY: Record<ConfigSource, string> = {
  routing: "layeredConfig.sourceRouting",
  common: "layeredConfig.sourceCommon",
  localRouteOverlay: "layeredConfig.sourceLocalRoute",
};

const SOURCE_LABEL_FALLBACK: Record<ConfigSource, string> = {
  routing: "供应商路由配置",
  common: "通用配置",
  localRouteOverlay: "本地路由临时覆盖",
};

function valueAtPath(root: Record<string, unknown>, path: string): unknown {
  return path
    .split(".")
    .reduce<unknown>(
      (current, segment) =>
        current && typeof current === "object"
          ? (current as Record<string, unknown>)[segment]
          : undefined,
      root,
    );
}

interface MergedConfigPreviewProps {
  layered: LayeredConfig | undefined;
}

/**
 * 只读的合并配置预览
 *
 * 三类来源用背景色区分，长配置也能一眼分辨哪部分属于谁。
 */
export function MergedConfigPreview({ layered }: MergedConfigPreviewProps) {
  const { t } = useTranslation();

  const rows = useMemo(() => {
    if (!layered) return [];
    // 按 provenance 的叶子路径逐行渲染：同一张表里的路由项与通用项各自着色
    return [...layered.provenance]
      .sort((a, b) => a.path.localeCompare(b.path))
      .map((entry) => ({
        key: entry.path,
        source: entry.source,
        value: JSON.stringify(valueAtPath(layered.merged, entry.path), null, 2),
      }));
  }, [layered]);

  return (
    <div className="space-y-2">
      <div className="flex flex-wrap items-center gap-3 text-xs text-muted-foreground">
        {(["routing", "common", "localRouteOverlay"] as ConfigSource[]).map(
          (source) => (
            <span key={source} className="flex items-center gap-1.5">
              <span
                className={`inline-block h-3 w-3 rounded-sm ${SOURCE_BACKGROUND[source]}`}
                aria-hidden
              />
              {t(SOURCE_LABEL_KEY[source], {
                defaultValue: SOURCE_LABEL_FALLBACK[source],
              })}
            </span>
          ),
        )}
      </div>

      <div
        className="rounded-lg border border-border-default overflow-hidden font-mono text-xs"
        role="region"
        aria-readonly="true"
        aria-label={t("layeredConfig.mergedPreview", {
          defaultValue: "合并配置",
        })}
      >
        {rows.length === 0 ? (
          <div className="px-3 py-2 text-muted-foreground">
            {t("layeredConfig.mergedEmpty", { defaultValue: "暂无内容" })}
          </div>
        ) : (
          rows.map((row) => (
            <div
              key={row.key}
              data-source={row.source}
              className={`px-3 py-1.5 ${SOURCE_BACKGROUND[row.source]}`}
            >
              <span className="text-foreground">{row.key}</span>
              <span className="text-muted-foreground"> = {row.value}</span>
            </div>
          ))
        )}
      </div>
    </div>
  );
}
