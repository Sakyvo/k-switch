Status: done

## Parent

`.docs/tasks/013-provider-form-and-brand-polish-anchor.md`

## What to build

修复 Claude/Codex 配置子页的 dirty 基准：进入后只读关闭不得弹“未保存”，实际编辑后关闭必须弹确认。比较使用规范化的磁盘源文本，消除异步 hydration、行尾与 JSON/TOML 格式噪声；有效配置只读子页不触发脏检。

## Acceptance criteria

- [x] Claude/Codex 进入供应商配置、通用配置子页后不改内容即可关闭且不弹确认。
- [x] 编辑路由或档案内容后关闭会弹确认，继续编辑/放弃行为正确。
- [x] CRLF/LF 与等价序列化不会造成误报，实际语义变化会被识别。
- [x] 新建无磁盘基准时使用进入时快照，规范化逻辑有单元/组件测试。

## Blocked by

- `130-provider-config-entry-deduplication.md`
