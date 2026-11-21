# 107-about-pi-model-defaults.md

Status: done

## Parent

`.docs/tasks/010-window-settings-pi-contract-anchor.md`

## What to build

简化关于页，移除本地路径和环境诊断区，新增只读 pi 模型默认填入表；表格直接读取 `src-tauri/pi-model-profiles.md` 的特别处理模型，展示画像字段而不展示通用兜底模型。

## Acceptance criteria

- [x] 关于页不再显示本地路径和环境诊断
- [x] 新增 pi 模型默认填入表且 zh/en/ja 标题与列名齐全
- [x] 表格展示画像中的模型关键字、context window、max tokens、thinking 映射、文本/图片输入
- [x] 未特别处理模型不出现在表格
- [x] 画像文件变更后表格测试能发现解析结果变化
- [x] 只读展示，无编辑或保存入口

## Blocked by

None - can start immediately
