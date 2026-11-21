import { describe, expect, it } from "vitest";

import { parsePiModelProfiles } from "@/utils/piModelProfiles";

const SAMPLE = `# Pi 模型画像目录

说明文字（应被忽略）。

| keyword | contextWindow | maxTokens | thinking | input |
| --- | --- | --- | --- | --- |
| gpt-5.5-pro | 278528 | - | low=medium, medium=medium, high=high, xhigh=xhigh, max=xhigh | - |
| deepseek-v4-pro | - | 393216 | low=low, medium=low, high=high, xhigh=max, max=max | text |
| qwen3.8 | 262144 | - | low=low, medium=medium, high=xhigh, xhigh=xhigh, max=xhigh | - |
| grok-4.5 | 524288 | 524288 | - | - |
`;

describe("parsePiModelProfiles（107）", () => {
  it("解析目录表为结构化画像清单", () => {
    const rows = parsePiModelProfiles(SAMPLE);
    expect(rows).toHaveLength(4);

    expect(rows[0]).toEqual({
      keyword: "gpt-5.5-pro",
      contextWindow: 278528,
      maxTokens: null,
      thinking: "low=medium, medium=medium, high=high, xhigh=xhigh, max=xhigh",
      input: null,
    });

    expect(rows[1]).toEqual({
      keyword: "deepseek-v4-pro",
      contextWindow: null,
      maxTokens: 393216,
      thinking: "low=low, medium=low, high=high, xhigh=max, max=max",
      input: "text",
    });

    expect(rows[2].keyword).toBe("qwen3.8");
    expect(rows[2].contextWindow).toBe(262144);
  });

  it("恒等 thinking（-）保持 null", () => {
    const rows = parsePiModelProfiles(SAMPLE);
    expect(rows[3].thinking).toBeNull();
    expect(rows[3].input).toBeNull();
  });

  it("表头非数值列容错：非表行/分隔行被忽略", () => {
    const rows = parsePiModelProfiles(SAMPLE);
    expect(
      rows.some((r) => r.keyword === "keyword" || r.keyword === "---"),
    ).toBe(false);
  });

  it("空输入或无表返回空数组", () => {
    expect(parsePiModelProfiles("")).toEqual([]);
    expect(parsePiModelProfiles("no table here")).toEqual([]);
  });
});
