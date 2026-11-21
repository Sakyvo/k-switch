# 075-pi-session-browsing.md

Status: done

## Parent

`002-pi-polish-and-sessions-anchor.md`

## What to build

移植上游的 pi 会话管理到 K Switch，替代当前 pi 模式下的 Sessions 占位:

- **后端** `session_manager/providers/pi.rs`：扫描 pi 的用户会话目录 `~/.pi/agent/sessions/<项目目录别名>/*.jsonl`，只读不创建目录、不写 pi 的其它文件（ADR 0008);元数据解析：会话 ID、文件路径、时间起止、消息条数、首条用户消息摘要；多文件按修改时间倒序排。
- **前端** `SessionManagerPage` 增加 pi 分支：列表 + 详情（消息序列按角色分样式）、删除（二次确认对话框， 删除即物理移除磁盘文件并有明确提示）、详情页顶「恢复命令」chip:点击把 `pi --session '<jsonl 绝对路径>'` 复制进剪贴板 + toast；不执行它。
- **三语文案**:pi 会话相关键（空列表提示 / 删除确认 / 复制成功 / 恢复命令标题）中、英、日三语齐备。
- **深度链接**：无任何变化。
- **文档**:`PRD 2026-09-07-pi-provider-management` 的 Out of Scope 删去「会话浏览」,pi 会话浏览迁移进 user story 列表；CONTEXT.md 增「Pi 会话浏览」术语。

## Acceptance criteria

- [ ] 后端扫描用临时目录 fixture 断言：缺席路径返回空列表而不创建、多供应商目录聚合、乱序消息解析、损坏 JSONL 不炸（跳过该行/该文件）且不产生写副作用
- [ ] 前端 pi 列表/详情/删除/复制命令单击各路径 vitest 覆盖；剪贴板 writeText 断言拿到绝对路径的命令串
- [ ] PRD/CONTEXT 已记者更新，075 所挂钩的 ADR 与工作锚卡一致
- [ ] 门户全绿

## Blocked by

None - can start immediately
