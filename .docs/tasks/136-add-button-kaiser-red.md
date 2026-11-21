Status: done

## Goal

把主页面右下/右上「+」浮动按钮由橙色改为 Kaiser 红。

## Context

`src/App.tsx` 中 `bg-orange-500 hover:bg-orange-600 dark:bg-orange-500 ... shadow-orange-500/30` 的圆形浮动按钮是橙色的最后残留之一。

## Requirements

- 改 `bg-kaiser-500` / `hover:bg-kaiser-600` 与对应阴影色，保留圆形尺寸与阴影结构。
- 暗色主题下同为 Kaiser 红。

## Acceptance

- 主页面「+」按钮渲染为 Kaiser 红，与批次 013 品牌色一致；无橙色残留。
