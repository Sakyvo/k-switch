import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import {
  AlertTriangle,
  CheckCircle2,
  Database,
  RefreshCw,
  RotateCcw,
} from "lucide-react";
import { migrationApi } from "@/lib/api/migration";
import { settingsApi } from "@/lib/api/settings";
import type { MigrationGate, MigrationReport } from "@/types/migration";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";

interface OfficialMigrationDialogProps {
  gate: MigrationGate | null;
  probeState?: "loading" | "failed";
  onRetryProbe?: () => void;
}

type Stage =
  | "decision"
  | "confirmFresh"
  | "working"
  | "failure"
  | "success"
  | "freshSuccess";

type DecisionAction = "migrate" | "freshStart";

export function OfficialMigrationDialog({
  gate,
  probeState,
  onRetryProbe,
}: OfficialMigrationDialogProps) {
  const { t } = useTranslation();
  const [stage, setStage] = useState<Stage>("decision");
  const [selectedSourceId, setSelectedSourceId] = useState("");
  const [report, setReport] = useState<MigrationReport | null>(null);
  const [lastAction, setLastAction] = useState<DecisionAction | null>(null);

  useEffect(() => {
    setStage("decision");
    setReport(null);
    setLastAction(null);
    setSelectedSourceId(gate?.sources[0]?.id ?? "");
  }, [gate]);

  const open =
    probeState === "loading" ||
    probeState === "failed" ||
    gate?.status === "decisionRequired" ||
    gate?.status === "sourceSelectionRequired";
  if (!open || (!gate && !probeState)) return null;

  if (probeState === "loading" || probeState === "failed") {
    return (
      <Dialog open onOpenChange={() => undefined}>
        <DialogContent
          zIndex="top"
          className="max-w-md"
          onEscapeKeyDown={(event) => event.preventDefault()}
        >
          <DialogHeader>
            <DialogTitle className="flex items-center gap-2">
              <Database className="h-5 w-5 text-orange-500" aria-hidden />
              {t(
                probeState === "loading"
                  ? "migration.official.probeLoadingTitle"
                  : "migration.official.probeFailureTitle",
              )}
            </DialogTitle>
            <DialogDescription>
              {t(
                probeState === "loading"
                  ? "migration.official.probeLoadingDescription"
                  : "migration.official.probeFailureDescription",
              )}
            </DialogDescription>
          </DialogHeader>
          <div className="flex min-h-20 items-center justify-center text-sm text-muted-foreground">
            {probeState === "loading" && (
              <RefreshCw className="mr-2 h-5 w-5 animate-spin" aria-hidden />
            )}
            {probeState === "failed" && (
              <AlertTriangle
                className="mr-2 h-5 w-5 text-destructive"
                aria-hidden
              />
            )}
            {t(
              probeState === "loading"
                ? "migration.official.probeLoadingDescription"
                : "migration.official.probeFailureAction",
            )}
          </div>
          {probeState === "failed" && onRetryProbe && (
            <DialogFooter>
              <Button type="button" onClick={onRetryProbe}>
                <RotateCcw className="mr-2 h-4 w-4" aria-hidden />
                {t("migration.official.actionRetryProbe")}
              </Button>
            </DialogFooter>
          )}
        </DialogContent>
      </Dialog>
    );
  }

  if (!gate) return null;

  const selectedSource = gate.sources.find(
    (source) => source.id === selectedSourceId,
  );
  const selectedSourceUnsupported =
    selectedSource?.supportState && selectedSource.supportState !== "supported";

  const migrate = async () => {
    if (!selectedSourceId) return;
    setLastAction("migrate");
    setStage("working");
    try {
      const result = await migrationApi.migrate(selectedSourceId);
      setReport(result);
      setStage("success");
    } catch {
      setStage("failure");
    }
  };

  const chooseFreshStart = async () => {
    setLastAction("freshStart");
    setStage("working");
    try {
      await migrationApi.chooseFreshStart();
      setStage("freshSuccess");
    } catch {
      setStage("failure");
    }
  };

  const restart = async () => {
    await settingsApi.restart();
  };

  const retry = () => {
    if (lastAction === "freshStart") {
      return chooseFreshStart();
    }
    return migrate();
  };

  const title =
    stage === "success"
      ? t("migration.official.successTitle")
      : stage === "freshSuccess"
        ? t("migration.official.freshSuccessTitle")
        : stage === "failure"
          ? t("migration.official.failureTitle")
          : stage === "confirmFresh"
            ? t("migration.official.confirmFreshTitle")
            : t("migration.official.title");

  return (
    <Dialog open onOpenChange={() => undefined}>
      <DialogContent
        zIndex="top"
        className="max-w-md"
        onEscapeKeyDown={(event) => event.preventDefault()}
      >
        <DialogHeader>
          <DialogTitle className="flex items-center gap-2">
            <Database className="h-5 w-5 text-orange-500" aria-hidden />
            {title}
          </DialogTitle>
          <DialogDescription>
            {stage === "decision"
              ? t("migration.official.description")
              : stage === "failure"
                ? t("migration.official.failureDescription")
                : stage === "confirmFresh"
                  ? t("migration.official.confirmFreshDescription")
                  : stage === "working"
                    ? t("migration.official.working")
                    : t("migration.official.restartDescription")}
          </DialogDescription>
        </DialogHeader>

        <div className="space-y-4 px-6 py-5" aria-live="polite">
          {stage === "decision" && (
            <>
              {gate.sources.length > 1 ? (
                <label className="block space-y-2 text-sm">
                  <span className="font-medium">
                    {t("migration.official.sourceLabel")}
                  </span>
                  <select
                    className="h-9 w-full rounded-md border border-input bg-background px-3 text-sm"
                    value={selectedSourceId}
                    onChange={(event) =>
                      setSelectedSourceId(event.target.value)
                    }
                  >
                    {gate.sources.map((source) => (
                      <option key={source.id} value={source.id}>
                        {source.displayPath}
                      </option>
                    ))}
                  </select>
                </label>
              ) : (
                <div className="text-sm">
                  <div className="font-medium">
                    {t("migration.official.sourceLabel")}
                  </div>
                  <div className="mt-1 break-all text-muted-foreground">
                    {gate.sources[0]?.displayPath}
                  </div>
                </div>
              )}
              <div className="flex gap-2 text-sm text-muted-foreground">
                <AlertTriangle
                  className="mt-0.5 h-4 w-4 shrink-0 text-kaiser-500"
                  aria-hidden
                />
                <span>{t("migration.official.readOnlyNotice")}</span>
              </div>
              {selectedSourceUnsupported && (
                <div className="flex gap-2 text-sm text-kaiser-700 dark:text-kaiser-300">
                  <AlertTriangle
                    className="mt-0.5 h-4 w-4 shrink-0"
                    aria-hidden
                  />
                  <span>{t("migration.official.unsupportedSource")}</span>
                </div>
              )}
            </>
          )}

          {stage === "working" && (
            <div className="flex min-h-20 items-center justify-center gap-3 text-sm text-muted-foreground">
              <RefreshCw className="h-5 w-5 animate-spin" aria-hidden />
              {t("migration.official.working")}
            </div>
          )}

          {stage === "failure" && (
            <div className="flex gap-3 text-sm">
              <AlertTriangle
                className="h-5 w-5 shrink-0 text-destructive"
                aria-hidden
              />
              <p>{t("migration.official.failureAction")}</p>
            </div>
          )}

          {stage === "success" && report && (
            <>
              <div className="flex items-center gap-2 text-sm text-emerald-600 dark:text-emerald-400">
                <CheckCircle2 className="h-5 w-5" aria-hidden />
                {t("migration.official.privateStateOnly")}
              </div>
              <dl className="grid grid-cols-[1fr_auto] gap-x-4 gap-y-2 text-sm">
                <dt>{t("migration.official.providersImported")}</dt>
                <dd className="font-mono tabular-nums">
                  {report.providersImported}
                </dd>
                <dt>{t("migration.official.universalProvidersImported")}</dt>
                <dd className="font-mono tabular-nums">
                  {report.universalProvidersImported}
                </dd>
                <dt>{t("migration.official.needsCredentialCount")}</dt>
                <dd className="font-mono tabular-nums">
                  {report.needsCredentialCount}
                </dd>
                <dt>{t("migration.official.oauthAccountsImported")}</dt>
                <dd className="font-mono tabular-nums">
                  {report.oauthAccountsImported}
                </dd>
              </dl>
              {report.needsCredentialCount > 0 && (
                <div className="flex gap-2 text-sm text-kaiser-700 dark:text-kaiser-300">
                  <AlertTriangle
                    className="mt-0.5 h-4 w-4 shrink-0"
                    aria-hidden
                  />
                  <span>{t("migration.official.needsCredentialWarning")}</span>
                </div>
              )}
              {report.oauthAccountsImported > 0 && (
                <div className="flex gap-2 text-sm text-muted-foreground">
                  <AlertTriangle
                    className="mt-0.5 h-4 w-4 shrink-0 text-kaiser-500"
                    aria-hidden
                  />
                  <span>
                    {t("migration.official.oauthIndependenceWarning")}
                  </span>
                </div>
              )}
              {report.oauthReloginRequired && (
                <div className="flex gap-2 text-sm text-kaiser-700 dark:text-kaiser-300">
                  <AlertTriangle
                    className="mt-0.5 h-4 w-4 shrink-0"
                    aria-hidden
                  />
                  <span>{t("migration.official.oauthReloginWarning")}</span>
                </div>
              )}
              {report.omittedFieldPaths.length > 0 && (
                <div className="text-sm">
                  <div className="font-medium">
                    {t("migration.official.omittedFieldPaths")}
                  </div>
                  <ul className="mt-1 space-y-1 break-all font-mono text-xs text-muted-foreground">
                    {report.omittedFieldPaths.map((path) => (
                      <li key={path}>{path}</li>
                    ))}
                  </ul>
                </div>
              )}
              {report.skippedMcpCount > 0 && (
                <div className="text-sm">
                  <div className="font-medium">
                    {t("migration.official.skippedMcp", {
                      count: report.skippedMcpCount,
                    })}
                  </div>
                  <ul className="mt-1 space-y-1 break-all text-xs text-muted-foreground">
                    {report.skippedMcpNames.map((name) => (
                      <li key={name}>{name}</li>
                    ))}
                  </ul>
                  <p className="mt-1 text-xs text-muted-foreground">
                    {t("migration.official.skippedHint")}
                  </p>
                </div>
              )}
              {report.skippedSkillCount > 0 && (
                <div className="text-sm">
                  <div className="font-medium">
                    {t("migration.official.skippedSkill", {
                      count: report.skippedSkillCount,
                    })}
                  </div>
                  <ul className="mt-1 space-y-1 break-all text-xs text-muted-foreground">
                    {report.skippedSkillNames.map((name) => (
                      <li key={name}>{name}</li>
                    ))}
                  </ul>
                  <p className="mt-1 text-xs text-muted-foreground">
                    {t("migration.official.skippedHint")}
                  </p>
                </div>
              )}
              {report.currentSelectionMismatch && (
                <div className="flex gap-2 text-sm text-kaiser-700 dark:text-kaiser-300">
                  <AlertTriangle
                    className="mt-0.5 h-4 w-4 shrink-0"
                    aria-hidden
                  />
                  <span>{t("migration.official.selectionMismatch")}</span>
                </div>
              )}
            </>
          )}

          {stage === "confirmFresh" && (
            <div className="flex gap-3 text-sm">
              <AlertTriangle
                className="h-5 w-5 shrink-0 text-kaiser-500"
                aria-hidden
              />
              <p>{t("migration.official.confirmFreshAction")}</p>
            </div>
          )}

          {stage === "freshSuccess" && (
            <div className="flex items-center gap-2 text-sm text-emerald-600 dark:text-emerald-400">
              <CheckCircle2 className="h-5 w-5" aria-hidden />
              {t("migration.official.freshSuccessDescription")}
            </div>
          )}
        </div>

        <DialogFooter>
          {stage === "decision" && (
            <>
              <Button
                type="button"
                variant="outline"
                onClick={() => setStage("confirmFresh")}
              >
                {t("migration.official.actionFreshStart")}
              </Button>
              <Button
                type="button"
                onClick={() => void migrate()}
                disabled={
                  !selectedSourceId || Boolean(selectedSourceUnsupported)
                }
              >
                <Database className="mr-2 h-4 w-4" aria-hidden />
                {t("migration.official.actionMigrate")}
              </Button>
            </>
          )}
          {stage === "confirmFresh" && (
            <>
              <Button
                type="button"
                variant="outline"
                onClick={() => setStage("decision")}
              >
                {t("common.cancel")}
              </Button>
              <Button type="button" onClick={() => void chooseFreshStart()}>
                {t("migration.official.actionConfirmFresh")}
              </Button>
            </>
          )}
          {stage === "failure" && (
            <Button type="button" onClick={() => void retry()}>
              <RotateCcw className="mr-2 h-4 w-4" aria-hidden />
              {t("migration.official.actionRetry")}
            </Button>
          )}
          {(stage === "success" || stage === "freshSuccess") && (
            <Button type="button" onClick={() => void restart()}>
              <RefreshCw className="mr-2 h-4 w-4" aria-hidden />
              {t("migration.official.actionRestart")}
            </Button>
          )}
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
