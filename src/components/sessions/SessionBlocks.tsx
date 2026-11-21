import { useMemo, useState } from "react";
import {
  ChevronDown,
  ChevronRight,
  ImageOff,
  Terminal,
  Wrench,
} from "lucide-react";
import { useTranslation } from "react-i18next";

import { cn } from "@/lib/utils";
import type { SessionBlock } from "@/types";
import { renderMarkdown } from "./SessionMarkdown";

interface SessionBlockListProps {
  blocks: SessionBlock[];
  fallback: string;
  isActiveMatch?: boolean;
}

type RenderItem =
  | { kind: "text"; text: string }
  | {
      kind: "tool";
      call?: Extract<SessionBlock, { type: "toolCall" }>;
      result?: Extract<SessionBlock, { type: "toolResult" }>;
    }
  | { kind: "command"; label: string; output?: string }
  | { kind: "image"; path?: string; label?: string; mediaType?: string };

const THINKING_PREFIX = "[thinking] ";

/** 把工具调用与结果按 callId 配对；孤立结果单独成步。 */
export function mergeBlocks(blocks: SessionBlock[]): RenderItem[] {
  const items: RenderItem[] = [];
  const pending = new Map<string, number>();

  for (const block of blocks) {
    switch (block.type) {
      case "toolCall": {
        items.push({ kind: "tool", call: block });
        if (block.id) pending.set(block.id, items.length - 1);
        break;
      }
      case "toolResult": {
        const index = block.callId ? pending.get(block.callId) : undefined;
        if (index !== undefined) {
          const target = items[index];
          if (target.kind === "tool") target.result = block;
          pending.delete(block.callId!);
        } else {
          items.push({ kind: "tool", result: block });
        }
        break;
      }
      case "command":
        items.push({
          kind: "command",
          label: block.label,
          output: block.output,
        });
        break;
      case "image":
        items.push({
          kind: "image",
          path: block.path,
          label: block.label,
          mediaType: block.mediaType,
        });
        break;
      default:
        items.push({ kind: "text", text: block.text });
    }
  }

  return items;
}

export function SessionBlockList({
  blocks,
  fallback,
  isActiveMatch,
}: SessionBlockListProps) {
  const items = useMemo(() => mergeBlocks(blocks), [blocks]);

  if (items.length === 0) {
    return (
      <div
        className={cn(
          "whitespace-pre-wrap break-words [overflow-wrap:anywhere] text-sm leading-relaxed min-w-0",
          isActiveMatch && "ring-1 ring-amber-400/60 rounded",
        )}
      >
        {fallback}
      </div>
    );
  }

  return (
    <div className="space-y-1.5 min-w-0">
      {items.map((item, index) => {
        if (item.kind === "text") {
          if (item.text.startsWith(THINKING_PREFIX)) {
            return (
              <ThinkingRow
                key={index}
                text={item.text.slice(THINKING_PREFIX.length)}
              />
            );
          }
          return (
            <div
              key={index}
              className={cn(
                "break-words [overflow-wrap:anywhere] text-sm leading-relaxed min-w-0",
                isActiveMatch && "ring-1 ring-amber-400/60 rounded",
              )}
            >
              {renderMarkdown(item.text)}
            </div>
          );
        }
        if (item.kind === "command") {
          return (
            <CommandRow key={index} label={item.label} output={item.output} />
          );
        }
        if (item.kind === "image") {
          return (
            <ImageRow
              key={index}
              path={item.path}
              label={item.label}
              mediaType={item.mediaType}
            />
          );
        }
        return <ToolStep key={index} item={item} />;
      })}
    </div>
  );
}

function ThinkingRow({ text }: { text: string }) {
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);

  return (
    <div className="rounded-md border border-border/50 bg-muted/30">
      <button
        type="button"
        aria-expanded={open}
        onClick={() => setOpen((v) => !v)}
        className="flex w-full items-center gap-1.5 px-2 py-1 text-[11px] text-muted-foreground hover:text-foreground transition-colors"
      >
        {open ? (
          <ChevronDown className="size-3" />
        ) : (
          <ChevronRight className="size-3" />
        )}
        <span>
          {t("sessionManager.thinking", { defaultValue: "思考过程" })}
        </span>
      </button>
      {open && (
        <div className="whitespace-pre-wrap break-words px-2 pb-1.5 text-xs text-muted-foreground">
          {text}
        </div>
      )}
    </div>
  );
}

interface ToolStepProps {
  item: Extract<RenderItem, { kind: "tool" }>;
}

function ToolStep({ item }: ToolStepProps) {
  const { t } = useTranslation();
  const result = item.result;
  const failed = result?.failed ?? false;
  const [open, setOpen] = useState(failed);

  const name = item.call?.name ?? result?.name ?? "tool";
  const target = item.call?.target;
  const output = result?.text ?? "";

  return (
    <div
      className={cn(
        "rounded-md border text-xs",
        failed
          ? "border-destructive/40 bg-destructive/5"
          : "border-border/60 bg-muted/30",
      )}
    >
      <button
        type="button"
        aria-expanded={open}
        onClick={() => setOpen((v) => !v)}
        className="flex w-full items-center gap-1.5 px-2 py-1 text-left"
      >
        {open ? (
          <ChevronDown className="size-3 shrink-0" />
        ) : (
          <ChevronRight className="size-3 shrink-0" />
        )}
        <Wrench className="size-3 shrink-0 text-muted-foreground" />
        <span className="font-mono font-medium">{name}</span>
        {target && (
          <span className="truncate text-muted-foreground" title={target}>
            {target}
          </span>
        )}
        <span
          className={cn(
            "ml-auto shrink-0",
            failed
              ? "text-destructive"
              : "text-emerald-600 dark:text-emerald-500",
          )}
        >
          {failed
            ? t("sessionManager.toolFailed", { defaultValue: "失败" })
            : result
              ? t("sessionManager.toolSucceeded", { defaultValue: "成功" })
              : t("sessionManager.toolRunning", { defaultValue: "调用" })}
        </span>
      </button>
      {open && output && (
        <pre className="max-h-72 overflow-auto whitespace-pre-wrap break-words border-t border-border/50 px-2 py-1.5 font-mono text-[12px] leading-relaxed">
          {output}
        </pre>
      )}
    </div>
  );
}

function CommandRow({ label, output }: { label: string; output?: string }) {
  const [open, setOpen] = useState(false);
  const hasOutput = Boolean(output && output.trim());

  return (
    <div className="rounded-md border border-border/60 bg-muted/30 text-xs">
      <button
        type="button"
        aria-expanded={open}
        disabled={!hasOutput}
        onClick={() => setOpen((v) => !v)}
        className="flex w-full items-center gap-1.5 px-2 py-1 text-left"
      >
        {hasOutput ? (
          open ? (
            <ChevronDown className="size-3 shrink-0" />
          ) : (
            <ChevronRight className="size-3 shrink-0" />
          )
        ) : (
          <span className="size-3 shrink-0" />
        )}
        <Terminal className="size-3 shrink-0 text-muted-foreground" />
        <span className="font-mono font-medium">{label}</span>
      </button>
      {open && hasOutput && (
        <pre className="max-h-60 overflow-auto whitespace-pre-wrap break-words border-t border-border/50 px-2 py-1.5 font-mono text-[12px]">
          {output}
        </pre>
      )}
    </div>
  );
}

function ImageRow({
  path,
  label,
  mediaType,
}: {
  path?: string;
  label?: string;
  mediaType?: string;
}) {
  const { t } = useTranslation();
  const [failed, setFailed] = useState(false);

  // 只加载本地图片：远程地址不自动拉取
  const isRemote = !!path && /^(https?:)?\/\//i.test(path);
  const canRender = !!path && !isRemote && !failed;

  if (canRender) {
    return (
      <figure className="my-1">
        <img
          src={path}
          alt={label ?? ""}
          onError={() => setFailed(true)}
          className="max-h-64 rounded-md border border-border/60 object-contain"
        />
        {label && (
          <figcaption className="mt-1 text-[11px] text-muted-foreground">
            {label}
          </figcaption>
        )}
      </figure>
    );
  }

  return (
    <div className="flex items-center gap-1.5 rounded-md border border-border/60 bg-muted/30 px-2 py-1 text-[11px] text-muted-foreground">
      <ImageOff className="size-3" />
      <span>
        {t("sessionManager.imageUnavailable", { defaultValue: "图片不可用" })}
      </span>
      {isRemote && <span>· remote</span>}
      {mediaType && <span className="font-mono">· {mediaType}</span>}
      {label && <span className="truncate">· {label}</span>}
    </div>
  );
}
