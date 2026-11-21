import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { Settings2 } from "lucide-react";

import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import {
  Popover,
  PopoverContent,
  PopoverTrigger,
} from "@/components/ui/popover";
import { normalizePageAnimationSpeed } from "@/lib/animationSpeed";

const PRESETS = [0.33, 0.75, 1, 1.5, 0];

const formatSpeed = (value: number): string => value.toFixed(2);

interface PageAnimationSpeedButtonProps {
  speed: number | undefined;
  onChange: (speed: number) => void;
}

/**
 * 188：页面动画速率入口（齿轮）。
 * 只在动画开启时由父级渲染；0.00 等同关闭，由父级同步开关。
 * 弹窗只有四项：标题 / 0.00 = off / 输入框 / 预设；不写任何说明文字。
 */
export function PageAnimationSpeedButton({
  speed,
  onChange,
}: PageAnimationSpeedButtonProps) {
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);
  const [draft, setDraft] = useState(
    formatSpeed(normalizePageAnimationSpeed(speed)),
  );
  const label = t("settings.pageAnimationSpeed");
  const currentSpeed = normalizePageAnimationSpeed(speed);

  useEffect(() => {
    if (!open) {
      setDraft(formatSpeed(normalizePageAnimationSpeed(speed)));
    }
  }, [open, speed]);

  const commit = (value: number) => {
    const normalized = normalizePageAnimationSpeed(value);
    setDraft(formatSpeed(normalized));
    onChange(normalized);
  };

  return (
    <Popover open={open} onOpenChange={setOpen}>
      <PopoverTrigger asChild>
        <button
          type="button"
          aria-label={label}
          title={label}
          className="flex h-6 w-6 items-center justify-center rounded-md text-muted-foreground transition-colors hover:bg-muted hover:text-foreground"
        >
          <Settings2 className="h-3.5 w-3.5" />
        </button>
      </PopoverTrigger>
      <PopoverContent
        align="end"
        sideOffset={6}
        collisionPadding={8}
        className="w-60 space-y-2"
      >
        <p className="text-xs font-medium">{label}</p>
        <p className="text-[11px] text-muted-foreground">
          {t("settings.pageAnimationSpeedOff")}
        </p>

        <Input
          aria-label={t("settings.pageAnimationSpeedValue")}
          inputMode="decimal"
          value={draft}
          onChange={(event) => setDraft(event.target.value)}
          onBlur={() => commit(Number.parseFloat(draft))}
          onKeyDown={(event) => {
            if (event.key === "Enter") {
              commit(Number.parseFloat(draft));
            }
          }}
          className="h-8 text-xs"
        />

        <div className="grid grid-cols-5 gap-1">
          {PRESETS.map((preset) => (
            <Button
              key={preset}
              type="button"
              variant={currentSpeed === preset ? "secondary" : "outline"}
              size="sm"
              className="h-7 px-0 text-[11px]"
              aria-label={`settings.pageAnimationSpeedPreset ${formatSpeed(preset)}`}
              onClick={() => commit(preset)}
            >
              {formatSpeed(preset)}
            </Button>
          ))}
        </div>
      </PopoverContent>
    </Popover>
  );
}
