import { useEffect } from "react";
import { MotionGlobalConfig } from "framer-motion";
import type { Settings } from "@/types";

/**
 * 124/137:页面切换动画全局门控。
 *
 * `pageAnimations === false` 时做两件事:
 * 1. 在根节点注入类,配合 index.css 的 `.animations-off` 抑制规则,让 CSS
 *    动画/过渡(对话框、下拉、列表入场、头部 duration 过渡)立即呈现;
 * 2. 设置 `MotionGlobalConfig.skipAnimations = true`,盖住 Framer Motion
 *    驱动的 JS 动画(FullScreenPanel 淡入、页面切换、toast)——CSS 规则压不住它们。
 *
 * 例外(index.css 规则中显式排除):
 * - `transition-colors` 色彩淡入(hover 反馈)不受影响;
 * - `animate-spin` / `animate-pulse` 加载指示永远播放。
 *
 * 开关默认启用;任何未知状态(true/undefined)都不注入。
 */
export function usePageAnimationsGate(settings?: Settings) {
  const enabled = settings?.pageAnimations !== false;

  useEffect(() => {
    const root = document.documentElement;
    if (!enabled) {
      root.classList.add("animations-off");
      MotionGlobalConfig.skipAnimations = true;
    } else {
      root.classList.remove("animations-off");
      MotionGlobalConfig.skipAnimations = false;
    }
    return () => {
      root.classList.remove("animations-off");
      MotionGlobalConfig.skipAnimations = false;
    };
  }, [enabled]);
}
