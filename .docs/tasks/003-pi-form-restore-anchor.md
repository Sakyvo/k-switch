Status: anchor

## Problem

用户验收批次 002 时发现 pi 供应商表面有两类问题:卡片与主卡几何不对齐、表单有保存报错与交互粗糙点,需要一轮收敛。

## Decisions

- **缩写回归上游 3.15.0**:`name.split(" ").map(w => w[0]).join("").toUpperCase().slice(0, 2)` —— 分词取首字母、≤2 字符,单词名单字符。修订 072 的「单词名取前 2 字符」决策。
- **几何对齐**(Q1 用户确认):PiPage 自身 wrapper 不再叠加 `px-6/px-1`,复用 App 级容器;列表容器补 `mt-4`(对齐 ProviderList 顶部留白)。
- **表单显式 add/edit 模式**(Q9a):复制与新建都走 add(`originalKey == null`,IndexMap 追加到末尾);修复「供应商 X 不存在」报错。
- **API 类型**:复用 `@/components/ui/select`。
- **Headers 间距**(Q3b):label 与「添加 Header」按钮拆行,恢复标准表单间距。
- **maxTokens 默认改回 131072**(修订 070,CONTEXT.md / PRD 已同步);`contextWindow` 1048576 与读图否认名单不变。
- **新增「重置模型设置」**:RefreshCw 图标(同工具栏「重载」),语义 = 删除 `contextWindow`/`maxTokens`/`thinkingLevelMap` 三键,回落至 pi 自身默认,不写入字面值。
- **删除模型二次确认**:复用供应商删除同款 Dialog。
- **模型行图标**:展开用 `Pencil`(收起态保留 `ChevronDown`),测试用 `TestTube`。
- **名称字段**:标签去「(即文件中的键)」,占位符去「例如:…」;三语同步。
- **API Key 显隐**:复用 `ApiKeyInput`(眼睛切换),每次打开默认隐藏,不持久化显隐状态。

## Out of scope

- 保存成功后不滚动定位、不高亮新卡(Q1a:只弹 toast)。
- 不动 PiPage 三层 wrapper 之外的全局布局(主卡路径 `mt-4` 不动)。
- 接触读写路径只有前端:`pi_save_provider` 语义不变;不收模型行内编辑的「思维链档位段」的默认逻辑,仅默认值与重置按钮。

## Testing strategy

- vitest 组件级:重复→保存不再报「不存在」、初值 maxTokens 131072、重置删除三键、删除模型需确认。
- 集成测试(`tests/integration/AppPiToolbar.test.tsx` 走 App 全树):pi 列表顶部留白、卡片宽度与主卡一致;缩写规则用单测。
- cargo 测试:新增 pi_new_model_defaults 131072 的断言修订(原 070 用例改为 131072)。
