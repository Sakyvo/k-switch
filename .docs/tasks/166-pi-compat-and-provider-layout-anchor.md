Status: anchor

## Problem

pi 供应商兼容性复选框把缺失键与显式 false 显示成同一种状态，用户无法判断实际配置；保存还会丢弃未展示的 compat 子键，已打开的供应商表单未随磁盘变化更新。新建中转供应商需要可调整的兼容初值，减少 developer 角色等可选请求字段被拒的情况。

其他供应商表单的双列逐行排布把左右区块高度耦合，折叠或增删模型会产生空洞、推移。用户已给定 Claude/Codex 分组，并批准扩展到 Gemini/OpenCode/OpenClaw/Hermes，以及把已有配置管理入口移至顶栏。

## Decisions

### Pi compat

- 五个布尔项使用现有 Select 风格，提供「自动 / 支持 / 不支持」：supportsDeveloperRole、supportsUsageInStreaming、supportsReasoningEffort、supportsStore、supportsFinishReason。缺失键才是自动，true/false 分别是支持/不支持；选自动删除该键，不把 false 当缺省。
- 增加 maxTokensField，选项为「自动 / max_tokens / max_completion_tokens」，自动同样删除键。
- openai-completions 展示全部六项；openai-responses / azure-openai-responses 只展示 supportsDeveloperRole；anthropic-messages / google-generative-ai 不展示该区块。不扩大 API 类型清单；未知或模型级 API 覆盖不靠供应商表单猜测。
- 初值矩阵仅用于真正新建的供应商草稿：

| API | 供应商级 compat 初值 |
| --- | --- |
| openai-completions | supportsDeveloperRole=false、supportsStore=false、supportsUsageInStreaming=false、maxTokensField=max_tokens |
| openai-responses / azure-openai-responses | supportsDeveloperRole=false |
| anthropic-messages / google-generative-ai | 不注入任何项 |

- supportsReasoningEffort 与 supportsFinishReason 仅在新建初值中保持缺失，用户仍可手动选择 true/false。已有供应商不追溯补写；复制完整沿用来源；不向模型级 compat 注入这些值。
- 新建切换 API 时，只调整未被用户编辑的自动初值；手动选择（包括自动）优先。编辑既有供应商时切换 API 仅改变适用项显示，不删除隐藏键、不重新套新建初值。
- 按 API 隐藏不等于删除。保存保留全部未编辑、未展示和未知 compat 子键及模型覆盖；自动判定交给 pi，不复制其 URL 检测表，不显示猜测的「当前实际支持」。
- 每项鼠标 hover 显示简短说明，键盘聚焦也可读取；中英日齐备，说明包含适用范围与关闭代价。初值是用户选择的中转兼容策略，不保证所有端点零报错，不承诺模型能力无损或服务端隐私策略。
- 特别避免误导：supportsStore=false 表示不发送 store 字段，不等同于要求服务端不存储；supportsUsageInStreaming=false 表示不请求 stream_options.include_usage，不必然代表响应永远没有用量；supportsReasoningEffort 不等同于所有协议的思考总开关；supportsFinishReason=false 放宽缺少结束标志的检查，可能掩盖异常截断；max_tokens 并非所有现代模型都接受。
- 磁盘取代遵守 CONTEXT.md 与 ADR 0008：打开表单期间，外部磁盘变化更新整个所编辑供应商草稿（包括兼容性），取代未保存输入，不弹冲突确认、不自动写回。普通输入仍待显式保存，保存后重新读盘确认。
- 未选方案：保留二态复选框、复制 pi 自动检测逻辑、兼容项全关、既有供应商批量补写。均不新增 ADR；本批是可逆的表单与默认策略调整。

### 非 pi 供应商表单

- 范围：Claude、Codex、Gemini、OpenCode、OpenClaw、Hermes 的添加与编辑表单。用户明确给出的区块归属优先于「动态块放右」概括。
- 顶栏保留返回、标题、关闭；已有配置管理入口（Claude/Codex/Gemini）移到关闭按钮前，只有图标，没有常驻说明文字或箭头，保留可访问名称及 hover 提示。仍打开原配置管理子页，不新增另一套编辑器或改变脏检、保存事务。
- 供应商名称通栏。左右是等宽且独立的纵列，不按示意图的每一行强制等高，不设置固定高度或为配平搬动区块。

| 应用 | 左列（从上到下） | 右列（从上到下） | 通栏/例外 |
| --- | --- | --- | --- |
| Claude | 适用的 OAuth/模板变量、baseUrl、API Key、高级选项（API 格式与认证字段） | 模型映射、默认兜底模型 | 名称在上；模型测试配置在两列下方 |
| Codex | baseUrl 及原提示、API Key | 模型映射、默认兜底模型（获取模型、全局默认模型随块保留） | 名称在上；模型测试配置在两列下方 |
| Gemini | 不分列 | 不分列 | 保持单列流程；配置管理移到顶栏；既有测试配置保留 |
| OpenCode | npm 包、baseUrl、API Key | 额外选项、模型列表 | 名称/既有身份字段保留，JSON 编辑能力不得丢失 |
| OpenClaw | API 协议、baseUrl、API Key、User-Agent | 模型列表 | 名称/既有身份字段保留，JSON 编辑能力不得丢失 |
| Hermes | API 模式、baseUrl、API Key | 模型列表（含行内高级）、供应商高级 | 名称/既有身份字段保留，JSON 编辑能力不得丢失 |

- 宽度达到 1000px 才分两列；更窄时按名称、左列、右列、底部通栏的阅读顺序堆叠。接受列底部留白，不新增 sticky 或列内独立滚动。
- 保留预设/官方/OAuth 等现有条件显示、字段含义、校验、保存和退出流程；重排不产生数据迁移或隐式写盘。
- Claude 模型测试配置保持通栏，Claude 高级选项留左列，Gemini 保持单列：三者是一般高度稳定性规则的明确例外。
- 本批取代 017 批次及 147/148 中关于 baseUrl/API Key 并排、Codex 模型映射左置、表单内配置管理入口的位置要求；已完成旧卡保留历史，不改状态。

### 依据与复用

- 领域边界：CONTEXT.md；磁盘语义：.docs/adr/0008-pi-models-json-disk-truth.md；键序：.docs/spec/pi-models-json.md。
- 已检索并确认可复用：PiProviderFormPanel、PiPage 的快照和 watcher、现有 Select/Tooltip、FullScreenPanel、ConfigSectionsEntryArea、各应用 FormFields、ProviderAdvancedConfig。优先扩展已有组件，不预建通用布局框架或新兼容性检测器。
- 本轮只落规则与任务；每张实现卡由用户另行触发 tdd。

## Out of scope

- pi 的整体上下两段布局、pi 顶栏配置管理、模型能力目录或其它 models.json 字段的结构化扩展。
- 修改 pi SDK、流式传输实现、自动试错/重试降级、复制 URL 自动检测表，或承诺测试通过即所有中转站稳定。
- 自动改写真实 pi 配置、读取登录凭据、写 settings.json、数据库迁移、代理/云同步接入。
- 为 OpenCode/OpenClaw/Hermes 新增通用配置/有效配置子页；它们原有 JSON 编辑能力保留，不因缺少配置管理子页而伪造同名入口。
- Claude Desktop 独立表单、OMO/OMO Slim 专用流程的重新设计；共用容器变化须回归不破坏这些分支。
- 复制旧批次、重开已完成历史卡、同步无关上游功能或更换视觉体系。

## Testing strategy

- 每张切片自带行为测试与三语核验，不另拆「最后再补测试」水平层任务。先用现有组件/命令接缝验证完整用户操作路径；避免仅断言私有函数、源码字符串或大快照。
- Pi：缺失/true/false 往返、maxTokensField 三态、未知和隐藏键保真、新建/API 切换/手动选择/编辑/复制矩阵；用合成配置与可注入路径验证保存及磁盘事件后的表单状态，绝不读取真实凭据做 fixture。
- 磁盘事件覆盖值变化但供应商数量不变、同一供应商删除/改名、文件损坏/缺失、重复事件与乱序返回；不能从陈旧表单保存而复活被删条目。
- 配置管理覆盖添加/编辑、返回/关闭、未改/改回/放弃/保存失败的草稿与脏检，确保入口移动不破坏原保存链。
- 布局用现有组件测试验证分组、交互与状态，能后台离屏测量时核验 999px/1000px 两侧布局及折叠/增删不推移另一列；真实桌面观感留人工验收，不为测试启动可见窗口。
- 实现修改 src 后按 AGENTS.md 跑前端检查；若改 src-tauri 则追加后端检查。release 构建与交付刷新遵循 .docs/spec/build-output.md，不把本轮纯文档落盘当成已实现或已验收。
- 仅剩前台验收的切片标 review，汇总一份人工验收清单；不阻塞同批后续切片，全部 done 后才归档。
