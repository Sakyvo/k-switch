Status: done

## Parent

005-portable-data-and-ui-unification-anchor.md

## What to build

把 pi 的全局提示词页从占位实现为磁盘真相编辑器,管理 `~/.pi/agent/` 下的三个真实文件:`AGENTS.md`、`SYSTEM.md`、`APPEND_SYSTEM.md`(后者为拼接到原生提示之后的追加内容)。复用既有 `global_prompts` 机制(layered/全局提示词文件)与 `PromptPanel` 的磁盘真相语义:读、写、监听、外部修改替换未保存草稿、符号链接保留、缺失时以「无」呈现并提示创建。

禁止:为单个提示词维护多份档案、启用开关、凭空生成内容或产生额外的明文中间文件。

## Acceptance criteria

- [ ] pi 全局提示词页对三个文件各提供一个编辑器,分别对应 `~/.pi/agent/AGENTS.md`、`SYSTEM.md`、`APPEND_SYSTEM.md`。
- [ ] 文件存在时显示其精确 UTF-8 内容;不存在时显示「无」并提示创建,不臆造内容。
- [ ] 显式保存可创建缺失文件并保留首尾空白;不产生多余文件。
- [ ] 外部修改或删除时打开的编辑器实时刷新,磁盘版本取代未保存草稿。
- [ ] 读写遵循符号链接目标而不替换链接(含重定向后),损坏链接以仅含路径的错误拒绝保存。
- [ ] 真实文件系统测试覆盖上述各点;三语文案同步。

## Blocked by

None - can start immediately
