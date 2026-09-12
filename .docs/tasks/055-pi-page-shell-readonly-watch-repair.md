# 055-pi-page-shell-readonly-watch-repair.md

Status: review

## Parent

`.docs/prd/2026-09-07-pi-provider-management.md`（决议见 `.docs/adr/0008-pi-models-json-disk-truth.md`）

## What to build

pi 应用入口与只读数据面——先让用户"看见真相"：

1. **入口**：把 pi 官方 logo vendor 进品牌图标组件（MIT 源）；应用切换器出现第 8 个 logo tab；可见性设置增加 pi。
2. **只读命令**：Tauri 只读命令返回母配置文档 DTO（供应商列表按文件键序、供应商级字段原样、模型数组原样、内置继承型标记、文件状态）与损坏时的原始文本 + 错误定位。
3. **pi 页列表**：按磁盘键序渲染供应商卡片；无启用开关、无"当前"标记；内置继承型带徽章。
4. **文件监听 + 磁盘取代**：复用全局提示词文件的 watch/unwatch 机制监听母配置文件；外部修改→以磁盘版本实时取代页面内容（含未保存内容），并给出提示条。
5. **文件缺失/损坏**：缺失→空列表 + 引导说明；损坏→修复模式，仅给原始文本编辑器 + 错误定位 + 保存（合法前禁用列表与结构化操作）。
6. **三语文案**全量。
7. 不做任何编辑/排序 UI（那是后续切片）。

## Acceptance criteria

- [x] pi 出现在应用切换器并可在可见性设置中开关；logo 渲染正确（官方 π 标记 vendor 进 `src/icons/extracted/pi.svg`，currentColor 适配明暗主题；AppSwitcher/可见性设置/`apps.pi` 三语齐备）。
- [x] 页面展示顺序与真实 `~/.pi/agent/models.json` 键序一致；卡片字段与文件一致（`PiPage` 快照驱动；`tests/components/pi/PiPage.test.tsx` 断言键序与字段）。
- [x] 内置继承型条目（无 `models` 数组）正确显示徽章（单测断言徽章恰一）。
- [x] 外部修改 `models.json`（手改/编辑器）时，页面实时变为磁盘最新态并出现提示条；未保存的页面状态被取代（PiPage.test 第 4 用例：变更事件后新供应商出现、旧内容消失、提示条出现）。
- [x] 文件缺失 → 空列表视图；文件损坏 → 修复模式：仅原始文本编辑器，错误定位可见；修到合法前所有结构化操作不可点（添加按钮按 state!=="loaded" 禁用；PiPage.test 第 2/3 用例）。
- [x] 全程零 pi 相关数据库表/迁移；不读写 `auth.json` / 不写 `settings.json`（后端单测字节级断言）。
- [x] 后端 `cargo fmt --check`、`cargo clippy --features test-hooks -- -D warnings`、`cargo test --features test-hooks` 全绿（31 套件）；前端 `tsc --noEmit`、`prettier --check`、`vitest run` 全绿（83 文件 / 418 测试，含新增 PiPage 4 用例）。
- [x] 重建 NSIS 并刷新 `.target` 交付（与 056/057 合并验收列车一次构建），`delivery.json` 指纹更新，验收包追加 055 条目。

## Blocked by

- `054-pi-models-json-store-core.md`
