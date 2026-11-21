Status: open

## Parent

`.docs/tasks/151-session-readable-projection-anchor.md`

## What to build

补齐会话可读投影新增的中、英、日文案，并串联前端、后端与 Tauri 变更的测试和项目最小验收；确认交付输入变化后按 build-output 契约完成 release/package 交付刷新。

## Acceptance criteria

- [ ] 新增文案覆盖中、英、日三语且无遗漏 fallback。
- [ ] 前端 typecheck、format check、受影响 Vitest 测试通过。
- [ ] Rust fmt、clippy、受影响测试通过。
- [ ] 最小产品验收与交付目录刷新遵循 `.docs/spec/build-output.md`。
- [ ] 仅保留当前批次需要的输出，不在 `.target/` 外产生项目可控产物。

## Blocked by

- `153-session-readable-rendering.md`
- `154-session-folder-navigation.md`
