Status: anchor

## Problem

pi 供应商「模型配置」中，行内输入框每敲一个字符即失焦，无法连续输入。根因是 `PiModelsEditor` 把可编辑的模型 `id` 同时用作 React key 与 dnd-kit sortable id：`onPatch({id})` 更新数组后 key 变化，整行组件被卸载重挂，光标丢失。

## Decisions

- 为每个模型行引入稳定的内部 `rowKey`（uuid，添加/载入时分配一次）；React key 与 `useSortable` id 全部改用 `rowKey`，可编辑 `id` 退化为纯数据字段。
- 测试中状态改用 `rowKey` 匹配；发起测试时对当时的模型 id 取快照用于请求。
- 拖拽排序、删除、添加、批量添加行为不变。

## Rectifier 结论（记录，不改代码）

「整流器」是代理层的 API 兼容性自动修复系统（活功能，非历史遗留）：请求经本机代理时自动修复供应商不兼容内容（如 Anthropic 类型供应商 thinking 签名不兼容时自动移除相关块并对同一供应商重试一次），含请求/响应整流与总开关。证据：`proxy/handler_context.rs` 每请求加载配置、`forwarder.rs` 接 thinking signature/budget 整流、`copilot_optimizer.rs` 引用、DB 持久化 + 设置面板。保留不动；不需要时用面板总开关关闭。

## Out of scope

- 不删除或改动整流器任何代码与配置。
- 不改拖拽/删除/添加的交互语义。
- 不动 pi 供应商其他表单逻辑。

## Testing strategy

- RED：行为测试锁定「连续输入不失焦」（模拟逐字符输入）与测试状态身份。
- 前端门禁：tsc、Prettier、Vitest；本批不触碰 Rust。
- 收尾按常驻法则重建 NSIS 安装包并原子刷新 delivery。
