Status: done

## Parent

`.docs/tasks/013-provider-form-and-brand-polish-anchor.md`

## What to build

将 Logo 白色区域调为米白 #EDE6D6 并重生成图标（已完成：`assets/branding/kaiserreich-1024.png` 重新着色，`tauri icon` 重生成 `src-tauri/icons/` 全套，icon.png 采样主色 (237,230,214)）。

剩余：供应商卡片选中态（含 OMO/OpenClaw/failover 判定）改红色渐变 + 红边框，hover 以 black 为主;拦截 ProviderActions 等独立 blue 涂装;保护 URL 蓝、destructive 红、kaiser 语义色不被误改;Claude/Codex 地址提示黑底白字。

## Acceptance criteria

- [x] ProviderCard 选中/持久高亮渐变从 blue/emerald 改为 kaiser 红;正常 hover 边框为黑色系。
- [x] ProviderActions 启用/普通蓝色按钮改黑色或红色,不破坏按钮可用性。
- [x] Claude/Codex 地址填写提示改为黑底白字。
- [x] URL/text-blue 链接类、destructive 红、emerald 状态指示等语义色未被本任务误改。
- [x] 相关测试更新并通过前端门。

## Blocked by

None - can start immediately
