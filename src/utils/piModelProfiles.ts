/**
 * 107：解析 pi-model-profiles.md 的目录表（唯一事实源，见 ADR-0012）。
 * `-` 表示沿用兜底/恒等语义，归一为 null。
 */
export interface PiModelProfileRow {
  keyword: string;
  contextWindow: number | null;
  maxTokens: number | null;
  thinking: string | null;
  input: string | null;
}

const parseToken = (value: string): number | null => {
  const trimmed = value.trim();
  if (trimmed === "" || trimmed === "-") return null;
  const parsed = Number.parseInt(trimmed, 10);
  return Number.isNaN(parsed) ? null : parsed;
};

const parseText = (value: string): string | null => {
  const trimmed = value.trim();
  return trimmed === "" || trimmed === "-" ? null : trimmed;
};

export function parsePiModelProfiles(markdown: string): PiModelProfileRow[] {
  const rows: PiModelProfileRow[] = [];
  for (const rawLine of markdown.split(/\r?\n/)) {
    const line = rawLine.trim();
    if (!line.startsWith("|")) continue;
    const cells = line
      .split("|")
      .slice(1, -1)
      .map((cell) => cell.trim());
    if (cells.length < 5) continue;
    // 表头与分隔行
    if (cells[0] === "keyword" || /^-{3,}$/.test(cells[0])) continue;
    rows.push({
      keyword: cells[0],
      contextWindow: parseToken(cells[1]),
      maxTokens: parseToken(cells[2]),
      thinking: parseText(cells[3]),
      input: parseText(cells[4]),
    });
  }
  return rows;
}
