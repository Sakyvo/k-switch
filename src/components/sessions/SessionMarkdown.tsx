import { Fragment, type ReactNode } from "react";

import { settingsApi } from "@/lib/api";
import { cn } from "@/lib/utils";

/**
 * 会话正文的 Markdown 可读渲染。
 *
 * 只支持安全的 CommonMark 子集：标题、列表、引用、围栏代码、行内代码、
 * 粗体/斜体、链接。原始 HTML 一律作为文本输出，绝不进入 DOM；外链交给
 * 系统浏览器打开，远程图片不自动加载。
 */
export function renderMarkdown(text: string): ReactNode[] {
  const lines = text.replace(/\r\n/g, "\n").split("\n");
  const nodes: ReactNode[] = [];
  let index = 0;
  let key = 0;

  while (index < lines.length) {
    const line = lines[index];

    // 围栏代码块
    const fence = line.match(/^\s*(`{3,}|~{3,})\s*([\w+-]*)\s*$/);
    if (fence) {
      const marker = fence[1][0];
      const language = fence[2];
      const body: string[] = [];
      index += 1;
      while (index < lines.length) {
        const closing = lines[index].match(/^\s*(`{3,}|~{3,})\s*$/);
        if (closing && closing[1][0] === marker) {
          index += 1;
          break;
        }
        body.push(lines[index]);
        index += 1;
      }
      nodes.push(
        <pre
          key={key++}
          className={cn(
            "my-1.5 overflow-x-auto rounded-md border border-border/60 bg-muted/50 p-2.5",
            "font-mono text-[12.5px] leading-relaxed",
          )}
        >
          {language ? (
            <span className="mb-1 block text-[10px] uppercase tracking-wide text-muted-foreground">
              {language}
            </span>
          ) : null}
          <code className="whitespace-pre">{body.join("\n")}</code>
        </pre>,
      );
      continue;
    }

    if (!line.trim()) {
      index += 1;
      continue;
    }

    // 标题
    const heading = line.match(/^(#{1,6})\s+(.*)$/);
    if (heading) {
      const depth = heading[1].length;
      const sizes = [
        "text-lg font-semibold",
        "text-base font-semibold",
        "text-sm font-semibold",
        "text-sm font-medium",
        "text-sm font-medium",
        "text-sm font-medium",
      ];
      nodes.push(
        <p key={key++} className={cn("mt-2 mb-1 first:mt-0", sizes[depth - 1])}>
          {renderInline(heading[2], `h${key}`)}
        </p>,
      );
      index += 1;
      continue;
    }

    // 分隔线
    if (/^\s*([-*_])\s*\1\s*\1[\s\S]*$/.test(line)) {
      nodes.push(<hr key={key++} className="my-2 border-border/60" />);
      index += 1;
      continue;
    }

    // 无序列表
    if (/^\s*[-*+]\s+/.test(line)) {
      const items: string[] = [];
      while (index < lines.length && /^\s*[-*+]\s+/.test(lines[index])) {
        items.push(lines[index].replace(/^\s*[-*+]\s+/, ""));
        index += 1;
      }
      nodes.push(
        <ul key={key++} className="my-1 list-disc space-y-0.5 pl-5">
          {items.map((item, i) => (
            <li key={i}>{renderInline(item, `ul${key}-${i}`)}</li>
          ))}
        </ul>,
      );
      continue;
    }

    // 有序列表
    if (/^\s*\d+[.)]\s+/.test(line)) {
      const items: string[] = [];
      while (index < lines.length && /^\s*\d+[.)]\s+/.test(lines[index])) {
        items.push(lines[index].replace(/^\s*\d+[.)]\s+/, ""));
        index += 1;
      }
      nodes.push(
        <ol key={key++} className="my-1 list-decimal space-y-0.5 pl-5">
          {items.map((item, i) => (
            <li key={i}>{renderInline(item, `ol${key}-${i}`)}</li>
          ))}
        </ol>,
      );
      continue;
    }

    // 引用
    if (/^\s*>\s?/.test(line)) {
      const quoted: string[] = [];
      while (index < lines.length && /^\s*>\s?/.test(lines[index])) {
        quoted.push(lines[index].replace(/^\s*>\s?/, ""));
        index += 1;
      }
      nodes.push(
        <blockquote
          key={key++}
          className="my-1 border-l-2 border-border pl-2.5 text-muted-foreground"
        >
          {renderInline(quoted.join("\n"), `q${key}`)}
        </blockquote>,
      );
      continue;
    }

    // 普通段落：连续非空行合并
    const paragraph: string[] = [];
    while (
      index < lines.length &&
      lines[index].trim() &&
      !/^\s*(`{3,}|~{3,}|#{1,6}\s|[-*+]\s|\d+[.)]\s|>\s?)/.test(lines[index])
    ) {
      paragraph.push(lines[index]);
      index += 1;
    }
    if (paragraph.length === 0) {
      // 兜底：避免不前进的死循环
      paragraph.push(lines[index] ?? "");
      index += 1;
    }
    nodes.push(
      <p key={key++} className="my-1 whitespace-pre-wrap first:mt-0 last:mb-0">
        {renderInline(paragraph.join("\n"), `p${key}`)}
      </p>,
    );
  }

  return nodes;
}

const INLINE_PATTERN =
  /(`[^`\n]+`)|(\*\*[^*\n]+\*\*)|(\*[^*\n]+\*)|(\[[^\]\n]*\]\([^)\s]+\))/g;

function renderInline(text: string, keyPrefix: string): ReactNode[] {
  const nodes: ReactNode[] = [];
  let lastIndex = 0;
  let token = 0;

  for (const match of text.matchAll(INLINE_PATTERN)) {
    const start = match.index ?? 0;
    if (start > lastIndex) nodes.push(text.slice(lastIndex, start));

    const raw = match[0];
    const key = `${keyPrefix}-i${token++}`;

    if (raw.startsWith("`")) {
      nodes.push(
        <code
          key={key}
          className="rounded bg-muted px-1 py-0.5 font-mono text-[12.5px]"
        >
          {raw.slice(1, -1)}
        </code>,
      );
    } else if (raw.startsWith("**")) {
      nodes.push(
        <strong key={key} className="font-semibold">
          {raw.slice(2, -2)}
        </strong>,
      );
    } else if (raw.startsWith("*")) {
      nodes.push(<em key={key}>{raw.slice(1, -1)}</em>);
    } else {
      const link = raw.match(/^\[([^\]]*)\]\(([^)\s]+)\)$/);
      if (link && isSafeExternalUrl(link[2])) {
        nodes.push(
          <a
            key={key}
            href={link[2]}
            onClick={(event) => {
              event.preventDefault();
              void settingsApi.openExternal(link[2]);
            }}
            className="text-primary underline underline-offset-2 break-all"
          >
            {link[1] || link[2]}
          </a>,
        );
      } else {
        // 非 http(s) 链接保持纯文本，不触发任何打开动作
        nodes.push(<Fragment key={key}>{raw}</Fragment>);
      }
    }

    lastIndex = start + raw.length;
  }

  if (lastIndex < text.length) nodes.push(text.slice(lastIndex));
  return nodes;
}

function isSafeExternalUrl(url: string): boolean {
  return /^https?:\/\//i.test(url);
}
