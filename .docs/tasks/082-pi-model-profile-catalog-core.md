Status: done

## Parent

`.docs/tasks/004-pi-model-profiles-anchor.md`

## What to build

`pi_new_model_defaults` 从「恒等兜底 + 精确匹配读图否认名单」改为「兜底 + Pi 模型画像目录预填」。新建 `src-tauri/pi-model-profiles.md` 作为目录唯一事实源（编译期 `include_str!` 嵌入，Rust 解析成条目表，解析器测试保证格式），`pi_new_model_defaults` 流程：解析表 → 按匹配语义找画像 → 覆盖兜底初值中目录列出的差异字段。删除 `PI_NO_IMAGE_MODEL_IDS` 相关常量与精确匹配分支，读图否认并入目录 input 字段。

匹配语义：大小写不敏感子串；多命中取输入串中出现**位置最靠前**者，同位取**更长**关键词；目录按更长关键词在前声明。token 值一律 1024 倍数。

目录终版内容（— 表示该列不记差异）：

| 关键词 | contextWindow | maxTokens | thinking 差量 | input |
|---|---|---|---|---|
| glm-5.3-flash | — | — | 三档池† | — |
| gpt-5.4-pro | 278528 | — | low→medium, max→xhigh | — |
| gpt-5.5-pro | 278528 | — | low→medium, max→xhigh | — |
| gpt-5.3 | 278528 | — | max→xhigh | — |
| gpt-5.4 | 278528 | — | max→xhigh | — |
| gpt-5.5 | 278528 | — | max→xhigh | — |
| gpt-5.6 | 278528 | —（恒等） | — | — |
| qwen3.8 | — | — | high→xhigh, max→xhigh | — |
| kimi-k3 | — | — | 三档池† | — |
| glm-5.3 | — | — | 三档池† | 纯文本 |
| glm-5.2 | — | — | low→none, medium→high, high→high, xhigh→max, max→max | 纯文本 |
| deepseek-v4.1-flash | — | 393216 | 三档池† | — |
| deepseek-v4-pro | — | 393216 | 三档池† | 纯文本 |
| deepseek-v4-flash | — | 393216 | 三档池† | — |
| minimax-m3 | — | 512000 | —（恒等） | — |
| grok-4.5 | 524288 | 524288 | xhigh→high, max→high | — |
| grok-4.6 | 524288 | 524288 | max→xhigh | — |
| grok-4.7 | 524288 | 524288 | max→xhigh | — |
| minimax-m2.7 | 204800 | — | —（恒等） | 纯文本 |

† 三档池 = `low→low, medium→low, high→high, xhigh→max, max→max`（off/minimal 不映射）。

## Acceptance criteria

- [x] `src-tauri/pi-model-profiles.md` 存在且为唯一事实源；编译期嵌入，解析器单元测试在格式损坏时失败。
- [x] `zai/glm-5.3` 预填 glm-5.3 画像（子串命中后段）；`kimi-k3-glm-5.3` 预填 kimi-k3 画像（位置靠前）；`glm-5.3-flash` 预填 flash 画像（同位更长优先）。
- [x] `xglm-5.2`（前缀污染）仍命中 glm-5.2 → 纯文本 + low→none 映射——取代旧 `PI_NO_IMAGE_MODEL_IDS` 精确匹配用例的反转断言。
- [x] `deepseek-v4-flash`、`minimax-m3` 命中画像后 `input` 含 image；`deepseek-v4-pro` 纯文本。
- [x] kimi-k3 / glm-5.3 / glm-5.3-flash / glm-5.2 / deepseek-v4.x 的 thinkingLevelMap 显式含 medium/xhigh 映射（非恒等）。
- [x] 未命中模型的兜底初值与改动前完全一致；2026 前发布的模型（gpt-5.1、grok-4.3 等）无目录条目。
- [x] 后端检查通过：`cargo fmt --check --manifest-path src-tauri/Cargo.toml && cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings && cargo test --manifest-path src-tauri/Cargo.toml`（另以 `--features test-hooks` 全量 1195 lib + 集成套件验证，0 failed）。

## Blocked by

None - can start immediately.
