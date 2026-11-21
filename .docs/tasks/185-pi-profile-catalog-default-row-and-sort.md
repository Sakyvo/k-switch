Status: done

## Parent

`.docs/tasks/184-pi-profile-default-row-and-alphabetical-order-anchor.md`

## What to build

把「pi 模型默认填入表」的数据与 Rust 解析一起改到位：首行新增 `通用设置`（兜底值），其余行按 keyword 升序重排，新增 GPT-6.2 两个变体与 MiniMax M3.1 Flash，并把“只收有差异条目”的收录规则从文件、解析器注释和测试里撤掉。解析器测试从“每条必须有差异”改为“默认行 + 排序 + 计数 + 新条目取值”。

## Acceptance criteria

- [x] md 首行为 `通用设置`，值为 `1048576 / 131072 / - / -`；其余 29 行按 keyword ASCII 升序排列。
- [x] 新增 `gpt-6.2-astra`、`gpt-6.2-sol`（`1048576 / 128000 / - / -`）与 `minimax-m3.1-flash`（`- / 524288 / - / -`）。
- [x] 收录规则段落改写：说明通用设置行、废除“必须与兜底有差异”、说明字母序；数据出处补上 GPT-6.2（2026-11-17）与 MiniMax M3.1 Flash（2026-10-19）的来源。
- [x] `pi_models.rs` 的目录注释同步；原差异断言删除，改断言：目录共 30 条、首行是通用设置且数值等于兜底常量、其余关键词升序。
- [x] `pi_new_model_defaults` 覆盖新条目：gpt-6.2 → 1M 上下文 / 128000 输出 / 恒等思考 / 允许读图；minimax-m3.1-flash → 上下文回落兜底 / 524288 输出；未命中模型仍回落兜底。
- [x] `cargo fmt --check`、`cargo clippy --features test-hooks -- -D warnings`、`cargo test --features test-hooks` 全绿。

## 验证记录（2026-11-19）

- `cargo fmt --check`：通过。
- `cargo clippy --features test-hooks -- -D warnings`（项目声明命令，默认目标）：通过；`cargo clippy -- -D warnings` 亦通过。
- `cargo test --features test-hooks`：全绿（库测试 1252 + 全部集成目标，退出码 0）。
- 过程记录：直接运行时有 1 条环境相关失败（`services::model_fetch::tests::without_custom_headers_behaviour_is_unchanged` 断言无自定义头时不带 user-agent，而本机系统代理 `127.0.0.1:2080` 会给请求注入 UA）；给测试进程加 `NO_PROXY=127.0.0.1,localhost` 隔离后即通过，确认与代码无关。集成目标先前因页面文件上限（`os error 1455`）无法链接，同一次隔离环境下已全部构建并运行通过。
- `cargo clippy --all-targets` 报出的 10 条测试代码 lint（tray.rs / database/backup.rs / pi_models.rs 既有行 / proxy/response_processor.rs / session_manager / settings.rs）为项目既有基线，不在本卡范围内。

## Blocked by

- None - can start immediately