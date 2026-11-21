# Pi `models.json` 持久化格式

## 规范化键序

K Switch 保存 `models.json` 时只规范化对象键序，不改变对象值、数组顺序或未知字段：

- 供应商对象：`baseUrl`、`apiKey`、`api`、`compat`、`models`
- 模型对象：`id`、`name`、`input`、`reasoning`、`thinkingLevelMap`、`contextWindow`、`maxTokens`

未列出的供应商字段放在 `compat` 与 `models` 之间；未列出的模型字段放在 `maxTokens` 之后。缺失字段不补写，未知字段必须保留。

规范化作用于保存时的所有供应商和模型对象，读取时不依赖键序。
