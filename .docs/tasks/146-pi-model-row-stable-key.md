Status: done

## Goal

修复 pi「模型配置」行内输入失焦：为模型行引入稳定 `rowKey`，使 id / 显示名可连续输入。

## Requirements

- 每行分配稳定 `rowKey`（uuid）：React key 与 `useSortable` id 改用 `rowKey`；可编辑 `id` 只是数据字段。
- 行内输入（id、显示名等）逐字符输入不失焦。
- 测试中状态按 `rowKey` 匹配；发起测试时对当时的模型 id 取快照发起请求。
- 拖拽排序、删除、添加、批量添加行为不变。
- 既有模型数据（models.json）不需要迁移——`rowKey` 是 UI 会话内身份，不持久化。

## Acceptance

- RED→GREEN：模拟连续输入的行为测试通过；拖拽/删除/添加回归测试全过。
- 全量 vitest、tsc、prettier 全绿。
