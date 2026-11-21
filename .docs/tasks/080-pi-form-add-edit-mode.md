Status: done

## Parent

`.docs/tasks/003-pi-form-restore-anchor.md`

## What to build

修复「复制 / 新建 pi 供应商,保存时报 『供应商 X 不存在』」的 bug。

根因已查证:`PiProviderFormPanel` 依赖 `initial?.key` 来推断「编辑目标」——`openDuplicate` 把新键塞进了 `initial.key`,所以面板把新增误判成编辑,`originalKey != null` → Rust `update_provider(key)` / `rename_provider(old_key, _)` 都不找新键 → `update_provider/rename_provider` 报「不存在」。

修法:表单显式化「add vs edit」两种模式;`openAdd` 与 `openDuplicate` 都进 add 模式(追加、`originalKey == null`);仅 `openEdit` 走 edit(`originalKey = 既有键`)。复制/新建的保存路径走 `add_provider`(追加到 IndexMap 末尾)。

## Acceptance criteria

- [ ] 在 pi 页从 A 复制 → 设置好保存 → 列表末尾出现 `A copy`(或其他去重名),且不再报「不存在」错
- [ ] 新建 pi 供应商 → 保存后追加到末尾
- [ ] 编辑既有供应商 → 修改字段、保存,仍按原键更新(可同名不重命名/可改名触发重命名预警不变)
- [ ] `pi_save_provider` Rust 层未见行为变更(继续支持「同名不视为改名」与「改名后若 defaultProvider 匹配管线给出警告」)
- [ ] 新增 Rust 单元测试:通过 `save_provider` 路径向一个不存在的 key 调 `add_provider` 追加到末尾,不再有「不存在」路径
- [ ] `cargo test --manifest-path src-tauri/Cargo.toml --features test-hooks`、`npx tsc --noEmit`、`npx vitest run` 全绿

## Blocked by

None - can start immediately
