import { Fragment, type ReactNode } from "react";
import { cn } from "@/lib/utils";
import { highlightText } from "./utils";

/**
 * 标题类短文本的行内 Markdown 出口。
 *
 * 左栏会话标题、右栏详情标题与右侧目录预览共用这里：清洗块级标记，
 * 只渲染行内样式，链接只取文字（不在 2 行 clamp 里制造可点击元素），
 * 最后叠加搜索高亮。
 */

/** 清洗块级标记：标题符、引用符、列表符、围栏行与分隔线。 */
export function stripBlockMarkers(text: string): string {
  const kept: string[] = [];

  for (const raw of text.replace(/\r\n/g, "\n").split("\n")) {
    const line = raw.trim();
    if (!line) continue;
    // 围栏行整行丢弃，围栏内的内容仍保留
    if (/^(`{3,}|~{3,})/.test(line)) continue;
    // 水平分隔线不产生可读内容
    if (/^([-*_])\s*\1\s*\1[\s\S]*$/.test(line)) continue;

    const stripped = line
      .replace(/^#{1,6}\s+/, "")
      .replace(/^>\s?/, "")
      .replace(/^[-*+]\s+/, "")
      .replace(/^\d+[.)]\s+/, "")
      // 行内残留的分隔线（如 “标题 ---- 附注”）不产生可读内容
      .replace(/\s*[-=]{3,}\s*/g, " ")
      .trim();

    if (stripped) kept.push(stripped);
  }

  return kept.join(" ");
}

const INLINE_PATTERN =
  /(`[^`\n]+`)|(\*\*[^*\n]+\*\*)|(\*[^*\n]+\*)|(\[[^\]\n]*\]\([^)\s]+\))/g;

export function renderInlineMarkdown(
  text: string,
  searchQuery?: string,
): ReactNode[] {
  const cleaned = stripBlockMarkers(text);
  if (!cleaned) return [];

  const nodes: ReactNode[] = [];
  let lastIndex = 0;
  let key = 0;

  const withHighlight = (part: string, prefix: string): ReactNode => {
    const node = searchQuery ? highlightText(part, searchQuery) : part;
    return <Fragment key={`${prefix}${key++}`}>{node}</Fragment>;
  };

  for (const match of cleaned.matchAll(INLINE_PATTERN)) {
    const start = match.index ?? 0;
    if (start > lastIndex) {
      nodes.push(withHighlight(cleaned.slice(lastIndex, start), "t"));
    }

    const raw = match[0];
    if (raw.startsWith("`")) {
      nodes.push(
        <code
          key={`c${key++}`}
          className="rounded bg-muted px-0.5 py-px font-mono text-[0.92em]"
        >
          {raw.slice(1, -1)}
        </code>,
      );
    } else if (raw.startsWith("**")) {
      nodes.push(
        <strong key={`b${key++}`} className="font-semibold">
          {withHighlight(raw.slice(2, -2), "bs")}
        </strong>,
      );
    } else if (raw.startsWith("*")) {
      nodes.push(
        <em key={`e${key++}`}>{withHighlight(raw.slice(1, -1), "es")}</em>,
      );
    } else {
      // 链接只取文字
      const link = raw.match(/^\[([^\]]*)\]\(([^)\s]+)\)$/);
      nodes.push(withHighlight(link?.[1] ?? raw, "l"));
    }

    lastIndex = start + raw.length;
  }

  if (lastIndex < cleaned.length) {
    nodes.push(withHighlight(cleaned.slice(lastIndex), "t"));
  }

  return nodes;
}

export function SessionTitleText({
  text,
  searchQuery,
  className,
}: {
  text: string;
  searchQuery?: string;
  className?: string;
}) {
  return (
    <span className={cn(className)}>
      {renderInlineMarkdown(text, searchQuery)}
    </span>
  );
}
