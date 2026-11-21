Status: open

## Parent

`.docs/tasks/005-october-maintenance-anchor.md`

## 说明

数据目录卫生：把 `K:\K Switch\data\` 里的 `cc-switch-lite.db`、`\.cc-switch\` 与后续可能再出现的 `cc-switch-lite.db` 重新归约到 K Switch 的备份口径，同时给同代码面上的旧名兼容兜底。

## What to build

- **启动迁移兜底**：仅当现有 `k-switch.db` 缺席而 `cc-switch-lite.db` 存在时，重命名后者为 `k-switch.db`（兼容还在用旧库名的安装）。
- **并存或不采纳时**：旧件挪进 `data\backups\` —— `backups\cc-switch-lite-legacy-<时间戳>.db`；`.cc-switch\` 整个子树改为 `backups\.cc-switch-legacy-<时间戳>\`。**备份从此不被任何代码读取**。
- 启动者可手动清理备份。迁移失败不阻断启动（写日志）。
- 与已有的「~/.cc-switch-lite → ~/.k-switch」「home → 程序旁 data」迁移链不冲突，只做最后一环（程序旁 data 里是存量旧名文件）。

## Acceptance criteria

- [ ] 启动后发现 `k-switch.db` 不在、`cc-switch-lite.db` 在：改名接管，随后正常初始化。
- [ ] 两者并存：旧的挪到 `data\backups\cc-switch-lite-legacy-*.db`，`k-switch.db` 不动；`\.cc-switch\` 也归档进 `backups\.cc-switch-legacy-*\` 。
- [ ] 迁移后用代码读取路径仍为 `k-switch.db`，不改 schema。
- [ ] 转储/导入/导出本地备份不受影响。
- [ ] 后端 fmt/clippy/测试全绿。

## Blocked by

- 无
