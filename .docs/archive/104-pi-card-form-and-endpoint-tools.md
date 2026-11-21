# 104-pi-card-form-and-endpoint-tools.md

Status: done

## Parent

`.docs/tasks/010-window-settings-pi-contract-anchor.md`

## What to build

统一 pi 供应商交互：卡片展示 URL 时去除末尾 `/v1`，表单移除顶部图标并将标识显示为供应商名称；请求头标题右侧提供带间距的“添加”按钮；供应商名称字段整行。把 Claude/Codex 的管理与测速候选处理复用到 pi，打开时当前 pi baseUrl 位于第一条候选并去重，其余候选维持原逻辑。

## Acceptance criteria

- [x] pi 卡片只格式化展示 URL，保存值/请求值/models.json 保持完整
- [x] pi 表单无顶部大图标，字段名为供应商名称且整行
- [x] 请求头按钮文案为“添加”、与标题同行且行为不变
- [x] pi 管理与测速默认第一候选为当前 baseUrl，空 baseUrl 时沿用原候选
- [x] pi 端点候选与 Claude/Codex 相同规则去重
- [x] zh/en/ja 文案与表单/卡片/测速测试覆盖

## Blocked by

None - can start immediately
