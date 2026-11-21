import { useEffect, useState } from "react";
import { Copy, FolderOpen } from "lucide-react";
import { Input } from "@/components/ui/input";
import { Button } from "@/components/ui/button";
import { useTranslation } from "react-i18next";
import { toast } from "sonner";
import { copyText } from "@/lib/clipboard";
import type { ResolvedDirectories } from "@/hooks/useSettings";

/** 106：目录行显示顺序（pi 位于 gemini 与 opencode 之间） */
const DIRECTORY_ROWS: Array<{
  key: keyof ResolvedDirectories;
  labelKey: string;
}> = [
  { key: "claude", labelKey: "settings.claudeConfigDir" },
  { key: "codex", labelKey: "settings.codexConfigDir" },
  { key: "gemini", labelKey: "settings.geminiConfigDir" },
  { key: "pi", labelKey: "settings.piConfigDir" },
  { key: "opencode", labelKey: "settings.opencodeConfigDir" },
  { key: "openclaw", labelKey: "settings.openclawConfigDir" },
  { key: "hermes", labelKey: "settings.hermesConfigDir" },
];

interface DirectorySettingsProps {
  resolvedDirs: ResolvedDirectories;
  onOpenAppConfig: () => Promise<void>;
}

export function DirectorySettings({
  resolvedDirs,
  onOpenAppConfig,
}: DirectorySettingsProps) {
  const { t } = useTranslation();
  const [existingMap, setExistingMap] = useState<
    Partial<Record<keyof ResolvedDirectories, boolean>>
  >({});

  // 106：仅显示本地目录实际存在的 harness
  useEffect(() => {
    let active = true;
    void (async () => {
      const { settingsApi } = await import("@/lib/api");
      const entries = await Promise.all(
        DIRECTORY_ROWS.map(async ({ key }) => {
          const path = resolvedDirs[key];
          if (!path || path.trim() === "") return [key, false] as const;
          try {
            return [key, await settingsApi.directoryExists(path)] as const;
          } catch {
            return [key, false] as const;
          }
        }),
      );
      if (active) {
        setExistingMap(Object.fromEntries(entries));
      }
    })();
    return () => {
      active = false;
    };
  }, [resolvedDirs]);

  const copyPath = async (path: string) => {
    try {
      await copyText(path);
      toast.success(t("settings.pathCopied", { defaultValue: "已复制路径" }));
    } catch (error) {
      toast.error(t("settings.pathCopyFailed", { defaultValue: "复制失败" }), {
        description: String(error),
      });
    }
  };

  return (
    <div className="space-y-6">
      {/* 数据目录(ADR 0011:跟随程序位置,只读) */}
      <section className="space-y-4">
        <header className="space-y-1">
          <h3 className="text-sm font-medium">{t("settings.appConfigDir")}</h3>
          <p className="text-xs text-muted-foreground">
            {t("settings.appConfigDirDescription")}
          </p>
        </header>

        <DirectoryRow
          label={t("settings.appConfigDir")}
          value={resolvedDirs.appConfig}
          onOpen={onOpenAppConfig}
          onCopy={() => void copyPath(resolvedDirs.appConfig)}
        />
      </section>

      <section className="space-y-4">
        <header className="space-y-1">
          <h3 className="text-sm font-medium">
            {t("settings.configDirectoryOverride")}
          </h3>
          <p className="text-xs text-muted-foreground">
            {t("settings.configDirectoryDescription")}
          </p>
        </header>

        {DIRECTORY_ROWS.map(({ key, labelKey }) => {
          const path = resolvedDirs[key];
          if (!path || path.trim() === "" || existingMap[key] === false) {
            return null;
          }
          return (
            <DirectoryRow
              key={key}
              label={t(labelKey)}
              value={path}
              onOpen={async () => {
                const { settingsApi } = await import("@/lib/api");
                await settingsApi.openDirectoryPath(path);
              }}
              onCopy={() => void copyPath(path)}
            />
          );
        })}
      </section>
    </div>
  );
}

function DirectoryRow({
  label,
  value,
  onOpen,
  onCopy,
}: {
  label: string;
  value: string;
  onOpen: () => Promise<void>;
  onCopy: () => void;
}) {
  const { t } = useTranslation();

  return (
    <div className="space-y-1.5">
      <p className="text-xs font-medium text-foreground">{label}</p>
      <div className="flex items-center gap-2">
        <Input readOnly value={value} className="text-xs" />
        <Button
          type="button"
          variant="outline"
          size="icon"
          onClick={() => void onOpen()}
          title={t("settings.openFolder", { defaultValue: "打开文件夹" })}
        >
          <FolderOpen className="h-4 w-4" />
        </Button>
        <Button
          type="button"
          variant="outline"
          size="icon"
          onClick={onCopy}
          title={t("settings.copyPath", { defaultValue: "复制路径" })}
        >
          <Copy className="h-4 w-4" />
        </Button>
      </div>
    </div>
  );
}
