Status: done

## Goal

修正配置管理子页面顶部 Tab 的宽度。

## Requirements

- 主页仍只有单一配置管理入口，入口为右侧单列宽度，不跨双列。
- 配置管理子页面的 `供应商配置 / 通用配置 / 有效配置` 三个 Tab 顺序和语义不变。
- `TabsList` 占满子页面内容宽度，三个 `TabsTrigger` 等宽。
- 不改变三个 Tab 的内容语义与既有去重逻辑。

## Testing

RED→GREEN：TabsList 全宽、Tab 等分、主页入口单列宽度测试；全量前端门禁。
