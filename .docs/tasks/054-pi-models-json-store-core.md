# 054-pi-models-json-store-core.md

Status: review

## Parent

`.docs/prd/2026-09-07-pi-provider-management.md`（决议见 `.docs/adr/0008-pi-models-json-disk-truth.md`）

## What to build

建立 Pi 供应商母配置（`~/.pi/agent/models.json`）的唯一读写文档层（Rust 新模块，路径可注入，不注册 Tauri 命令）。这是后续全部 pi 切片的地基。

语义全集：

1. **保序读写**：服务商对象键序、模型数组序加载后原样写回；写入经既有原子写文件工具完成。
2. **未知字段透传**：文档中本层不认识的字段/结构读改写全程原样保留（serde 保留 + 显式回写），包括服务商级与模型级。
3. **文件状态三分类**：`缺失`（按空服务商集处理，并允许后续首次保存创建 `{"providers":{}}` 骨架）/ `合法` / `损坏`（附带 JSON 解析错误定位信息：行列位）。
4. **供应商操作**：新增（追加到 `providers` 末尾）、编辑、重命名（键级改名，保持原排序位置；附带对 `~/.pi/agent/settings.json` 的**只读**检测——命中 `defaultProvider` 时返回警告标记，绝不写该文件）、删除、重排。
5. **模型操作**：在指定供应商内新增、编辑、删除、重排模型。
6. **内置继承型识别**：无 `models` 数组的供应商条目标记为内置继承，结构化模型编辑禁用，仅 JSON 兜底。
7. **Pi 模型初值**：新增模型时的初值构造函数——`input: ["text","image"]`、`contextWindow: 1048576`、`maxTokens: 131072`、`reasoning: true`、五档（low/medium/high/xhigh/max）恒等 `thinkingLevelMap`；`cost` 与 `compat` 不臆造。
8. **不碰**：pi 的 `auth.json`、`settings.json` 写入、`models-store.json`。本层不做任何网络行为。

## Acceptance criteria

- [x] 临时目录驱动的单测覆盖：保序往返（键序与数组序不变）、未知字段逐值保留（顶层/供应商级/模型级三处断言）。
- [x] 状态三分类：缺失 / 合法 / 损坏（含错误定位行/列，且顶层非对象按损坏处理）。
- [x] 供应商操作语义测试：新增末尾追加、重命名保持位置且 defaultProvider 命中时返回警告标记、删除、重排（集合不一致拒绝）。
- [x] 模型操作语义测试：新增（初值形态断言：含 image、1048576、131072、reasoning true、五档恒等映射；重复 id 拒绝）、编辑（id 不可变）、删除、重排。
- [x] 内置继承型条目的识别测试，且对其的结构化模型操作被拒绝（仅 JSON 兜底路径）。
- [x] 写入语义测试：不写 `settings.json`/`auth.json`/`models-store.json`（字节级断言）；原子写不产生中途可见损坏态（temp+rename 既有工具）。
- [x] 模块全部 API 路径注入（测试不碰真实 `~/.pi`）。
- [x] 后端 `cargo fmt --check`、`cargo clippy --features test-hooks -- -D warnings`、`cargo test --features test-hooks` 全绿（31 套件，含新增 11 个 pi_models 单测）；前端 `tsc --noEmit`、`prettier --check`、`vitest run`（414/414）全绿。
- [x] 交付刷新：**豁免**——本切片为纯内部模块，未接线任何 Tauri 命令/UI，无交付面变化（delivery.md：test-only/internal 变更豁免）；055 接线后随其交付。

## Implementation notes（实施记录）

- 模块：`pi_models`（lib.rs 注册 `pub mod`）。文档以 `serde_json::Map`（preserve_order）承载，`providers` 键之外的一切原样透传。
- 语义决策：内置继承型（无 `models` 数组）的供应商**拒绝**结构化模型操作（`provider_models_mut` 不再自动补数组）——与 PRD「仅 JSON 兜底」一致；普通供应商缺 `models` 键即视为内置继承型。
- 语义决策：`PiModelsDocument::default()` 即 `{"providers":{}}` 骨架，首次保存直接落盘。
- 重命名实现为"重建保序映射"，键保持原位；`defaultProvider` 检测由调用方传入布尔（模块提供只读 `read_pi_default_provider`）。
- 编辑模型不允许改 id（id 是身份；改名走删除+新增），与前端表单约束一致。

## Blocked by

- `053-k-switch-version-reset-and-repo-closeout.md`
