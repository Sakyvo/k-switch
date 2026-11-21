Status: done

## Parent

`.docs/tasks/003-pi-form-restore-anchor.md`

## What to build

让 pi 表单看起来和行为像其他表单:控件复用、间距对齐、名称字段文案收敛。

- **API 类型下拉**:把原生 `<select>` 改为 `@/components/ui/select`(`Select`/`SelectTrigger`/`SelectValue`/`SelectContent`/`SelectItem`)。
- **Headers 区块**:「自定义 Headers」`Label` 与「添加 Header」按钮拆行放着(命中间距设计即可,不加固定留白补丁),让按钮回归标准表单行距。
- **API Key 输入**:把裸 `<Input type="password">` 换成现成 `ApiKeyInput`(带眼睛切换、默认隐藏)。显隐状态只活在当前会话,写入/读出不差。
- **「名称」字段文案**(`pi.form.key` / `pi.form.keyPlaceholder` 三语),把「(即文件中的键)」与「例如:…」去掉。
- **名称语义对齐**:标签降级为「名称」,占位符删掉即可;保存校验(key 非空 / 重名)不变。

## Acceptance criteria

- [ ] API 类型使用 shadcn `Select`(原生 `<select>` 不再出现在 `PiProviderFormPanel.tsx`)
- [ ] API Key 输入使用 `ApiKeyInput`;点眼睛可显/隐;默认隐藏
- [ ] Headers 区 label 与按钮不再挤压
- [ ] 表单编辑器中「名称」字段 label 不再含「(即文件中的键)」,placeholder 不再含「例如」
- [ ] 三语中文案同步(zh/en/ja);测试 `grep "即文件中的键" src/i18n/*` 无命中
- [ ] `npx tsc --noEmit`、`npx vitest run` 全绿

## Blocked by

None - can start immediately
