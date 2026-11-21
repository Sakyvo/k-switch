Status: review

## Parent

`.docs/tasks/018-pi-header-templates-anchor.md`

## What to build

在同一 release 候选中串联内置填入、自定义复用、未保存请求测试/拉取和供应商落盘，核验各切片集成后仍满足契约，交付一份合并人工验收包。本卡是可分发产品的完整验收路径，不替代前面切片随实现应完成的行为测试、三语文案或 release 刷新。

## Acceptance criteria

- [ ] 完整走通内置模板→替换确认/取消→修改→测试与拉取→供应商保存→重开，以及自定义模板创建/粘贴→独立保存→另一供应商应用；对应持久化与实际出站请求都有后台证据。
- [ ] 确认模板改名/删除/内置升级不追溯供应商，取消供应商编辑不撤销已明确保存的模板；外部母配置修改继续取代草稿，未知字段、模型级头、compat 和其他供应商不受损。
- [ ] 重复/非法头、禁止字段、命令/动态引用、模板或供应商写失败均有明确且不泄密的反馈；配置损坏不被当成空配置覆盖。
- [ ] Codex 精确保持契约五项；Claude Code 精确保持契约六项与待目标站验证的说明，不自行联网升级模板，不改变协议或认证配置。
- [ ] 中/英/日资源键与插值完整；主语言操作链有行为证据，菜单位置、键盘访问、文本溢出/布局与确认对话框的纯前台部分合并人工验收，不为翻译存在而重复全部运行流程。
- [ ] 运行 AGENTS.md 规定的前/后端检查，区分本次回归与既有基线；本批真实失败必须修复，不以 skipped-manual 掩盖类型、构建或稳定行为失败。
- [ ] 按 `.docs/spec/build-output.md` 的正式 release/package 入口构建并原子刷新 app、installer 和 delivery 来源凭证；构建失败不覆盖已有交付，不生成 debug 验收应用，不提交源码或 dev 目录。
- [ ] 产出唯一合并人工验收清单：版本/主入口哈希、时间与启动方式、按顺序的操作和预期、passed/skipped-manual/unverified-environment/failed 分类、已知限制与失败应重开的卡片；保留同一交付列车仍适用的旧验收项。
- [ ] Claude 目标中转站实际接受性保持待用户验证，不把模拟请求捕获记为实站通过；不自动读真实凭据发请求、不抢占桌面。若只剩人工验收则相关卡保持 review，用户确认后才 done 和归档。

## Blocked by

- `177-pi-builtin-header-template-apply.md`
- `178-pi-custom-header-template-library.md`
- `179-pi-request-headers-test-and-fetch.md`
