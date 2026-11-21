# 072-pi-card-visual-revision.md

Status: done

## Parent

`002-pi-polish-and-sessions-anchor.md`

## What to build

按验收反馈修订 pi 卡片与切换动画：

1. **淡入动画**：把 pi 页接入与主 ProviderList 一致的 AnimatePresence/motion 切换淡入。
2. **头像**：改用与 Codex 主卡同套件的圆形容器( 由 ProviderIcon fallback 提供）,**rounded-lg 圆角矩形**;initials 规则=按空格分词取首字母（至多 2 字），仅一个词时取该词前 2 个字符（中英文混排同一规则，例如 "Elysiver"→"EL"、"胖猫"→"胖猫"])。
3. **移除「打开终端」**按钮：连同前端 `piApi.openTerminal`、后端薄命令 `open_pi_terminal`、挂接/事件/测试全部撤掉。
4. **模型数量槽**:「N 个模型」挪进名称行（跟随名称其后），非同右侧远端槽；内置继承型仍不显示。

设置到 pi 页面保持所有其它行/副标题/高亮语义不变。

## Acceptance criteria

- [ ] 卡片无 `shadow-md` / `backdrop-blur` / `rounded-full` 影剧余，头像为圆角矩形并复用 ProviderIcon fallback
- [ ] initials 规则新测：双词名、单词名、CJK 名、空白名各自表现
- [ ] 「N 个模型」与供应商名在同一行； built-in-inheritance 不显示
- [ ] 卡片与页面上均无 Terminal/play-glyph 入口；`open_pi_terminal` 命令从 Tauri table 中消失、`lib/api/pi.ts` 里无 openTerminal
- [ ] 切到/切出 pi 页与切换其它应用一样启用 fade-in（渲染动选择类渲染结构一致）
- [ ] 门户检查绿；`tray`/`models` 无关功能不受影响

## Blocked by

None - can start immediately
