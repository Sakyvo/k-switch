# 056-pi-provider-ordering-save.md

Status: review

## Parent

`.docs/prd/2026-09-07-pi-provider-management.md`（决议见 `.docs/adr/0008-pi-models-json-disk-truth.md`）

## What to build

供应商列表的拖拽排序与「保存顺序」落盘——pi 页的第一个写路径：

1. 卡片列表支持拖拽手柄拖动改变暂存顺序；拖动本身不写盘。
2. 顺序被改动后出现「保存顺序」操作条（含未保存标记）；点击保存后按暂存顺序重排并写回 `providers` 键序（原子、保序、未知字段透传）。
3. 外部修改触发磁盘取代时，未保存的暂存顺序被磁盘版本取代（无残留的"幽灵顺序"）。
4. 保存成功后清除脏标记；可撤销提示条（toast 级别即可）。
5. 三语文案。

## Acceptance criteria

- [x] 拖动后界面出现未保存标记 + 「保存顺序」操作条；点击保存后磁盘键序与视觉顺序一致（dnd-kit 手柄拖拽；`pi_reorder_providers` 命令 + `reorder_save_delete_flow_round_trips_disk` 集成测试断言落盘键序）。
- [x] 仅拖动未保存时文件零写入（暂存仅存在于前端状态；保存才调用命令）。
- [x] 磁盘被外部修改时，未保存的暂存顺序被磁盘版本取代且提示条出现（watch 回调 setStagedOrder(null)；PiPage.test 第 4 用例）。
- [x] 保存成功后键序往返正确；未知字段依旧原样（pi_models 单测 round-trip 覆盖）。
- [x] i18n 三语存在；键盘可及性：dnd-kit KeyboardSensor + 可聚焦手柄按钮。
- [x] 后端 `cargo fmt --check`、`cargo clippy --features test-hooks -- -D warnings`、`cargo test --features test-hooks` 全绿（31 套件含 3 个新命令集成测试）；前端 `tsc --noEmit`、`prettier --check`、`vitest run` 全绿（418）。
- [x] 重建 NSIS 并刷新 `.target` 交付（与 055/057 合并验收列车），`delivery.json` 指纹更新，验收包追加 056 条目。

## Blocked by

- `055-pi-page-shell-readonly-watch-repair.md`
