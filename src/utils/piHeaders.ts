export interface PiHeaderRow {
  id: string;
  name: string;
  value: string;
}

export interface PiHeaderTemplate {
  name: string;
  headers: Record<string, string>;
}

export const PI_HEADER_PRESETS: PiHeaderTemplate[] = [
  {
    name: "Claude Code",
    headers: {
      "User-Agent": "claude-cli/2.1.319 (external, cli)",
      "x-app": "cli",
      "anthropic-version": "2023-06-01",
      "anthropic-beta": "claude-code-20250219",
      Accept: "application/json",
      "Content-Type": "application/json",
    },
  },
  {
    name: "Codex",
    headers: {
      "User-Agent": "codex_cli_rs/1.2.4 (compatible; pi-agent/latest)",
      "OpenAI-Beta": "responses=experimental",
      "X-Codex-Client": "pi-terminal-tui",
      "X-Client-Version": "1.2.4",
      Accept: "application/json, text/event-stream",
    },
  },
];

let rowId = 0;
export function newHeaderRow(name = "", value = ""): PiHeaderRow {
  return { id: String(++rowId), name, value };
}

export function headersToRows(headers: unknown): PiHeaderRow[] {
  if (!headers || typeof headers !== "object" || Array.isArray(headers))
    return [];
  return Object.entries(headers).flatMap(([name, value]) =>
    typeof value === "string" ? [newHeaderRow(name, value)] : [],
  );
}

export function headerMap(rows: PiHeaderRow[]): Record<string, string> {
  return Object.fromEntries(rows.map(({ name, value }) => [name, value]));
}

/** 剔除头名与值同时为空的空白行；单边为空仍保留，交后端明确报错 */
export function nonEmptyRows(rows: PiHeaderRow[]): PiHeaderRow[] {
  return rows.filter(({ name, value }) => name !== "" || value !== "");
}

export function headerError(
  rows: PiHeaderRow[],
): { code: string; row: number } | null {
  const seen = new Set<string>();
  for (const [index, { name, value }] of rows.entries()) {
    const row = index + 1;
    if (!/^[!#$%&'*+.^_`|~0-9A-Za-z-]+$/.test(name))
      return { code: "invalidName", row };
    if (/[\x00-\x08\x0a-\x1f\x7f]/.test(value))
      return { code: "invalidValue", row };
    if (seen.has(name.toLowerCase())) return { code: "duplicate", row };
    seen.add(name.toLowerCase());
  }
  return null;
}

export function sameHeaders(
  rows: PiHeaderRow[],
  headers: Record<string, string>,
): boolean {
  if (headerError(rows) || rows.length !== Object.keys(headers).length)
    return false;
  const normalized = new Map(
    Object.entries(headers).map(([name, value]) => [name.toLowerCase(), value]),
  );
  return rows.every(
    ({ name, value }) => normalized.get(name.toLowerCase()) === value,
  );
}

/** 模型级请求头（保持原键名，非字符串值忽略） */
export function modelHeaders(
  model: Record<string, unknown>,
): Record<string, string> {
  const raw = model.headers;
  if (!raw || typeof raw !== "object" || Array.isArray(raw)) return {};
  return Object.fromEntries(
    Object.entries(raw as Record<string, unknown>).flatMap(([name, value]) =>
      typeof value === "string" ? [[name, value] as const] : [],
    ),
  );
}

/**
 * 按 HTTP 语义合并请求头：后者覆盖同名前者的值（头名不区分大小写），
 * 前者的其他头保留，且不产生同名大小写变体。
 */
export function mergeHeaders(
  base: Record<string, string>,
  overrides: Record<string, string>,
): Record<string, string> {
  const merged = new Map<string, { name: string; value: string }>();
  for (const [name, value] of Object.entries(base)) {
    merged.set(name.toLowerCase(), { name, value });
  }
  for (const [name, value] of Object.entries(overrides)) {
    const key = name.toLowerCase();
    const existing = merged.get(key);
    merged.set(key, { name: existing?.name ?? name, value });
  }
  return Object.fromEntries(
    [...merged.values()].map(({ name, value }) => [name, value]),
  );
}
