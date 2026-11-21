# 064-remove-usage-stats-ui.md

Status: review

## Parent

`.docs/tasks/000-ui-align-and-usage-removal-anchor.md`。

## What to build

user 决策（Q8 c 删除、Q10 确认）：断掉 token 使用统计的全部可见入口：

- 设置页 `Usage` tab（设置项目录里 6 个 tab 变 5 个）；
- `SettingsPage` 里所有 `setSettingsDefaultTab("usage")` 跳转——对应调用点改为默认回退（如无则替换为 `general`）；
- 主页顶部工具栏统计图标按钮；
- `UsageDashboard` 及其子组件（图表/价格/日志请求等）从设置页连接移除；
- 所有 `usage.*` i18n 只删从此 tab 使用的部分，先 grep 确保不影响别处。

## Acceptance criteria

- [x] 设置页无 Usage tab；原 6 个 tab 变 5 个；
- [x] 主页无统计入口按钮；
- [x] 无任何路由/按钮能再切到 UsageDashboard；
- [x] i18n locale 文件中仅被 UsageDashboard 使用的键已删除或与保留功能无关（BYOK 查询脚本/模型测试目标不在此范围）；
- [x] 后端 `cargo fmt --check`、`cargo clippy --features test-hooks -- -D warnings`、`cargo test --features test-hooks` 全绿；前端 `tsc --noEmit`、`prettier --check`、`vitest run` 全绿（说明替代删除/断言移除）；现有「main 页基础渲染」测试需含表明无 Usage 入口的断言；
- [x] 重建 NSIS 并刷新 `.target` 交付（与 060-065 合并验收列车一次构建），`delivery.json` 指纹更新，验收包追加 064 条目。

## Blocked by

None - can start immediately.
