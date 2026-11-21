Status: done

## Parent

005-portable-data-and-ui-unification-anchor.md

## What to build

统一各应用的表单标题与字段名:

- Claude/Codex 的全屏表单标题加应用分类:显示「编辑 Claude 供应商」/「编辑 Codex 供应商」(新增态用「添加 … 供应商」)。
- pi 表单顶部补上头像选框(与 Claude/Codex 同款的 `AA` 首字母块),标题保持「编辑 pi 供应商」家族。
- Claude/Codex 的「供应商名称」标签改为「名称」;pi 的「名称」已符合。
- 「API 请求地址」(Claude/Codex)与「服务地址 (baseUrl)」(pi)统一改为 `base url`,三语一致(作为专有名词原样小写)。

## Acceptance criteria

- [ ] Claude/Codex 表单标题含应用分类;新增与编辑两种态文案正确。
- [ ] pi 表单顶部显示 `AA` 头像选框,且与 Claude/Codex 视觉一致。
- [ ] 「供应商名称」不再出现在 Claude/Codex 表单;统一为「名称」。
- [ ] 所有出现「API 请求地址」「服务地址 (baseUrl)」处均为 `base url`。
- [ ] 三语(zh/en/ja)键集一致且有断言覆盖。

## Blocked by

None - can start immediately
