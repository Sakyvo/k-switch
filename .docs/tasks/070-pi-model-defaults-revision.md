# 070-pi-model-defaults-revision.md

Status: done

## Parent

`001-pi-ui-converge-and-usage-removal-anchor.md`

## What to build

修订 Pi 模型初值（术语已同步至 CONTEXT.md 与 PRD）：新增模型的 `maxTokens` 从 131072 改为 65536；`input` 默认含 `image`，但命中 **Pi 读图否认名单** 的模型默认不含——名单为 `deepseek-v4-flash`、`glm-5.2`、`glm-5.3`、`minimax-m2.7`、`minimax-m3`，按模型 ID 大小写不敏感精确匹配（不做子串/前缀匹配）。名单集中在单一常量；拉取预选与手动输入两条新增路径共用同一个初值构造点。`contextWindow` 维持 1048576 且不设模型级例外；`reasoning` true + 五档恒等 `thinkingLevelMap`、`cost`/`compat` 不臆造不变。只影响此后新增的模型，已保存在磁盘上的模型数据一律不回填不迁移。

## Acceptance criteria

- [ ] 任一新增模型初值 `maxTokens` = 65536、`contextWindow` = 1048576
- [ ] 名单内五个 ID（含大小写变体）初值 `input` 不含 `image`；名单外任意 ID 初值 `input` 含 `image`
- [ ] 拉取预选与手动添加产出同一份初值构造结果；名单位于单一常量文件
- [ ] 已保存的磁盘数据完整不动（测试断言读取不回改）
- [ ] vitest 与 Rust 文档层测试按上覆盖；构建级 gate 全绿（见锚卡）

## Blocked by

None - can start immediately
