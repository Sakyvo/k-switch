import { useQuery } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import {
  effectiveFiles,
  type ConfigSource,
  type EffectiveFile,
} from "@/lib/api/config";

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

interface EffectiveConfigPreviewProps {
  app: "claude" | "codex" | "gemini";
  routing: Record<string, unknown>;
  common?: Record<string, unknown>;
}

/**
 * 只读的有效配置原生文件预览。
 *
 * 替代旧的 `MergedConfigPreview`：展示后端将写入 Harness 的完整规范化原生文件，
 * 带行号、按来源着色、可选中复制，但不可编辑或单独保存。
 * Codex 的凭据文件（auth.json）不在此显示——它由 CodexAuthSection 独立承担。
 */
export function EffectiveConfigPreview({
  app,
  routing,
  common,
}: EffectiveConfigPreviewProps) {
  const { t } = useTranslation();

  const { data: files } = useQuery<EffectiveFile[]>({
    queryKey: ["effectiveFiles", app, JSON.stringify(routing), common],
    queryFn: () => effectiveFiles(app, routing, common),
    staleTime: 0,
  });

  return (
    <div className="space-y-2">
      <h3 className="text-sm font-medium text-foreground">
        {t("layeredConfig.effectiveConfig", { defaultValue: "有效配置" })}
      </h3>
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
      <div className="space-y-3">
        {(files ?? []).map((file) => (
          <EffectiveFileView key={file.label} file={file} />
        ))}
      </div>
    </div>
  );
}

function EffectiveFileView({ file }: { file: EffectiveFile }) {
  const { t } = useTranslation();

  if (file.missing) {
    return (
      <div className="rounded-lg border border-border-default px-3 py-2 text-xs text-muted-foreground">
        <span className="font-medium">{file.label}: </span>
        {t("layeredConfig.effectiveConfigMissing", {
          defaultValue: "文件不存在，本次不会创建",
        })}
      </div>
    );
  }

  const lines = file.content.split("\n");

  return (
    <div
      className="rounded-lg border border-border-default overflow-hidden font-mono text-xs"
      role="region"
      aria-readonly="true"
      aria-label={t("layeredConfig.effectiveConfig", {
        defaultValue: "有效配置",
      })}
    >
      <div className="flex items-center gap-2 border-b border-border-default bg-muted/40 px-3 py-1 text-[11px] font-medium text-muted-foreground">
        {file.label}
      </div>
      <div className="overflow-x-auto">
        {lines.map((line, index) => {
          const source = file.lines[index]?.source ?? null;
          return (
            <div
              key={index}
              data-source={source}
              className={`flex ${source ? SOURCE_BACKGROUND[source] : ""}`}
            >
              <span
                data-line-number={index + 1}
                className="select-none px-3 py-0.5 text-right text-muted-foreground/60 min-w-[2.5rem]"
                aria-hidden
              >
                {index + 1}
              </span>
              <pre className="whitespace-pre px-3 py-0.5 text-foreground">
                {line || " "}
              </pre>
            </div>
          );
        })}
      </div>
    </div>
  );
}
