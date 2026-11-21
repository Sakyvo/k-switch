import { useCallback, useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { ExternalLink, RefreshCw, RotateCcw, Table2 } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Switch } from "@/components/ui/switch";
import { FullScreenPanel } from "@/components/common/FullScreenPanel";
import { settingsApi } from "@/lib/api";
import { useSettings } from "@/hooks/useSettings";
import { parsePiModelProfiles } from "@/utils/piModelProfiles";
import type { PiModelProfilesSnapshot } from "@/lib/api/settings";

/**
 * 119：关于页不再直接铺开 pi 模型默认填入表（过长占主区），改为按钮入口，点开独立子页面查看。
 * 来源、更新检查与「恢复内置版本」见 ADR 0015 与 `.docs/spec/pi-profile-catalog-remote.md`。
 */
export function PiModelProfilesEntry() {
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);

  return (
    <>
      <Button
        type="button"
        variant="outline"
        className="w-full justify-between"
        onClick={() => setOpen(true)}
      >
        <span className="flex items-center gap-2">
          <Table2 className="h-4 w-4 text-primary" />
          {t("settings.aboutLite.piProfilesOpen")}
        </span>
        <ExternalLink className="h-4 w-4 text-muted-foreground" />
      </Button>

      <FullScreenPanel
        isOpen={open}
        title={t("settings.aboutLite.piProfiles")}
        onClose={() => setOpen(false)}
      >
        <PiModelProfilesTable />
      </FullScreenPanel>
    </>
  );
}

function formatFetchedAt(value: string | null): string {
  if (!value) return "";
  const parsed = new Date(value);
  if (Number.isNaN(parsed.getTime())) return value;
  return parsed.toLocaleString();
}

/** pi 模型默认填入表（只读）+ 来源状态与更新动作（ADR 0015） */
function PiModelProfilesTable() {
  const { t } = useTranslation();
  const { settings, updateSettings } = useSettings();
  const [snapshot, setSnapshot] = useState<PiModelProfilesSnapshot | null>(
    null,
  );
  const [busy, setBusy] = useState<"refresh" | "restore" | null>(null);

  useEffect(() => {
    let active = true;
    settingsApi
      .getPiModelProfilesSnapshot()
      .then((next) => {
        if (active) setSnapshot(next);
      })
      .catch((error: unknown) => {
        if (active) {
          setSnapshot({
            markdown: "",
            source: "builtin",
            entryCount: 0,
            lastFetchedAt: null,
            error: String(error),
          });
        }
      });
    return () => {
      active = false;
    };
  }, []);

  const refresh = useCallback(async () => {
    setBusy("refresh");
    try {
      setSnapshot(await settingsApi.refreshPiModelProfiles());
    } finally {
      setBusy(null);
    }
  }, []);

  const restore = useCallback(async () => {
    setBusy("restore");
    try {
      setSnapshot(await settingsApi.restoreBuiltinPiModelProfiles());
      updateSettings({ piProfilesAutoUpdate: false });
    } finally {
      setBusy(null);
    }
  }, [updateSettings]);

  const rows = useMemo(
    () => (snapshot === null ? [] : parsePiModelProfiles(snapshot.markdown)),
    [snapshot],
  );

  const autoUpdate = settings?.piProfilesAutoUpdate !== false;

  return (
    <section aria-labelledby="about-pi-profiles-heading" className="space-y-3">
      <div className="space-y-1">
        <h4 id="about-pi-profiles-heading" className="text-sm font-medium">
          {t("settings.aboutLite.piProfiles")}
        </h4>
        <p className="text-sm leading-relaxed text-muted-foreground">
          {t("settings.aboutLite.piProfilesHint")}
        </p>
      </div>

      <div className="flex flex-wrap items-center justify-between gap-3 border-y border-border-default px-3 py-2">
        <div className="space-y-1 text-sm">
          <p className="font-medium">
            {snapshot?.source === "remote"
              ? t("settings.aboutLite.piProfilesSourceRemote")
              : t("settings.aboutLite.piProfilesSourceBuiltin")}
            <span className="ml-3 font-normal text-muted-foreground">
              {t("settings.aboutLite.piProfilesEntries")}:{" "}
              {snapshot?.entryCount ?? 0}
            </span>
            <span className="ml-3 font-normal text-muted-foreground">
              {t("settings.aboutLite.piProfilesLastFetched")}:{" "}
              {snapshot?.lastFetchedAt
                ? formatFetchedAt(snapshot.lastFetchedAt)
                : t("settings.aboutLite.piProfilesNever")}
            </span>
          </p>
          {snapshot?.error ? (
            <p
              className="text-xs text-amber-600 dark:text-amber-500"
              title={snapshot.error}
            >
              {t("settings.aboutLite.piProfilesRefreshFailed")}
            </p>
          ) : null}
        </div>
        <div className="flex items-center gap-2">
          <Button
            type="button"
            variant="outline"
            size="sm"
            onClick={refresh}
            disabled={busy !== null}
          >
            <RefreshCw
              className={`mr-1 h-3.5 w-3.5 ${busy === "refresh" ? "animate-spin" : ""}`}
            />
            {t("settings.aboutLite.piProfilesRefresh")}
          </Button>
          <Button
            type="button"
            variant="outline"
            size="sm"
            onClick={restore}
            disabled={busy !== null}
            title={t("settings.aboutLite.piProfilesRestoreHint")}
          >
            <RotateCcw className="mr-1 h-3.5 w-3.5" />
            {t("settings.aboutLite.piProfilesRestoreBuiltin")}
          </Button>
        </div>
      </div>

      <div className="flex items-center justify-between gap-4 px-3">
        <div className="space-y-1">
          <p className="text-sm font-medium">
            {t("settings.aboutLite.piProfilesAutoUpdate")}
          </p>
          <p className="text-xs text-muted-foreground">
            {t("settings.aboutLite.piProfilesAutoUpdateHint")}
          </p>
        </div>
        <Switch
          checked={autoUpdate}
          onCheckedChange={(value) =>
            updateSettings({ piProfilesAutoUpdate: value })
          }
        />
      </div>

      {snapshot === null ? (
        <p className="px-3 py-2 text-sm text-muted-foreground">
          {t("common.loading")}
        </p>
      ) : (
        <div className="overflow-x-auto border-y border-border-default">
          <table className="w-full text-sm">
            <thead>
              <tr className="text-left text-muted-foreground">
                <th className="px-3 py-2 font-medium">
                  {t("settings.aboutLite.piProfilesKeyword")}
                </th>
                <th className="px-3 py-2 font-medium">
                  {t("settings.aboutLite.piProfilesContextWindow")}
                </th>
                <th className="px-3 py-2 font-medium">
                  {t("settings.aboutLite.piProfilesMaxTokens")}
                </th>
                <th className="px-3 py-2 font-medium">
                  {t("settings.aboutLite.piProfilesThinking")}
                </th>
                <th className="px-3 py-2 font-medium">
                  {t("settings.aboutLite.piProfilesInput")}
                </th>
              </tr>
            </thead>
            <tbody className="divide-y divide-border-default">
              {rows.map((row, index) => (
                <tr
                  key={row.keyword}
                  className={
                    // 首行是「通用设置」：用更明显的下边框把它与其余条目分开
                    index === 0 ? "border-b-2 border-border-default" : undefined
                  }
                >
                  <td className="px-3 py-2 font-mono text-xs">{row.keyword}</td>
                  <td className="px-3 py-2 font-mono text-xs">
                    {row.contextWindow ?? "-"}
                  </td>
                  <td className="px-3 py-2 font-mono text-xs">
                    {row.maxTokens ?? "-"}
                  </td>
                  <td className="max-w-[24rem] break-words px-3 py-2 font-mono text-xs">
                    {row.thinking ?? "-"}
                  </td>
                  <td className="px-3 py-2 text-xs">
                    {row.input === "text"
                      ? t("settings.aboutLite.piProfilesTextOnly")
                      : "-"}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </section>
  );
}
