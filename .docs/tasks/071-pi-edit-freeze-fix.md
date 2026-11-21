# 071-pi-edit-freeze-fix.md

Status: review

### 调查记录

假死（点击编辑按钮后全窗无响应）两条后台复现通道均未重现：

1. jsdom：新增 `tests/components/pi/PiEditFreeze.test.tsx`（真数据型快照、点编辑 → 表单挂载、`#pi-key` 焦点与键入查询交互均正常）。
2. playwright headless Chromium + vite dev：联合用户本身 `~/.pi/agent/models.json`（14 个供应商）驱动 - 另加带降仿 Tauri 桥 - 同样无冻结。

当前无法证明存在可成分的实现缺陷。若能在被接受机器上重现，请开启 devtools 的 console / performance 快照，把信息贴回。

本卡挂 `review`，待真机复现报告。

## Parent

`002-pi-polish-and-sessions-anchor.md`

## What to build

修复 pi 页「点击编辑供应商导致整窗假死」的验收回归：点击 pi 卡片的铅笔按钮 → 全屏表单出现且可交互。症状：应用不弹「未响应」，但所有控件不响应鼠标/键盘；系统托盘退出重开恢复。

方法：先写一个 jsdom 集成测试复现（PiPage 点编辑 → 供应商表单输入框可输入）；若 jsdom 不可复现，按排查清的同时开放真机验证清单，作为人工 review 部分。修复前必须先确认是前端死循环 / WebView 资源问题 / dnd/Portal 组合问题中的哪一态度。修复规则：最小面修，不重构。

## Acceptance criteria

- [ ] 存在一段测试，点击编辑后表单字段可用（在测试后段才有；允许 jsdom 中无法真复现——那样该用例用明示假状态迁出+给出人工步清单）
- [ ] 假死不再出现（在受试机器上人工验收之前，先静态诊断出可能圆点被源代码修复）
- [ ] 若根因确认并用代码解决，新测试或现有测试来回躁地验证它（例如轮询异步 clean 结束/hook 复用状态复归）
- [ ] 全门户测试 + lint 落后基线不衰减

## Blocked by

None - can start immediately
