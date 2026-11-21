# Pi 模型画像目录的远端接口

Pi 模型画像目录（CONTEXT.md 词条，决策见 `.docs/adr/0015-external-pi-profile-catalog.md`）的远端发布契约与本机消费契约。ADR 0012 仍定义表格语义（收录规则、匹配语义、token 归一）。

## 分层

| 层 | 位置 | 谁写 | 角色 |
| --- | --- | --- | --- |
| 种子 | `src-tauri/pi-model-profiles.md`（编译期 `include_str!`） | 本项目发版 | 最终兜底、「恢复内置版本」目标 |
| 缓存 | `<数据目录>/pi-model-profiles.md` + `pi-model-profiles.meta.json` | 运行时拉取；用户可手改 | 当前生效目录 |
| 远端 | `Sakyvo/k-switch-data` → `catalog/pi-model-profiles.md` @ `main` | 人工推送 + CI 校验 | 事实源 |

生效顺序：缓存 → 种子。远端不参与运行时读取，只参与缓存刷新。

## 远端仓库

- 仓库：`https://github.com/Sakyvo/k-switch-data`（公开）
- 路径：`catalog/pi-model-profiles.md`，分支 `main`
- 主 URL：`https://raw.githubusercontent.com/Sakyvo/k-switch-data/main/catalog/pi-model-profiles.md`
- 回退 URL：`https://cdn.jsdelivr.net/gh/Sakyvo/k-switch-data@main/catalog/pi-model-profiles.md`
- 推送即生效，不打 tag，不维护 CHANGELOG；commit message 约定 `catalog: <一句话>`
- 回退通道是尽力而为：jsDelivr 在部分网络下会不可达（2026-11-20 实测同一时刻 raw 200 / jsDelivr 超时）。这不是故障——主通道可用即正常，两条都不通时按降级语义沿用本地版本或内置种子。

## 文件格式

顶部一行注释头，其后是既有 markdown 表格：

```
<!-- pi-model-profiles schema=1 updated=2026-12-01 -->
```

- `schema`：整数，客户端已知值为 `1`。远端更高 → 拒绝采用并提示升级客户端。
- `updated`：`YYYY-MM-DD`，仅用于展示与人工核对，客户端不据此判断新旧（新旧以 HTTP 缓存与拉取结果为准）。
- 表格列与语义完全沿用 ADR 0012：`keyword | contextWindow | maxTokens | thinking | input`；`-` 表示沿用兜底/恒等；首行固定为 `通用设置` 且值为 `1048576 / 131072 / - / -`。

## 校验规则（客户端与仓库 CI 共用）

任一条不满足即整份拒绝：

1. 注释头存在，`schema=1`，`updated` 为合法日期。
2. 首行为 `通用设置`，值等于兜底常量。
3. 除首行外按 keyword 的 ASCII 升序；keyword 全小写且非空。
4. `contextWindow` / `maxTokens` 为 `-` 或 1024 的正倍数。
5. `thinking` 为 `-` 或恰好覆盖 low/medium/high/xhigh/max 各一次的 `档=值` 列表。
6. `input` 仅接受 `-` 或 `text`。

## 本机状态文件

`pi-model-profiles.meta.json`：

```json
{
  "schema": 1,
  "etag": "\"a1b2c3…\"",
  "fetchedAt": "2026-12-01T09:12:33Z",
  "sourceUrl": "https://raw.githubusercontent.com/Sakyvo/k-switch-data/main/catalog/pi-model-profiles.md"
}
```

`fetchedAt` 记录最近一次**成功**拉取（含 304）的时间，是每日检查窗口的依据；失败不写该字段。

## 更新调度

- 自动检查默认开启（设备级设置 `piProfilesAutoUpdate`，默认 `true`）。
- 启动时异步检查：无缓存立即拉取；有缓存且 `fetchedAt` 距今 < 24h 则跳过。
- 运行期复用既有 24 小时维护定时器再检查一次。
- 手动「检查更新」不受开关与窗口限制。
- 请求带 `If-None-Match: <meta.etag>`；304 只刷新 `fetchedAt`。
- 超时 10 秒；失败不重试，记 `warn`，沿用现有生效目录。

## 降级语义

| 情况 | 行为 |
| --- | --- |
| 网络失败 / 超时 / 非 2xx | 保留缓存（无缓存则种子），记日志，界面状态行显示「检查失败，沿用本地版本」 |
| 解析失败 / 未知 schema | 不落盘，保留缓存（无缓存则种子），状态行显示具体原因 |
| 缓存缺失 | 使用种子，状态行显示来源为内置 |
| 用户点「恢复内置版本」 | 删除缓存与 meta、内存切回种子、关闭自动更新 |

## 本机命令契约

- `get_pi_model_profiles_snapshot` → `{ markdown, source: "builtin" | "remote", entryCount, lastFetchedAt, error }`（由原 `get_pi_model_profiles_markdown` 就地改造）
- `refresh_pi_model_profiles` → 同一快照结构；强制忽略 24h 窗口
- `restore_builtin_pi_model_profiles` → 同一快照结构

界面不解析 HTTP，只消费快照；`markdown` 由前端既有解析器渲染表格。

## 范围外

- 不做模型能力自动采集、爬取或从 models.dev 同步。
- 不做内容签名、不做多源竞速、不做远端版本回滚。
- 不把目录写入 SQLite，也不新增第二份运行时副本。
