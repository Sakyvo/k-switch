import type { CSSProperties } from "react";
import { useSortable } from "@dnd-kit/sortable";
import { CSS } from "@dnd-kit/utilities";
import { useTranslation } from "react-i18next";
import { Copy, GripVertical, SquarePen, Trash2 } from "lucide-react";

import { ProviderIcon } from "@/components/ProviderIcon";
import { cn } from "@/lib/utils";
import { ConfirmDeleteButton } from "@/components/ConfirmDeleteButton";
import { deriveWebsiteUrl } from "@/lib/websiteUrl";
import type { PiProviderEntry } from "@/lib/api/pi";

const iconButtonClass = "h-8 w-8 p-1";

interface SortablePiProviderCardProps {
  entry: PiProviderEntry;
  onEdit: (entry: PiProviderEntry) => void;
  onDelete: (entry: PiProviderEntry) => void;
  onDuplicate: (entry: PiProviderEntry) => void;
  onOpenWebsite: (url: string) => void;
}

export function SortablePiProviderCard({
  entry,
  onEdit,
  onDelete,
  onDuplicate,
  onOpenWebsite,
}: SortablePiProviderCardProps) {
  const { t } = useTranslation();
  const {
    attributes,
    listeners,
    setNodeRef,
    transform,
    transition,
    isDragging,
  } = useSortable({ id: entry.key });

  const style: CSSProperties = {
    transform: CSS.Transform.toString(transform),
    transition,
  };

  const config = entry.config as Record<string, unknown>;
  const baseUrl = typeof config.baseUrl === "string" ? config.baseUrl : "";
  // 104：展示层格式化——卡片 URL 去掉尾部 /v1（保存值与请求值不变）
  const displayBaseUrl = baseUrl.replace(/\/v1\/?$/, "");

  return (
    <div
      ref={setNodeRef}
      style={style}
      className={cn(
        "relative overflow-hidden rounded-xl border border-border p-4",
        "bg-card text-card-foreground group",
        "hover:border-border-active hover:shadow-sm",
        // 只给 hover 色彩/阴影加过渡 —— 不动 transform,拖拽跟手(094)
        "transition-[border-color,box-shadow,color] duration-200",
        isDragging && "cursor-grabbing border-primary shadow-lg scale-105 z-10",
      )}
    >
      <div className="flex items-center gap-2">
        <button
          type="button"
          className={cn(
            "-ml-1.5 flex-shrink-0 cursor-grab active:cursor-grabbing p-1.5",
            "text-muted-foreground/50 hover:text-muted-foreground transition-colors",
          )}
          aria-label={t("pi.dragHandle")}
          {...attributes}
          {...listeners}
        >
          <GripVertical className="h-4 w-4" />
        </button>

        <div className="h-8 w-8 flex-shrink-0 rounded-lg bg-muted border border-border flex items-center justify-center overflow-hidden">
          <ProviderIcon name={entry.key} size={20} />
        </div>

        <div className="min-w-0 flex-1 space-y-1">
          <div className="flex flex-wrap items-center gap-2 min-h-7">
            <h3 className="text-base font-semibold leading-none">
              {entry.key}
            </h3>
            {entry.builtinInheritance && (
              <span className="inline-flex items-center rounded-md bg-muted px-1.5 py-0.5 text-[10px] font-semibold text-muted-foreground">
                {t("pi.builtinInheritanceBadge")}
              </span>
            )}
            {!entry.builtinInheritance && (
              <span className="text-xs text-muted-foreground">
                {t("pi.modelsCount", { count: entry.modelsCount })}
              </span>
            )}
          </div>
          {baseUrl ? (
            <button
              type="button"
              onClick={() => onOpenWebsite(deriveWebsiteUrl(baseUrl))}
              className={cn(
                "inline-flex items-center text-sm max-w-[280px]",
                "text-blue-500 transition-colors hover:underline dark:text-blue-400 cursor-pointer",
              )}
              title={baseUrl}
            >
              <span className="truncate">{displayBaseUrl}</span>
            </button>
          ) : (
            <span className="text-sm text-muted-foreground">
              {t("pi.noBaseUrl")}
            </span>
          )}
        </div>

        <div className="flex items-center gap-1 opacity-0 transition-opacity group-hover:opacity-100">
          <button
            type="button"
            onClick={() => onEdit(entry)}
            title={t("common.edit")}
            className={cn(
              iconButtonClass,
              "text-muted-foreground hover:text-foreground hover:bg-muted rounded-md inline-flex items-center justify-center",
            )}
          >
            <SquarePen className="h-4 w-4" />
          </button>
          <button
            type="button"
            onClick={() => onDuplicate(entry)}
            title={t("common.duplicate")}
            className={cn(
              iconButtonClass,
              "text-muted-foreground hover:text-foreground hover:bg-muted rounded-md inline-flex items-center justify-center",
            )}
          >
            <Copy className="h-4 w-4" />
          </button>
          <ConfirmDeleteButton
            size="icon"
            variant="ghost"
            onConfirm={() => onDelete(entry)}
            title={t("common.delete")}
            className={cn(
              iconButtonClass,
              "text-destructive hover:text-destructive hover:bg-destructive/10 rounded-md inline-flex items-center justify-center",
            )}
          >
            <Trash2 className="h-4 w-4" />
          </ConfirmDeleteButton>
        </div>
      </div>
    </div>
  );
}
