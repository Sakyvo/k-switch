# 108-pi-models-json-order-and-qwen-profile.md

Status: done

## Parent

`.docs/tasks/010-window-settings-pi-contract-anchor.md`

## What to build

将 models.json 保存规范化为既定供应商/模型字段顺序，保留未知字段、缺失字段和值与数组顺序；同步把 qwen3.8 画像上下文设为 262144，通用未命中仍为 1M。完整持久化契约见 `.docs/spec/pi-models-json.md`。

## Acceptance criteria

- [x] 供应商存在字段按 baseUrl、apiKey、api、compat、models 顺序保存
- [x] 模型存在字段按 id、name、input、reasoning、thinkingLevelMap、contextWindow、maxTokens 顺序保存
- [x] 未知供应商字段位于 compat 与 models 之间，未知模型字段位于 maxTokens 后
- [x] 缺失字段不被补写，未知字段/值/模型数组顺序不改变
- [x] 每次保存规范化所有供应商与模型对象，而不是只处理新增项
- [x] qwen3.8-27b、qwen3.8-flash-next 等命中 qwen3.8 画像的 contextWindow 为 262144，maxTokens 仍为 131072
- [x] 未命中模型仍使用 1M 通用 contextWindow
- [x] Rust 单元/集成测试覆盖键序、未知字段、缺失字段、qwen 画像

## Blocked by

None - can start immediately
