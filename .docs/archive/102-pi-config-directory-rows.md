# 102-pi-config-directory-rows.md

Status: done

Batch: [[008-provider-surface-trim-and-prompt-dirty-anchor]]

## Slice goal

设置页新增 pi 配置目录入口（只读）：高级页 DirectorySettings 在 gemini 与 opencode 之间新增「pi 配置目录」行；关于页「本地路径」区同样新增。仅展示解析路径 + 打开目录，不提供覆盖/浏览/重置。

## Notes

- 路径来源：`models.json` 所在目录（程序相对数据目录内 pi 侧，ADR-0008/0011 语义不变）。
- 后端：新增返回 pi 配置目录解析路径的命令；「打开」复用现有打开目录通道（打开该目录的能力与文件所在目录打开能力核对现有实现后再落）。
- 前端：`DirectoryAppId` 目前 Exclude pi/“claude-desktop"，需拆分为可编辑组与只读展示组；pi 行只含 label + 解析路径 + 打开按钮。
- 三语文案：zh「pi 配置目录」/ en / ja。

## Test direction

vitest：高级页渲染顺序断言（gemini < pi < opencode）、关于页行存在与打开按钮触发正确路径；后端目录解析测试沿用 program-relative 夹具。

## Acceptance

- [x] 高级页 gemini 与 opencode 之间出现 pi 行，只读 + 可打开
- [x] 关于页本地路径区出现 pi 行
- [x] 无覆盖/浏览/重置控件（与可编辑组行为区分）
- [x] 门户全绿
