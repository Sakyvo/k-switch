import { memo, useState } from "react";
import {
  ChevronDown,
  ChevronRight,
  ChevronUp,
  Copy,
  EyeOff,
} from "lucide-react";
import { useTranslation } from "react-i18next";

import { Button } from "@/components/ui/button";
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from "@/components/ui/tooltip";
import { cn } from "@/lib/utils";
import type { SessionMessage } from "@/types";
import { SessionBlockList } from "./SessionBlocks";
import {
  formatTimestamp,
  getRoleLabel,
  getRoleTone,
  highlightText,
} from "./utils";

const COLLAPSE_THRESHOLD = 3000;
const COLLAPSED_LENGTH = 1500;

interface SessionMessageItemProps {
  message: SessionMessage;
  isActive: boolean;
  searchQuery?: string;
  showInjected?: boolean;
  onCopy: (content: string) => void;
}

export const SessionMessageItem = memo(function SessionMessageItem({
  message,
  isActive,
  searchQuery,
  showInjected = false,
  onCopy,
}: SessionMessageItemProps) {
  const { t } = useTranslation();
  const [expanded, setExpanded] = useState(false);
  const [injectedOpen, setInjectedOpen] = useState(false);

  // 注入内容默认隐藏，由当前会话的开关控制
  if (message.injected && !showInjected) return null;

  const hasBlocks = (message.blocks?.length ?? 0) > 0;
  const isLong = !hasBlocks && message.content.length > COLLAPSE_THRESHOLD;
  const hasSearchMatch =
    isLong &&
    !expanded &&
    !!searchQuery &&
    message.content.toLowerCase().includes(searchQuery.toLowerCase());
  const collapsed = isLong && !expanded && !hasSearchMatch;
  const displayContent = collapsed
    ? message.content.slice(0, COLLAPSED_LENGTH) + "…"
    : message.content;

  if (message.injected) {
    const summary = message.content.trim().replace(/\s+/g, " ");
    return (
      <div
        className={cn(
          "rounded-lg border border-dashed px-3 py-2 min-w-0",
          "bg-muted/20 border-border/50",
          isActive && "ring-2 ring-primary ring-offset-2",
        )}
      >
        <button
          type="button"
          aria-expanded={injectedOpen}
          onClick={() => setInjectedOpen((v) => !v)}
          className="flex w-full items-center gap-1.5 text-left text-xs text-muted-foreground hover:text-foreground transition-colors"
        >
          {injectedOpen ? (
            <ChevronDown className="size-3 shrink-0" />
          ) : (
            <ChevronRight className="size-3 shrink-0" />
          )}
          <EyeOff className="size-3 shrink-0" />
          <span className="font-medium">
            {t("sessionManager.roleInjected", { defaultValue: "上下文注入" })}
          </span>
          {!injectedOpen && (
            <span className="truncate opacity-70" title={summary}>
              · {summary.slice(0, 120)}
            </span>
          )}
        </button>
        {injectedOpen && (
          <pre className="mt-1.5 max-h-80 overflow-auto whitespace-pre-wrap break-words border-t border-border/40 pt-1.5 font-mono text-[12px] leading-relaxed text-muted-foreground">
            {message.content}
          </pre>
        )}
      </div>
    );
  }

  return (
    <div
      className={cn(
        "rounded-lg border px-3 py-2.5 relative group transition-shadow min-w-0",
        message.role.toLowerCase() === "user"
          ? "bg-primary/5 border-primary/20 ml-8"
          : message.role.toLowerCase() === "assistant"
            ? "bg-blue-500/5 border-blue-500/20 mr-8"
            : "bg-muted/40 border-border/60",
        isActive && "ring-2 ring-primary ring-offset-2",
      )}
    >
      <Tooltip>
        <TooltipTrigger asChild>
          <Button
            variant="ghost"
            size="icon"
            className="absolute top-2 right-2 size-6 opacity-0 group-hover:opacity-100 transition-opacity"
            onClick={() => onCopy(message.content)}
          >
            <Copy className="size-3" />
          </Button>
        </TooltipTrigger>
        <TooltipContent>
          {t("sessionManager.copyMessage", {
            defaultValue: "复制内容",
          })}
        </TooltipContent>
      </Tooltip>
      <div className="flex items-center justify-between text-xs mb-1.5 pr-6">
        <span className={cn("font-semibold", getRoleTone(message.role))}>
          {getRoleLabel(message.role, t)}
        </span>
        {message.ts && (
          <span className="text-muted-foreground">
            {formatTimestamp(message.ts)}
          </span>
        )}
      </div>

      {hasBlocks ? (
        <SessionBlockList
          blocks={message.blocks ?? []}
          fallback={message.content}
          isActiveMatch={
            !!searchQuery &&
            message.content.toLowerCase().includes(searchQuery.toLowerCase())
          }
        />
      ) : (
        <>
          <div className="whitespace-pre-wrap break-words [overflow-wrap:anywhere] text-sm leading-relaxed min-w-0">
            {searchQuery
              ? highlightText(displayContent, searchQuery)
              : displayContent}
          </div>
          {isLong && !hasSearchMatch && (
            <button
              type="button"
              aria-expanded={expanded}
              onClick={() => setExpanded((v) => !v)}
              className="flex items-center gap-1 mt-1.5 text-xs text-muted-foreground hover:text-foreground transition-colors"
            >
              {expanded ? (
                <>
                  <ChevronUp className="size-3" />
                  {t("sessionManager.collapseContent", {
                    defaultValue: "收起",
                  })}
                </>
              ) : (
                <>
                  <ChevronDown className="size-3" />
                  {t("sessionManager.expandContent", {
                    defaultValue: "展开完整内容",
                  })}
                  <span className="text-muted-foreground/60">
                    ({Math.round(message.content.length / 1000)}k)
                  </span>
                </>
              )}
            </button>
          )}
        </>
      )}
    </div>
  );
});
