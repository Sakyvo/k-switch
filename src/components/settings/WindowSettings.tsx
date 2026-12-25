import { useTranslation } from "react-i18next";
import { useRef } from "react";
import type { SettingsFormState } from "@/hooks/useSettings";
import {
  AppWindow,
  EyeOff,
  MousePointerClick,
  Power,
  Sparkles,
} from "lucide-react";
import { ToggleRow } from "@/components/ui/toggle-row";
import { AnimatePresence, motion } from "framer-motion";
import { isLinux } from "@/lib/platform";
import { PageAnimationSpeedButton } from "@/components/settings/PageAnimationSpeedButton";
import {
  DEFAULT_PAGE_ANIMATION_SPEED,
  normalizePageAnimationSpeed,
} from "@/lib/animationSpeed";

interface WindowSettingsProps {
  settings: SettingsFormState;
  onChange: (updates: Partial<SettingsFormState>) => void;
  /** 128: 受 pageAnimations 门控的过渡时长（关闭时为 0） */
  transitionDuration?: number;
}

export function WindowSettings({
  settings,
  onChange,
  transitionDuration = 0.3,
}: WindowSettingsProps) {
  const { t } = useTranslation();

  // 188：0.00 等同关闭；重新开启时恢复上次非零倍率（首次 1.00）。
  const currentSpeed = normalizePageAnimationSpeed(settings.pageAnimationSpeed);
  const lastNonZeroSpeedRef = useRef(
    currentSpeed > 0 ? currentSpeed : DEFAULT_PAGE_ANIMATION_SPEED,
  );
  if (currentSpeed > 0) {
    lastNonZeroSpeedRef.current = currentSpeed;
  }
  const animationsOn = settings.pageAnimations && currentSpeed > 0;

  const setSpeed = (speed: number) => {
    if (speed > 0) {
      lastNonZeroSpeedRef.current = speed;
      onChange({ pageAnimationSpeed: speed });
      return;
    }
    onChange({ pageAnimationSpeed: 0, pageAnimations: false });
  };

  const setAnimations = (value: boolean) => {
    onChange({
      pageAnimations: value,
      pageAnimationSpeed: value
        ? lastNonZeroSpeedRef.current
        : settings.pageAnimationSpeed,
    });
  };

  return (
    <section className="space-y-4">
      <div className="flex items-center gap-2 pb-2 border-b border-border/40">
        <AppWindow className="h-4 w-4 text-primary" />
        <h3 className="text-sm font-medium">{t("settings.windowBehavior")}</h3>
      </div>

      <div className="space-y-3">
        <ToggleRow
          icon={<Power className="h-4 w-4 text-orange-500" />}
          title={t("settings.launchOnStartup")}
          description={t("settings.launchOnStartupDescription")}
          checked={!!settings.launchOnStartup}
          onCheckedChange={(value) => onChange({ launchOnStartup: value })}
        />

        <AnimatePresence initial={false}>
          {settings.launchOnStartup && (
            <motion.div
              key="silent-startup"
              initial={{ opacity: 0, y: 10 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0, y: 10 }}
              transition={{ duration: transitionDuration }}
            >
              <ToggleRow
                icon={<EyeOff className="h-4 w-4 text-green-500" />}
                title={t("settings.silentStartup")}
                description={t("settings.silentStartupDescription")}
                checked={!!settings.silentStartup}
                onCheckedChange={(value) => onChange({ silentStartup: value })}
              />
            </motion.div>
          )}
        </AnimatePresence>

        <ToggleRow
          icon={<AppWindow className="h-4 w-4 text-primary" />}
          title={t("settings.minimizeToTray")}
          description={t("settings.minimizeToTrayDescription")}
          switchThumbClassName="dark:bg-black"
          checked={settings.minimizeToTrayOnClose}
          onCheckedChange={(value) =>
            onChange({ minimizeToTrayOnClose: value })
          }
        />

        <ToggleRow
          icon={<Sparkles className="h-4 w-4 text-violet-500" />}
          title={t("settings.pageAnimations")}
          description={t("settings.pageAnimationsDescription")}
          checked={animationsOn}
          onCheckedChange={setAnimations}
          action={
            settings.pageAnimations ? (
              <PageAnimationSpeedButton
                speed={currentSpeed}
                onChange={setSpeed}
              />
            ) : undefined
          }
        />

        {!isLinux() && (
          <ToggleRow
            icon={<MousePointerClick className="h-4 w-4 text-rose-500" />}
            title={t("settings.trayMenuOnLeftClick")}
            description={t("settings.trayMenuOnLeftClickDescription")}
            checked={settings.trayMenuOnLeftClick}
            onCheckedChange={(value) =>
              onChange({ trayMenuOnLeftClick: value })
            }
          />
        )}

        {isLinux() && (
          <ToggleRow
            icon={<AppWindow className="h-4 w-4 text-kaiser-500" />}
            title={t("settings.useAppWindowControls")}
            description={t("settings.useAppWindowControlsDescription")}
            checked={!!settings.useAppWindowControls}
            onCheckedChange={(value) =>
              onChange({ useAppWindowControls: value })
            }
          />
        )}
      </div>
    </section>
  );
}
