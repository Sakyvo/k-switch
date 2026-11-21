Status: done

## Parent

006-drag-feel-and-model-picker-anchor.md

## What to build

pi 全局提示词的占位文案简短化:「当前文件不存在(显示为「无」)」改为「文件不存在」;第二行(绝对路径)与第三行(保存后将在 … 创建该文件)保持不变。

三语同步:zh(文件不存在)、en(File does not exist)、ja(ファイルが存在しません),新增/替换 `pi.prompt.missing` 键值。

## Acceptance criteria

- [ ] `pi.prompt.missing` 三语取值为简化后的短文案,「无」字不再出现。
- [ ] PiPromptPanel 缺失时组件断言显示「文件不存在」及其副行。
- [ ] `i18nParity` 套件断言三语键值一致并覆盖新文案。

## Blocked by

None - can start immediately