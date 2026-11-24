import { useEffect, useState } from "react";
import { ExternalLink, Github, Loader2 } from "lucide-react";
import { getVersion } from "@tauri-apps/api/app";
import { useTranslation } from "react-i18next";
import { Button } from "@/components/ui/button";
import { PRODUCT_NAME } from "@/config/liteIdentity";
import { PiModelProfilesEntry } from "./PiModelProfilesEntry";
import { settingsApi } from "@/lib/api";

interface AboutSectionProps {
  dataDir: string | null;
  dataDirFallbackReason: string | null;
}

const UPSTREAM_VERSION = "3.15.0";
const PROJECT_REPOSITORY = "https://github.com/Sakyvo/k-switch";
const UPSTREAM_REPOSITORY = "https://github.com/farion1231/cc-switch";
const UPSTREAM_COPYRIGHT = "Copyright (c) 2025 Jason Young";

export function AboutSection({
  dataDir,
  dataDirFallbackReason,
}: AboutSectionProps) {
  const { t } = useTranslation();
  const [version, setVersion] = useState<string | null>(null);
  const [isLoadingVersion, setIsLoadingVersion] = useState(true);

  useEffect(() => {
    let active = true;

    void getVersion()
      .then((appVersion) => {
        if (active) setVersion(appVersion);
      })
      .catch(() => {
        console.error("[AboutSection] Failed to load app version");
        if (active) setVersion(null);
      })
      .finally(() => {
        if (active) setIsLoadingVersion(false);
      });

    return () => {
      active = false;
    };
  }, []);

  const displayVersion = version ?? t("common.unknown");

  return (
    <section className="space-y-6 pb-4">
      <header className="flex flex-col gap-4 border-b border-border-default pb-5 sm:flex-row sm:items-start sm:justify-between">
        <div className="min-w-0 space-y-1">
          <h3 className="text-lg font-semibold text-foreground">
            {PRODUCT_NAME}
          </h3>
          <p className="max-w-2xl text-sm leading-relaxed text-muted-foreground">
            {t("settings.aboutLite.summary")}
          </p>
        </div>
        <Button
          type="button"
          variant="outline"
          size="sm"
          className="h-8 shrink-0 gap-2 text-sm"
          onClick={() => settingsApi.openExternal(PROJECT_REPOSITORY)}
          title={PROJECT_REPOSITORY}
        >
          <Github className="h-4 w-4" />
          {t("settings.aboutLite.projectRepository")}
        </Button>
      </header>

      <section aria-labelledby="about-build-heading" className="space-y-3">
        <h4 id="about-build-heading" className="text-sm font-medium">
          {t("settings.aboutLite.buildInformation")}
        </h4>
        <dl className="grid border-y border-border-default sm:grid-cols-3 sm:divide-x sm:divide-border-default">
          <div className="space-y-1 px-3 py-3">
            <dt className="text-sm text-muted-foreground">
              {t("settings.aboutLite.liteVersion")}
            </dt>
            <dd className="text-sm font-medium text-foreground">
              {isLoadingVersion ? (
                <Loader2
                  aria-label={t("common.loading")}
                  className="h-4 w-4 animate-spin"
                />
              ) : (
                displayVersion
              )}
            </dd>
          </div>
          <div className="space-y-1 border-t border-border-default px-3 py-3 sm:border-t-0">
            <dt className="text-sm text-muted-foreground">
              {t("settings.aboutLite.upstreamBase")}
            </dt>
            <dd className="text-sm font-medium text-foreground">
              {UPSTREAM_VERSION}
            </dd>
          </div>
          <div className="space-y-1 border-t border-border-default px-3 py-3 sm:border-t-0">
            <dt className="text-sm text-muted-foreground">
              {t("settings.aboutLite.dataDir")}
            </dt>
            <dd className="text-sm font-medium text-foreground break-all">
              {dataDir ?? "-"}
              {dataDirFallbackReason ? (
                <span className="block text-xs font-normal text-muted-foreground">
                  {t("settings.aboutLite.dataDirFallback", {
                    reason: dataDirFallbackReason,
                  })}
                </span>
              ) : null}
            </dd>
          </div>
        </dl>
      </section>

      <section
        aria-labelledby="about-attribution-heading"
        className="space-y-3"
      >
        <div className="space-y-1">
          <h4 id="about-attribution-heading" className="text-sm font-medium">
            {t("settings.aboutLite.attribution")}
          </h4>
          <p className="text-sm leading-relaxed text-muted-foreground">
            {t("settings.aboutLite.attributionHint")}
          </p>
        </div>
        <dl className="divide-y divide-border-default border-y border-border-default">
          <div className="grid gap-1 px-3 py-2.5 sm:grid-cols-[8rem_minmax(0,1fr)] sm:gap-4">
            <dt className="text-sm text-muted-foreground">
              {t("settings.aboutLite.license")}
            </dt>
            <dd className="text-sm text-foreground">MIT License</dd>
          </div>
          <div className="grid gap-1 px-3 py-2.5 sm:grid-cols-[8rem_minmax(0,1fr)] sm:gap-4">
            <dt className="text-sm text-muted-foreground">
              {t("settings.aboutLite.copyright")}
            </dt>
            <dd className="break-words text-sm leading-relaxed text-foreground">
              {t("settings.aboutLite.copyrightNotice")}
            </dd>
          </div>
          <div className="grid gap-1 px-3 py-2.5 sm:grid-cols-[8rem_minmax(0,1fr)] sm:gap-4">
            <dt className="text-sm text-muted-foreground">
              {t("settings.aboutLite.originalCopyright")}
            </dt>
            <dd className="text-sm text-foreground">{UPSTREAM_COPYRIGHT}</dd>
          </div>
          <div className="grid gap-1 px-3 py-2.5 sm:grid-cols-[8rem_minmax(0,1fr)] sm:gap-4">
            <dt className="text-sm text-muted-foreground">
              {t("settings.aboutLite.upstreamRepository")}
            </dt>
            <dd className="min-w-0">
              <button
                type="button"
                className="flex items-start gap-1 rounded-sm text-left font-mono text-sm text-foreground hover:text-primary hover:underline focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
                onClick={() => settingsApi.openExternal(UPSTREAM_REPOSITORY)}
              >
                <span className="break-all">{UPSTREAM_REPOSITORY}</span>
                <ExternalLink
                  className="mt-0.5 h-3.5 w-3.5 shrink-0"
                  aria-hidden="true"
                />
              </button>
            </dd>
          </div>
        </dl>
      </section>

      <PiModelProfilesEntry />
    </section>
  );
}
