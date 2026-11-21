/**
 * 188：页面动画速度倍率。
 *
 * 基准映射（CONTEXT.md「动画速度倍率」）：实际时长 = 基准时长 ÷ (1.5 × 倍率)，
 * 即显示值 1.00 表示比历史基准快 1.5 倍；数值越大越快。
 * 合法取值：0（等同关闭）或 0.33–10.00，统一保留两位小数。
 */

export const ANIMATION_SPEED_BASE = 1.5;
export const MIN_PAGE_ANIMATION_SPEED = 0.33;
export const MAX_PAGE_ANIMATION_SPEED = 10;
export const DEFAULT_PAGE_ANIMATION_SPEED = 1;

const round2 = (value: number): number => Math.round(value * 100) / 100;

/** 只接受 0 或 0.33–10.00；缺失、NaN、超界一律回落默认值。 */
export function normalizePageAnimationSpeed(value?: number | null): number {
  if (typeof value !== "number" || !Number.isFinite(value)) {
    return DEFAULT_PAGE_ANIMATION_SPEED;
  }
  const rounded = round2(value);
  if (rounded === 0) return 0;
  if (
    rounded < MIN_PAGE_ANIMATION_SPEED ||
    rounded > MAX_PAGE_ANIMATION_SPEED
  ) {
    return DEFAULT_PAGE_ANIMATION_SPEED;
  }
  return rounded;
}

/** 受开关与倍率共同门控的过渡时长：关闭或 0.00 倍率时立即呈现。 */
export function pageTransitionDuration(
  baseSeconds: number,
  speed: number | undefined,
  animationsEnabled: boolean,
): number {
  if (!animationsEnabled) return 0;
  const normalized = normalizePageAnimationSpeed(speed);
  if (normalized === 0) return 0;
  return baseSeconds / (ANIMATION_SPEED_BASE * normalized);
}
