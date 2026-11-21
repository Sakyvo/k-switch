# 101-prompt-panel-dirty-on-load-fix.md

Status: done

Batch: [[008-provider-surface-trim-and-prompt-dirty-anchor]]

## Slice goal

修复：打开任一 harness 全局提示词面板、什么都不改即被弹「放弃未保存的更改？」。病根为行尾语义差（Windows 磁盘文件 CRLF，编辑器内容为 LF），前端 `content !== diskContent` 误判。

## Notes

- 后端读侧归一：`read_global_prompt_file` 快照内容统一 LF（\r\n/\r → \n）后下发给前端；保存时检测目标既有文件主导行尾，无文件默认 LF，内容按原行尾写回；保存返回的快照仍按 LF 归一。
- watch 快照（重新读取）走同一归一通道。
- dirty 语义不变（内容差异→脏），只是比较双方始终在 LF 归一形态。
- ADR-0004 不受影响：磁盘字节仍保留原行尾。

## Test direction

Rust：`prompt_files` 层——CRLF 文件读出为 LF；保存到 CRLF 文件保持 CRLF；保存到不存在文件用 LF；保存返回快照 LF。前端 vitest：注入 CRLF 归一后快照，零操作关闭不弹确认；改动后弹确认（已有路径回归）。

## Acceptance

- [x] CRLF 提示词文件：进入面板不操作→直接关闭，无弹窗
- [x] 改动后关闭仍弹「放弃未保存更改？」
- [x] 保存后磁盘文件行尾与保存前一致
- [x] 门户全绿
