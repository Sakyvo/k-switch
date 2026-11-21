import { describe, expect, it } from "vitest";

import {
  ANIMATION_SPEED_BASE,
  DEFAULT_PAGE_ANIMATION_SPEED,
  MAX_PAGE_ANIMATION_SPEED,
  MIN_PAGE_ANIMATION_SPEED,
  normalizePageAnimationSpeed,
  pageTransitionDuration,
} from "@/lib/animationSpeed";

describe("normalizePageAnimationSpeed", () => {
  it.each([
    [undefined, 1],
    [null, 1],
    [Number.NaN, 1],
    [-1, 1],
    [11, 1],
    [0.2, 1],
    [0, 0],
    [0.33, 0.33],
    [1, 1],
    [1.5, 1.5],
    [10, 10],
  ])("%s → %s", (input, expected) => {
    expect(normalizePageAnimationSpeed(input as number)).toBe(expected);
  });

  it("保留两位小数（四舍五入）", () => {
    expect(normalizePageAnimationSpeed(1.234)).toBe(1.23);
    expect(normalizePageAnimationSpeed(1.235)).toBe(1.24);
    expect(normalizePageAnimationSpeed(2.999)).toBe(3);
  });

  it("界限常量与文档一致", () => {
    expect(MIN_PAGE_ANIMATION_SPEED).toBe(0.33);
    expect(MAX_PAGE_ANIMATION_SPEED).toBe(10);
    expect(DEFAULT_PAGE_ANIMATION_SPEED).toBe(1);
    expect(ANIMATION_SPEED_BASE).toBe(1.5);
  });
});

describe("pageTransitionDuration", () => {
  const base = 0.3;

  it("1.00 表示比基准快 1.5 倍", () => {
    expect(pageTransitionDuration(base, 1, true)).toBeCloseTo(base / 1.5, 10);
  });

  it("倍率越大时长越短", () => {
    expect(pageTransitionDuration(base, 10, true)).toBeCloseTo(base / 15, 10);
    expect(pageTransitionDuration(base, 0.33, true)).toBeCloseTo(
      base / (1.5 * 0.33),
      10,
    );
  });

  it("关闭动画或 0.00 倍率时立即呈现", () => {
    expect(pageTransitionDuration(base, 1, false)).toBe(0);
    expect(pageTransitionDuration(base, 0, true)).toBe(0);
  });

  it("非法倍率回落默认值", () => {
    expect(pageTransitionDuration(base, Number.NaN, true)).toBeCloseTo(
      base / 1.5,
      10,
    );
  });
});
