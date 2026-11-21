Status: done

## Parent

005-portable-data-and-ui-unification-anchor.md

## What to build

K Switch 的私有数据目录不再固定于用户主目录,而是跟随程序位置,使安装版与便携版行为一致。

Windows/Linux 使用程序所在目录下的 `data/` 子目录;macOS 使用 `.app` 包的同级目录(不写入 bundle,以免破坏签名)。若该位置不可写(`.app` 内部、无管理员权限的 `Program Files`、只读挂载),回退到 `~/.k-switch/`,并在「关于」页显示实际生效路径与回退原因。

首次启动时,若新位置为空而 `~/.k-switch/` 存在数据,静默复制过来(不弹窗),并在旁写一份时间戳 zip 作为备份;原目录保留不删。删除 `portable.ini` 探测与「便携模式」文案,删除设置中的「配置目录覆盖」,「关于」页改为显示有效数据目录并提供「打开所在文件夹」。

启动时若程序目录恰为桌面/下载/文档/用户主目录,弹出一次提示(单一 OK 按钮)说明数据将跟随该目录、建议放入独立文件夹;**不改变位置**;同一路径不再重复提示。

Harness 实际配置(`~/.pi/agent/`、Claude/Codex 配置文件、MCP、提示词)不移动;官方实例迁移(`~/.cc-switch`)语义不变。

## Acceptance criteria

- [ ] Windows/Linux 下数据目录解析为 `<程序目录>/data/`;macOS 下为 `.app` 同级目录。
- [ ] 位置不可写时回退 `~/.k-switch/` 并保持可用,「关于」页显示实际路径与回退原因。
- [ ] 首次启动在新位置为空且旧目录有数据时静默复制,并留下时间戳 zip 备份,原目录不被删除。
- [ ] `portable.ini` 探测、「便携模式」显示、设置中的配置目录覆盖均不再存在。
- [ ] 程序目录为桌面/下载/文档/主目录时启动提示一次,位置不变,同路径不重复提示。
- [ ] Harness 实际配置与官方实例迁移行为未改变(有回归测试)。
- [ ] 三语文案同步。

## Blocked by

None - can start immediately
