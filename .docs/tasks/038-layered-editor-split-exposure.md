Status: done

## Parent

.docs/prd/2026-08-19-layered-editor-save-fidelity.md

## What to build

让三个分层编辑器(Codex / Claude / Gemini)不只是在内部维持用户正在编辑的拆分状态,而是通过 `forwardRef` + `useImperativeHandle` 把「当前最新路由文本 + 通用文本」暴露给父级 `ProviderForm`,使保存路径能直接读取编辑器当下的真实内容,而不是依赖编辑器经异步 `emit` 回传、可能已陈旧的父级缓存值。

emit 合并成功时,把合并结果缓存进 ref,保证保存与预览同源;emit 因 TOML / JSON 语法暂时不完整而失败时,在编辑器区提供轻量瞬时视觉提示(预览过期),不弹阻塞 toast、不打断输入、不为该瞬时态新增常驻指示器。

本切片只暴露状态与提示,不改变保存入口本身的读取逻辑(由后续切片接管)。

## Acceptance criteria

- [x] 三个分层编辑器各通过 ref 暴露最新路由文本与通用文本;编辑后 ref 立即反映当前内容。
- [x] emit 合并成功后,ref 缓存该合并结果,与预览渲染同源。
- [x] emit 因语法不完整失败时,编辑器区出现轻量瞬时视觉提示,不弹阻塞 toast、不打断输入。
- [x] 首次打开、拆分尚未就绪时 mergedCache 为空,不触发任何错误的读取或提示。
- [x] 新增提示文案同步维护中文、英文、日文三种资源。
- [x] 编辑器前端测试断言 ref 能取到编辑后的最新拆分结构。

## Blocked by

None - can start immediately