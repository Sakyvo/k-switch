Status: done

## Parent

.docs/prd/2026-08-19-layered-editor-save-fidelity.md

## What to build

修复分层编辑器「端点 / 路由表保存后消失」的主切片:让 `ProviderForm` 的 `performSubmit` 保存时优先从编辑器 ref 读取当前拆分结构(路由文本 + 通用文本)合并产出待保存配置,ref 为空时回退到父级缓存值。这样"保存读到的内容"与"用户正在编辑的内容"一致,彻底消除陈旧缓存导致的路由表蒸发。

顶层路由字段(如 `model_provider`)无论写在哪个面板,归属仍由分层逻辑自动归位到路由区,不做字段写入拦截,不加常驻说明文字。首次打开未修改直接保存时,ref 为空回退缓存值即完整磁盘配置,存回无损。本切片同时承载 emit 失败瞬时提示的多语言文案落地。

后端分层合成 / 拆分语义本身正确,不在本切片改动范围;仅前端保存路径忠实读取编辑器内容。

## Acceptance criteria

- [x] 保存 Codex 服务商时,编辑器路由区中的 `[model_providers.custom]`(含 base_url / 凭据)完整保留,不在保存后丢失。
- [x] 保存 Claude 服务商时,`env.ANTHROPIC_BASE_URL` 不丢失。
- [x] 保存 Gemini 服务商时,路由字段与编辑器内一致,不出现"保存后少了东西"。
- [x] ref 为空(拆分未就绪)时保存回退父级缓存值,首次打开未修改直接保存无损。
- [x] 顶层路由字段写在通用配置区时,归属自动归位到路由区并正确落盘。
- [x] emit 失败时编辑器区的轻量瞬时提示文案已落地,中文 / 英文 / 日文齐全。
- [x] 不改变后端分层合成 / 拆分语义与各 app 保存切换事务规则。

## Blocked by

- `038-layered-editor-split-exposure.md`