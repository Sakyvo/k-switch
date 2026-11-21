# 076-form-remove-website-and-reorder.md

Status: done

## Parent

`002-pi-polish-and-sessions-anchor.md`

## What to build

全 harness 表单字段空出与主页链接派生（对所有八位应用行为一致）：

1. 全部供应商表单移除「官网链接」输入框。存量 `Provider.websiteUrl`(DB / deeplink / preset) 读侧保留，写侧不再提供 UI 入口；深链 `homepage` 参数解析照旧（ADR 层休眠兼容语义）。
2. 字段顺序齐为「供应商名称 / 备注 → API 请求地址 → API Key」。本次只解决基字段的显示顺序，只动排序，不添加或删其它表单字段。
3. 主页与卡片处的链接表面统一下游派生：provider 已存 `websiteUrl`（非空）→ 直接它原文；否则用 `baseUrl` 剥掉末尾 `/v1`(大小写不敏感、可吞尾斜线）;Claude 一律原样不剥（其地址本身没有 `/v1`)。pi 列表从 062 起的 blue URL 文本/点开行为在本项收编到同一规则， pi 卡上显示的是剥后到链接（不再是全串含 /v1)。
4. 普通表单中其它内容（如 Gemini 的 websiteUrl 字段已经在哪个表单隐藏等）不重新设计。

## Acceptance criteria

- [ ] codex/Claude/Gemini 等所有表单截图实在无「官网链接」 label；相应密钥或设置键不倒并遗留
- [ ] 字段顺序在三种表单中（至少Claude Codex Gemini）一致如上
- [ ] 「生成链接」新纯函数剥路径 `/v1`：输入 `https://api.example.com/v1` → `https://api.example.com` ;`https://api.example.com/v1/` →同；无 v1 不变； Claude app 不调用本剥离
- [ ] deeplink 与预设生成 `websiteUrl` 路径仍同前； vitest 新测接缝
- [ ] lint/tsc/vitest 都绿

## Blocked by

None - can start immediately
