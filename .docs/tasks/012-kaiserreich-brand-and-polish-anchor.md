Status: anchor

## Problem

批次 011 交付后用户验收发现五组问题：默认窗口 1030px 够不到 `xl`(1280) 断点导致双列从未在默认状态出现；113 三段压缩后配置区仍有大面积内联视觉占用；磁盘配置更新提醒经复盘决定连码移除（终态静默自动刷新）；托盘设置项命名不达意；动画开关未覆盖页面切换的进场动画。同时用户决定完成品牌视觉重构：以黑白红 Kaiserreich 配色（k switch 谐音 kaiserreich）替换现有蓝色主调，并更换应用图标为用户提供的黑白红 logo。

## Decisions

- **双列断点**：4 处 `xl:grid-cols-2`（ProviderForm、SettingsPage、PiProviderFormPanel ×2）改 `min-[1000px]:grid-cols-2`，不动全局 tailwind 配置。默认 1030 窗口（扣滚动条 ~1015）稳定双列，最小 940 单列。
- **三段按钮化范围**：Claude/Codex/Gemini 三家同型处理（不止原 113 的两家）。三段（供应商路由配置/通用配置/有效配置）各压成整行按钮（标题+chevron，与关于页入口行同风格），点开各自 FullScreenPanel 子页，复用现有编辑器 UI 不重写。「通用配置档案」行（直接保存通道）保持独立不动。
- **子页脏检**：磁盘 vs 编辑器内容（复用提示词管理的 `content !== diskContent` 判定）；新建供应商无磁盘基准时回退进入子页时快照对比；有效配置子页只读不做脏检；关闭有改动弹「放弃未保存的更改？」，放弃=还原。
- **磁盘提示移除**：设置开关、三家编辑器 toast 分支、后端 `showDiskConfigToast` 字段、i18n 键、测试全部移除；磁盘变更后的静默自动刷新（refetch + 查询失效）保留。
- **托盘更名**：标题 zh「快速显示」/en「Quick Show」/ja「クイック表示」，描述不变；顺带删除无引用的 `proxy.trayMenuOnLeftClick` 三语死键。
- **动画全局门控**：`pageAnimations` 关闭时 FullScreenPanel 子页、对话框、下拉、toast、列表入场、头部过渡全部即时；按钮 hover 色彩淡入（transition-colors 全类）保留；加载类（animate-spin/pulse 等功能反馈）永远播放不看开关；布局/位移过渡（如头部 duration-300）跟随开关停止。
- **品牌区**：移除左上角蓝色「K Switch」文字，只留设置图标；代理接管当前应用时设置图标变绿（接管信号从文字迁移到图标）。
- **配色**：亮色 `--primary`/`--ring` 改 gray-950（#1C1C1E）黑；dark 模式反转为主按钮白（红不变）；点缀红 = kaiser 红 #E00000 替换现有 amber 橙点缀（destructive 危险红语义不动）；URL 体系（text-blue 独立类）不动；33 处 text-primary 经盘点无 URL 混入，随 CSS 变量自动跟随零单点修改。
- **图标**：用户提供的 1024 黑白红 logo（主色采样 #E0E0E0/#E00000/#000000）经 `tauri icon` 重生成全套（含 tray/）。

## Out of scope

- 提示词管理/关于页双列（批次 011 Q4=B 决议维持单列）
- 通用配置档案通道行为
- destructive 危险红语义与报错/删除场景
- 代理功能本身
- `mode-toggle` 之外的深色模式细节打磨

## Testing strategy

接缝：CSS 变量渲染（snapshot/样式断言）、`pageAnimations` 全局门控（动画组件受控渲染）、三段子页脏检（磁盘对比/快照回退/只读豁免）、移除链完整性（tsc 引用清零）、i18n 键一致性。好测试：按钮化后表单不再渲染内联编辑器而渲染入口行；脏检在磁盘被外部改动场景下正确触发放弃确认；关闭动画时 motion 组件 duration 为 0；蓝色主色类从关键 UI 消失；托盘新键三语齐备。图标与视觉观感属人工验收。
