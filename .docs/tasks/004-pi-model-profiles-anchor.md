Status: anchor

## Problem

K Switch 用户为 pi 供应商添加模型（手动添加或从远端拉取模型列表）时，所有模型都拿同一份兜底初值（1M 上下文 / 131072 输出 / 五档恒等思考映射 / 允许读图）。但 pi 对 `thinkingLevelMap` 中缺失的档位是**原样透传**给上游的（已在 pi dist 源码核实）：low/high/max-only 模型（kimi-k3、glm-5.3、deepseek-v4 等）拿恒等映射会把 `medium`/`xhigh` 原文发给上游 → 400。grok 系（512K 上下文）、gpt 系（实用 272K）拿 1M 也是错的。用户添加每个模型后都要手动改正参数。

## Decisions

收敛于 2026-09-29 grill 会话：

- **Pi 模型画像目录**：内置人工精选差量表，`src-tauri/pi-model-profiles.md` 是唯一事实源（`include_str!` 编译期嵌入 + 解析器单元测试）。只收 2026 年起发布、且与兜底初值有差异的模型。反转旧的「不做能力目录预填」裁决，机制与理由记于 `.docs/adr/0012-pi-model-profile-catalog.md`；词条见 CONTEXT.md「Pi 模型初值」「Pi 模型画像目录」。
- **匹配语义**：大小写不敏感子串包含；多个关键词命中时取输入串中**位置最靠前**者，同位取**更长**者；目录按更长关键词在前声明（`glm-5.3-flash` 排在 `glm-5.3` 之前）。
- **兜底不变**：contextWindow 1048576、maxTokens 131072、`reasoning` true + 五档恒等映射（off/minimal 不映射）、允许读图；`cost` 与 `compat` 不臆造。
- **token 数值一律 1024 倍数**：models.dev 的十进制值全部归一（如 gpt "272k"→278528、grok 500000→512×1024=524288、gpt 官方 128000 输出→131072 归入默认而消失）。
- **读图否认并入目录**：删除 `PI_NO_IMAGE_MODEL_IDS` 精确匹配常量；`deepseek-v4-flash`、`minimax-m3` 解除禁图（models.dev 实测支持），`deepseek-v4-pro` 新增禁图；`glm-5.2/5.3`、`minimax-m2.7` 维持纯文本。
- **glm-5.2 思考映射**：z.ai 官方文档确认其接受全七档且 `none`/`minimal` 跳过思考；目录记 `low→none, medium→high, high→high, xhigh→max, max→max`。
- **↻ 重置默认**改为回到该模型的**画像值**（非全局兜底）；预填无 UI 提示（静默），不新增三语文案。
- 目录内容终版见任务 082 的 What to build。

## Out of scope

- 不从 models.dev 或任何在线目录运行时拉取；目录只随 K Switch 版本人工维护。
- 不收 2026 年前发布的模型（gpt-5.1/5.2、grok-4.3 等），它们直接回落兜底。
- 不改变 pi 本体的行为；目录只影响 K Switch 写入 models.json 的初值。
- 不新增界面可见文案、不做预填提示。
- 不动其他 Harness 的模型管理。

## Testing strategy

- 接缝是 Rust 侧的 `pi_new_model_defaults`：解析器完整性测试（md 解析后条目数/字段完备）、匹配语义测试（位置优先、同位更长优先、大小写不敏感、未命中回落）、兜底保持测试、`xglm-5.2` 命中 glm-5.2 的**反转用例**（替换旧精确匹配用例）、新旧 denylist 行为对照（deepseek-v4-flash 解除、deepseek-v4-pro 加入）。
- 前端重置按钮改成回到画像值：前端单测覆盖命中/未命中两条路径。
- 好测试 = 直接断言写入 models.json 的最终字段值，不测中间结构。API key 等敏感信息不进测试与日志。
