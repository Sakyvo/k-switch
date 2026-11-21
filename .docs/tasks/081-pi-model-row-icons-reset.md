Status: done

## Parent

`.docs/tasks/003-pi-form-restore-anchor.md`

## What to build

pi 模型行管理上的四件事,全部在 `PiModelsEditor` 内完成。

- **删除二次确认**:删除某个模型时,先弹一个 Dialog(复用供应商删除的那套样式/文案模板,Key 为用模型 ID);只弹不误删。
- **图标**:
  - 「编辑模型」当前用 `ChevronRight` 作展开入口 → 改为 `Pencil`;展开后收起状态仍用 `ChevronDown`(语义更清)。
  - 「测试模型」当前用 `Play` → 改为 `TestTube`(lucide 已有)。
- **重置模型设置按钮**:位置在模型展开的「扩展思考/图片输入/上下文/最大输出 Token 数/思考档位」板块的右上角(或模型行同区)。图标 `RefreshCw`(同工具栏「重载」)。语义 = **删除**以下三键:`contextWindow`、`maxTokens`、`thinkingLevelMap`,回落到 pi 自身的默认解析;**不写入字面默认值**。
- **添加模型时的默认 `maxTokens` 131072**(修订 070 的 65536):改 `pi_new_model_defaults`(Rust)+ 文档同步(CONTEXT.md / PRD 已改 131072)。`contextWindow` 继续 1048576、读图否认名单不变。
  - 注意:现有用「新增路径写入 65536」的 Rust 测试断言需随改;
  - 拉取模型 / 手动添加 都继承同一个默认。

## Acceptance criteria

- [ ] 删除模型 → 出现二次确认 Dialog,确认后才从列表移除
- [ ] 模型行的「编辑」按钮是铅笔;「测试」按钮是试管
- [ ] 展开区内有「重置模型设置」入口,点击后这三个键从 props 的模型对象中消失(`contextWindow`/`maxTokens`/`thinkingLevelMap` 都不在)
- [ ] 重置仅作用当前模型,不影响其他模型
- [ ] `pi_new_model_defaults` 的 `maxTokens` = 131072;`cargo test --manifest-path src-tauri/Cargo.toml --features test-hooks` 下相关测试断言已更新且全绿
- [ ] `npx tsc --noEmit`、`npx vitest run` 全绿

## Blocked by

- None - can start immediately(与 78/79/80 无关联文件冲突;PiModelsEditor.tsx 在本批次中仅由 081 修改)
