# 094-pi-concurrent-model-tests.md

Status: done

## Parent

`007-mcp-row-ops-and-ui-polish-anchor.md`

## What to build

pi 供应商表单的模型编辑器解除「一次只能测一个」的全局互斥：单槽 testingId 改为测试中的模型 id 集合（复刻 Codex 侧 useStreamCheck 的 checkingIds 模式）。每个模型行的测试按钮独立进行中状态，多行可并发发起真实请求，结果逐行 toast（成功带耗时、失败带原因）；`!` 前缀字面值凭据的「已按字面值测试」提示标记维持原义。不加「测试全部模型」按钮。后端 pi_check_model 通道不动。

## Acceptance criteria

- [x] 连续点击两行的测试，二者都进入进行中状态、互不等待
- [x] 行 spinner 只反映本行；并发结果的成功/失败 toast 互不吞并
- [x] 单行既有行为（字面值 note、错误文案、进行中禁用）回归不变
- [x] vitest：mock 两个并发 checkModel 断言状态集合增减与 toast 次数

## Blocked by

None - can start immediately
