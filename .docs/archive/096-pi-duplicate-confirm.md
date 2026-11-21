Status: done

## Parent

006-drag-feel-and-model-picker-anchor.md

## What to build

pi 供应商卡「复制」与 Claude/Codex 行为一致:点击先弹 `ConfirmDialog`(标题「复制」,信息「确定复制供应商「X」吗?副本将以「copy」结尾另存为新供应商。」,取消/确认,确认按钮为主按钮)。

确认谓词不变:**直接复制写盘**(键名取 `X copy`,冲突自动补 `copy 2` 等),接着刷新列表并 toast 成功,**不打开表单**。080 的「复制=新增追加到末尾」语义保持。

`openDuplicate` 语义改写:不再直接开表单;只在确认后才调用 add Provider;组件级断言带 mock。

## Acceptance criteria

- [ ] 点复制按钮先看到 `ConfirmDialog`,取消后列表与磁盘不变。
- [ ] 确认后以 `X copy` 作为新键调用保存、成功后 toast、`models.json` 多个条目。
- [ ] 键冲突(已有 `X copy`)→ 自动升级到 `X copy 2`(有组件级断言)。
- [ ] 092 的 Claude/Codex 复制确认测试不回归。
- [ ] 三语同步 `provider.confirmDuplicate` 文案(091 已加,如果文案表述不同按 pi 场景微调但保持「copy」)。

## Blocked by

None - can start immediately