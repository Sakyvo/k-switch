Status: done

## Parent

`.docs/tasks/151-session-readable-projection-anchor.md`

## What to build

在现有会话详情布局内渲染可读投影：保持当前气泡和左右分栏，增加安全 CommonMark、代码块等宽滚动、图片缩略图、命令事件和工具执行步骤的折叠/展开；注入内容默认隐藏并由当前会话开关控制，失败步骤默认展开。

## Acceptance criteria

- [x] 不改变现有页面主布局和目录结构（左右分栏、目录侧栏 `SessionTocSidebar`/`SessionTocDialog` 保留）。
- [x] HTML 不直接进入 DOM；外链交给系统浏览器，不自动预览；远程图片不自动加载（`SessionMarkdown` 只解析白名单子集、`isSafeExternalUrl`、`settingsApi.openExternal`；`SessionBlocks` 以 `isRemote` 拦截远程图）。
- [x] 工具调用/结果显示动作、目标、状态摘要，完整输出可展开（`SessionBlocks.mergeBlocks` 按 callId 配对，摘要含 name/target/成功失败）。
- [x] 注入开关默认关闭、可显示原文并按会话记忆（`showInjected` 默认 false，`INJECTED_PREF_KEY` 走 localStorage）。
- [x] Markdown、图片、命令、工具步骤和搜索高亮有 React 测试（`tests/components/SessionReadableRendering.test.tsx` 8 项全绿）。

## Blocked by

- `152-session-provider-readable-projection.md`
