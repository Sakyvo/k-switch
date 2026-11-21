Status: done

## Parent

`.docs/tasks/012-kaiserreich-brand-and-polish-anchor.md`

## What to build

Kaiserreich 黑白红品牌重构（k switch 谐音 kaiserreich，德意志帝国配色）：

1. **应用图标**：用用户提供的 1024×1024 黑白红 logo（主色 #E0E0E0/#E00000/#000000）经 `tauri icon` 重生成全套图标（含托盘 tray/），替换 `src-tauri/icons/` 现有蓝色图标。
2. **品牌区**：移除左上角蓝色「K Switch」文字，只留设置图标按钮；代理接管当前应用时设置图标变绿（接管可见信号从文字迁移到图标）。
3. **主色**：亮色模式 `--primary`/`--ring` 从蓝（210 100% 56%）改为 gray-950 黑（#1C1C1E）；33 处 `text-primary` 经盘点无 URL 混入，随 CSS 变量自动跟随，零单点修改。
4. **深色模式**：黑白反转——`--primary` 改白（primary-foreground 相应反转为深色）；红不变；URL 蓝（text-blue 独立类体系）不动。
5. **点缀红**：现有 amber 橙点缀（警示/提示/强调类，15 个文件）改 kaiser 红 #E00000（可在 tailwind 配置加 kaiser 色板或改 red 引用）；destructive 危险红（报错/删除语义）保持不动。

## Acceptance criteria

- [x] 全套应用图标（窗口/任务栏/托盘/安装包）为黑白红新 logo，`tauri icon` 生成物齐备
- [x] 左上角无「K Switch」文字，只余设置图标；接管态图标变绿、非接管态常态
- [x] 主按钮/选中态/焦点环在亮色为黑底白字、暗色为白底黑字；URL 仍为蓝色
- [x] 原橙色点缀场景（草稿过期警示、OAuth 提示等）改 kaiser 红；报错/删除仍为 destructive 红
- [x] 前端检查绿；图标相关构建可用（tauri build 摘要检查）

## Blocked by

None - can start immediately
