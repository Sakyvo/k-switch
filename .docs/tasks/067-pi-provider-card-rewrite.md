# 067-pi-provider-card-rewrite.md

Status: done

## Parent

`001-pi-ui-converge-and-usage-removal-anchor.md`

## What to build

重写 pi 供应商卡片为与主 ProviderCard 一致的语法（收口 062 未竟的视觉对齐）：结构为「拖拽把手 + 圆形首字母缩写头像 + 名称在上 / baseUrl 蓝色文本在下」，右侧信息槽显示「N 个模型」（内置继承条目不显示该槽）；移除阴影与 backdrop-blur，改为圆角边框 + hover 细描边；副标题不再包含 api 字段。操作按钮（编辑 / 复制 / 删除）默认隐藏、hover 卡片时出现且右对齐；PiPage 增加 onDuplicate——打开供应商表单并预填副本，键名为原键 + ` copy`（冲突时 `-2`/`-3` 去重）。两处跳转：baseUrl 文本点击在系统浏览器打开派生链接（剥掉末尾 `/v1`，纯派生不存储）；卡片上的链接/仪表图标点击 = 打开终端并运行 pi（不做打开文件夹）——后端在现有 `open_provider_terminal` 通道旁补一条薄命令路径，直接以 shell 运行 pi，不扩展 AppType 枚举、不触碰 pi 的任何配置文件（ADR 0008 边界）。cwd 语义沿用既有终端打开行为。

## Acceptance criteria

- [ ] 卡片类名不含 `shadow-md`/`backdrop-blur`；头像为圆形首字母缩写渲染（不用 π Socket 图标替代首字母）
- [ ] 名称在上、baseUrl 蓝色文本在下；副标题无 api 字段；右侧信息槽显示「N 个模型」，内置继承（无 models 数组）条目不显示
- [ ] 编辑/复制/删除按钮仅 hover 时出现且右对齐；复制走 onDuplicate 预填表单，键名 ` xxx copy`/` xxx copy-2` 去重
- [ ] baseUrl 文本点击打开浏览器，目标为剥掉末尾 `/v1` 的地址；无 /v1 后缀时原样打开；该行为不读写 models.json
- [ ] 图标点击触发终端并运行 pi；无目录打开行为；不带开关语义
- [ ] 拖拽排序语义不变（Pi 供应商母配置磁盘直读、保存顺序落盘）
- [ ] vitest 覆盖上述断言 + Rust 薄命令拼装单测；构建级 gate 全绿（见锚卡）

## Blocked by

None - can start immediately
