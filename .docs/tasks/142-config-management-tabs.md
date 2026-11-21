Status: done

## Goal

把主页三条配置入口融合成一个右侧“配置管理”按钮，并进入统一配置子页。

## Requirements

- Claude/Codex 主页不再直接显示三条配置按钮。
- 单一“配置管理”按钮位于右列模型区域下方；Pi 不显示。
- FullScreenPanel 顶部为返回 + 供应商配置/通用配置/有效配置 Tabs。
- 当前 Tab 只显示自己的单一内容，消除重复嵌套。
- Claude/Codex 主配置与通用配置编辑器复用现有实现。

## Acceptance

- 入口、Tab 切换、返回、关闭和脏检交互测试通过。
