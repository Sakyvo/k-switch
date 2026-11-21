Status: done

## Parent

`.docs/tasks/192-pi-profile-catalog-remote-source-anchor.md`

## What to build

让生效目录从「编译期常量」变成「可热替换的本机目录」，并把对外命令改成结构化快照。做完这一片，即使还没有任何网络代码，程序也已经具备三层结构里的两层（种子 + 缓存）与切换能力。

- 目录装载顺序：数据目录下的 `pi-model-profiles.md` 存在且可解析 → 用它；否则用内置种子。
- 内存中的目录可被整体替换（拉取成功后立即生效，无需重启），`find_profile` 与 `pi_new_model_defaults` 的返回值语义不变。
- `get_pi_model_profiles_markdown` 就地改造为返回快照：`markdown`、`source`（`builtin` / `remote`）、`entryCount`、`lastFetchedAt`、`error`。
- 关于页子页改用快照渲染，表格行为与现在一致（首行分隔线、只读）。

## Acceptance criteria

- [x] 数据目录存在合法缓存时生效目录为缓存内容，删除缓存后立即回落到种子内容（`cache_wins_over_seed` / `missing_cache_falls_back_to_seed` / `find_profile_uses_the_effective_catalog`）。
- [x] 缓存文件损坏（缺 schema 头、token 非 1024 倍数、keyword 乱序）时不采用，回落到种子，且快照的 `error` 说明原因（`broken_cache_falls_back_to_seed_with_reason` + `malformed_rows_are_rejected`）。
- [x] 快照命令返回 `source` / `entryCount` / `lastFetchedAt` / `error` 四个字段，`entryCount` 等于实际生效条目数（`get_pi_model_profiles_snapshot`）。
- [x] 现有编译期测试全部保留且通过：种子仍断言首行通用设置、keyword 升序、条目数、厂商规格；新增断言种子含 `schema=1` 注释头（`seed_has_schema_header_and_valid_rows`）。
- [x] `pi_new_model_defaults` / `pi_model_profile_defaults` 的既有行为与测试不变（含大小写不敏感、位置优先、同位取更长）。
- [x] `cargo fmt --check`、`cargo clippy --features test-hooks -- -D warnings`、`cargo test --features test-hooks` 全绿；前端 `npx tsc --noEmit`、`npx prettier --check src tests`、`npx vitest run`（157 文件 / 858 测试）全绿。
## 验证记录（2026-11-20）

- 目录装载落在新模块 `src-tauri/src/pi_profile_catalog.rs`：`resolve()` 决定「缓存 → 种子」，`RwLock<CatalogState>` 支持热替换；`pi_models.rs` 只保留 `pi_new_model_defaults` / `pi_model_profile_defaults` 的消费逻辑。
- 后端库测试 1270 passed；前端 858 passed；release 交付指纹 `bfd8b885…` 已由 `scripts/verify.ps1` 核对为 current。

## Blocked by

- None - can start immediately
