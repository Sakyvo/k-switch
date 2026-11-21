Status: done

## Parent

006-drag-feel-and-model-picker-anchor.md

## What to build

pi 供应商卡片拖动消除粘滞感:把 `SortablePiProviderCard` 根容器上的 `transition-all duration-300` 去掉,让 dnd-kit 的 `transform`(每帧跟随指针)不再被 CSS transition 阻尼;容器 class 其余 hover/border/shadow/拖拽激活样式与 Codex `SortableProviderCard` 保持一致。

行为契约不变:拖动即写盘(090),`distance: 8` 启动拖拽,`GripVertical` 手柄,拖放中其他卡让位动画由 dnd-kit 的 `transition`(inline style)提供。

## Acceptance criteria

- [ ] pi 卡根容器 class 不再含 `transition-all duration-300`(结构断言防回归)。
- [ ] 拖拽中与拖拽结束的 `useSortable` 回调与 Codex 同构(同一 `PointerSensor` distance=8、`KeyboardSensor` 坐标获取;`style={style}` 透传 `transform`/`transition`)。代码风格对齐 `src/components/providers/ProviderList.tsx` 的 `SortableProviderCard`。
- [ ] 090 的「拖动结束即写盘」与「拖到自身位置时不写盘」断言保持通过。
- [ ] PiPage 拖拽相关既有测试不回归。

## Blocked by

None - can start immediately