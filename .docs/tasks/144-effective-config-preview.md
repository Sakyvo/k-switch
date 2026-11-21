Status: done

## Goal

让有效配置 Tab 展示主要配置文件的只读最终结果，并修复空白页。

## Requirements

- 展示当前供应商配置与通用配置合并后的主要文件；Codex 只展示 config.toml 等主文件，auth.json 不展示。
- 只读，不允许直接编辑。
- 空内容显示明确原因和返回路径，不显示无标题空白页。
- 开发阶段补 JSON/TOML 解析、合并语义和 Harness 格式一致性测试；成品运行时不新增验证流程。

## Acceptance

- Claude/Codex/Gemini 主要文件预览测试通过，空态/错误态可见。
