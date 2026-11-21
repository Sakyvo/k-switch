Status: done

## Parent

006-drag-feel-and-model-picker-anchor.md

## What to build

统一三处下拉相关部件的选项样式与光标,使其与 codex `ModelInputWithFetch` 的 DropdownMenu 观感(hover 灰底、轨道间距、字号)一致,并让触发器与选项 hover 显示手型光标:

- `src/components/ui/select.tsx` — `SelectTrigger`、`SelectItem`:hover 灰底、`cursor-pointer`、`outline-none`,选项文本 `text-sm`。
- `src/components/ui/dropdown-menu.tsx` — `DropdownMenuTrigger`(asChild 宿主按钮不额外改)、`DropdownMenuItem`:hover 灰底、`cursor-pointer`;`DropdownMenuLabel`(分组头)保持小字灰字不变。
- `src/components/ui/popover.tsx` 及其使用方的触发器(pi 的「获取模型列表」触发器在 098 里改成弹窗前仍需 cursor-pointer;这里只统一 cursor/hover,不动 PopoverContent 定位)。

不物理重写 Select 组件(不换 Radix 到 DropdownMenu),不调整设置页非下拉控件,不动「思考档位」输入行。

## Acceptance criteria

- [ ] Select / DropdownMenu / Popover 的明项类名包含 `cursor-pointer`,选项 hover 为灰底(结构断言)。
- [ ] PiProviderFormPanel「API 类型」Select 的触发器/项 hover 手型光标断言。
- [ ] i18nParity / 现有 Select、DropdownMenu 相关用例不回归。
- [ ] 主卡作业流程(AppSwitcher、ProviderForm 平时)键盘导航(Esc/Arrow/Enter)仍然工作(jest/user-event 路径断言)。

## Blocked by

None - can start immediately