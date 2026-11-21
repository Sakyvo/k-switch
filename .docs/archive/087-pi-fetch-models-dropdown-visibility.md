Status: done

## Parent

005-portable-data-and-ui-unification-anchor.md

## What to build

修复「获取模型列表」下拉不显示:点击后应出现模型清单下拉,点中一项即加入模型行且下拉保持打开可连选,Esc 或点击外部关闭;手动输入流程不变。不改变 083 已定的交互语义,只修可见性(根因与 082 同族——面板层叠/定位)。

## Acceptance criteria

- [ ] 输入条右侧点「获取模型列表」后,下拉清单在界面上可见(不被全屏面板遮挡、不定位到视口外)。
- [ ] 点中某一项即加入模型行并沿用默认初值;下拉保持打开,可继续连选。
- [ ] Esc 或点击外部关闭下拉;手动输入模型 ID 流程不受影响。
- [ ] 组件测试断言下拉可见(不依赖屏幕外定位)且交互与 083 一致。
- [ ] 三语文案同步。

## Blocked by

None - can start immediately
