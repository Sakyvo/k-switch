# 105-provider-form-unification-and-settings-prune.md

Status: done

## Parent

`.docs/tasks/010-window-settings-pi-contract-anchor.md`

## What to build

将 Claude/Codex/pi 供应商名称字段统一为整行；删除 Claude/Codex 备注字段及其类型、校验、保存、展示和旧键写回链路；删除 Claude Code 插件应用、初次安装确认、首选终端三个用户设置入口与持久化写回；删除新供应商通用配置设置区域与覆盖选择，让新增供应商始终关联 default 通用配置档案；移除通用设置三处灰色说明。

## Acceptance criteria

- [x] Claude/Codex/pi 供应商名称各占整行
- [x] Claude/Codex 表单和卡片不再显示/保存 notes，旧 notes 读取后不再写回
- [x] 三个待拔除设置项无 UI、状态、默认值、持久化写回和三语资源残留
- [x] 新增供应商始终写入 default 通用配置档案，设置不提供覆盖选择
- [x] 界面语言、外观主题、主页面显示灰色说明删除但设置保留
- [x] vitest/typecheck 覆盖删项和 default 强制写入

## Blocked by

None - can start immediately
