Status: done

## Parent

`.docs/tasks/003-pi-form-restore-anchor.md`

## What to build

让 pi 供应商卡片的视觉几何与主页供应商卡(ProviderCard)完全一致,并把首字母缩写回归上游 3.15.0 规则。

- **卡片几何**:`PiPage` 根 wrapper 去掉自己的 `px-6` 与内部 `px-1`(交给 App 层容器);列表滚动容器补 `mt-4`(与 `ProviderList` 顶部留白一致)。目标:pi 页首卡与标题栏的距离、卡片左右留白,同主卡页一致。
- **缩写规则**:`ProviderIcon` fallback 的 initials 生成改回上游语义:`name.split(" ").map(w => w[0]).join("").toUpperCase().slice(0, 2)`。因此单字词(如 `胖猫`、`WONG`、`Elysiver`)取 **1** 个字符,多词名(如 `Any Akane`)取每词首字母至多 2 个。

## Acceptance criteria

- [ ] pi 页首卡顶部到标题栏的距离 = 主卡页同距离(视觉比对)
- [ ] pi 页卡片左右留白 = 主卡页(视觉比对)
- [ ] `ProviderIcon` 对 `WONG` 渲染 `W`;对 `胖猫` 渲染 `胖`;对 `Any Akane` 渲染 `AA`;对 `Abc` 渲染 `A`;对 `Any Akane copy` 渲染 `AA`
- [ ] `npx tsc --noEmit`、`npx vitest run` 全绿

## Blocked by

None - can start immediately
