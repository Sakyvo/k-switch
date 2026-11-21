Status: done

## Parent

`.docs/tasks/013-provider-form-and-brand-polish-anchor.md`

## What to build

移除 Claude/Codex 供应商表单中重复的通用/供应商配置档案入口，保留档案系统与保存语义，统一从三条单列按钮进入配置子页。三条入口统一命名为“供应商配置 / 通用配置 / 有效配置”；Pi 不显示这组入口。

## Acceptance criteria

- [x] Claude 表单不再显示旧的通用配置档案重复入口。
- [x] Codex 表单不再显示旧的通用配置档案和供应商配置档案重复入口。
- [x] 三条入口均可进入对应子页，档案管理、数据与保存事务仍可用。
- [x] 三语入口文案统一，旧重复入口行为有回归测试。

## Blocked by

None - can start immediately
