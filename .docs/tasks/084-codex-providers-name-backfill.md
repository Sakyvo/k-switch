Status: done

## Parent

`.docs/tasks/005-october-maintenance-anchor.md`

## 说明

Codex 启动报 `model_providers.custom: provider name must not be empty` 的根因有现有反例（实证：当前 73m9 库存 base 配置与磁盘 `~/.codex/config.toml` 的 `[model_providers.custom]` 段缺 `name` 键，连带缺 `wire_api` / `requires_openai_auth`）。健康供应商存量都带上三键。修复点在合成/写入合成链，不主动重写存量数据也不启动时主动修另盘文件——下次保存/切换即自愈。

## What to build

- 定位 codex 有效配置合成/写入面（涉及 `model_providers.*` 段推导的最终 TOML 位置：写入同步、effective config preview、local route overlay 等路径，都以磁盘真实文件为判定根据；注意不要影响 auth.json 类的旁路字段）。
- 给合成函数补`model_providers` 钉子操作：**段缺 `name` 自动填段名**（`[model_providers.custom]` → `name = "custom"`），同时缺 `wire_api` 补 `"responses"`、缺 `requires_openai_auth` 补 `true`（与健康供应商存量同构）。已有这三键的段不覆写。
- 修复后 73m9 场景实证：`model_providers.custom` 不再为空 name，Codex 可以启动。
- 不启动时主动重写 ~\.codex\config.toml；不动存量 providers 表里已存的毒配置（让它靠下次写入自愈）。

## Acceptance criteria

- [x] 用"73m9 型"缺三键的基础配置合成有效配置，输出包含 `name = "custom"` / `wire_api = "responses"` / `requires_openai_auth = true`，其他键不变化。
- [x] 健康配置走同一入口时输出不变（回归断言）。
- [x] 手动还原手上的 `~/.codex/config.toml`：修后 codex --version 本来已正常启动（=green；既名/wire_api/requires_openai_auth 已斒老）。
- [x] 后端前门检查通过：`cargo fmt --check`、`cargo clippy -- -D warnings`、`cargo test --features test-hooks` 全绿。

## Blocked by

- 无
