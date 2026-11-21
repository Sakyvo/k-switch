import { useTranslation } from "react-i18next";
import { Label } from "@/components/ui/label";
import { Input } from "@/components/ui/input";
import { Switch } from "@/components/ui/switch";
import { Link2, Lightbulb, Zap } from "lucide-react";
import {
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger,
} from "@/components/ui/tooltip";

interface EndpointFieldProps {
  id: string;
  label: string;
  value: string;
  onChange: (value: string) => void;
  placeholder: string;
  hint?: string;
  fullUrlHint?: string;
  showManageButton?: boolean;
  onManageClick?: () => void;
  manageButtonLabel?: string;
  showFullUrlToggle?: boolean;
  /** 139: false 时不在字段内渲染提示条(由父级渲染整行提示) */
  inlineHint?: boolean;
  /** 将提示改为「管理与测速」左侧灯泡的 hover tooltip */
  hintInTooltip?: boolean;
  isFullUrl?: boolean;
  onFullUrlChange?: (value: boolean) => void;
}

export function EndpointField({
  id,
  label,
  value,
  onChange,
  placeholder,
  hint,
  fullUrlHint,
  showManageButton = true,
  onManageClick,
  manageButtonLabel,
  showFullUrlToggle = false,
  inlineHint = true,
  hintInTooltip = false,
  isFullUrl = false,
  onFullUrlChange,
}: EndpointFieldProps) {
  const { t } = useTranslation();

  const defaultManageLabel = t("providerForm.manageAndTest", {
    defaultValue: "管理和测速",
  });
  const effectiveHint =
    showFullUrlToggle && isFullUrl
      ? fullUrlHint ||
        t("providerForm.fullUrlHint", {
          defaultValue:
            "💡 请填写完整请求 URL，并且必须开启代理后使用；代理将直接使用此 URL，不拼接路径",
        })
      : hint;
  const tooltipHint = effectiveHint?.replace(/^\s*💡\s*/, "");

  return (
    <div className="space-y-2">
      <div className="flex h-9 flex-wrap items-center justify-between gap-2">
        <div className="flex flex-wrap items-center gap-3">
          <Label htmlFor={id}>{label}</Label>
          {showFullUrlToggle && onFullUrlChange ? (
            <div className="flex items-center gap-2 rounded-full border border-border/70 bg-muted/30 px-2.5 py-1">
              <Link2
                className={`h-3.5 w-3.5 ${
                  isFullUrl ? "text-primary" : "text-muted-foreground"
                }`}
              />
              <span
                className={`text-xs font-medium ${
                  isFullUrl ? "text-foreground" : "text-muted-foreground"
                }`}
              >
                {t("providerForm.fullUrlLabel", {
                  defaultValue: "完整 URL",
                })}
              </span>
              <Switch
                checked={isFullUrl}
                onCheckedChange={onFullUrlChange}
                aria-label={t("providerForm.fullUrlLabel", {
                  defaultValue: "完整 URL",
                })}
                className="h-5 w-9"
              />
            </div>
          ) : null}
        </div>
        {hintInTooltip || (showManageButton && onManageClick) ? (
          <div className="flex items-center gap-3">
            {hintInTooltip && effectiveHint ? (
              <TooltipProvider delayDuration={150}>
                <Tooltip>
                  <TooltipTrigger asChild>
                    <button
                      type="button"
                      aria-label={tooltipHint}
                      className="flex items-center text-muted-foreground transition-colors hover:text-foreground"
                    >
                      <Lightbulb className="h-3.5 w-3.5" />
                    </button>
                  </TooltipTrigger>
                  <TooltipContent
                    side="top"
                    align="end"
                    className="max-w-sm text-xs leading-relaxed"
                  >
                    {tooltipHint}
                  </TooltipContent>
                </Tooltip>
              </TooltipProvider>
            ) : null}
            {showManageButton && onManageClick ? (
              <button
                type="button"
                onClick={onManageClick}
                className="flex items-center gap-1 text-xs text-muted-foreground hover:text-foreground transition-colors"
              >
                <Zap className="h-3.5 w-3.5" />
                {manageButtonLabel || defaultManageLabel}
              </button>
            ) : null}
          </div>
        ) : null}
      </div>
      <Input
        id={id}
        type="text"
        value={value}
        onChange={(e) => onChange(e.target.value)}
        placeholder={placeholder}
        autoComplete="off"
      />
      {!hintInTooltip && inlineHint && effectiveHint ? (
        <div className="p-3 bg-primary text-primary-foreground border border-primary rounded-lg">
          <p className="text-xs">{effectiveHint}</p>
        </div>
      ) : null}
    </div>
  );
}
