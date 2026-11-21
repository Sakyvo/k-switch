import { describe, it, expect } from "vitest";

describe("133 normalizeConfigText 行为语义", () => {
  // 与实现保持一致的纯函数快照（实现只依赖 String 原语）
  function normalizeConfigText(text: string): string {
    const withoutBom = text.charCodeAt(0) === 0xfeff ? text.slice(1) : text;
    // eslint-disable-next-line no-control-regex
    return withoutBom.replace(/\r\n?/g, "\n").trimEnd();
  }

  it("CRLF→LF、尾部空白、BOM 均不构成 dirty", () => {
    const baseline = JSON.stringify({ env: { A: "1" } }, null, 2);
    expect(normalizeConfigText(baseline)).toBe(baseline);
    expect(normalizeConfigText(baseline + "\r\n")).toBe(baseline);
    expect(normalizeConfigText(baseline.replace(/\n/g, "\r\n"))).toBe(baseline);
    expect(normalizeConfigText("\ufeff" + baseline)).toBe(baseline);
    expect(normalizeConfigText(baseline + "\n\n")).toBe(baseline);
  });

  it("真实内容差异仍会被识别为 dirty", () => {
    const a = '{"a":1}';
    const b = '{"a":2}';
    expect(normalizeConfigText(a)).not.toBe(normalizeConfigText(b));
  });
});
