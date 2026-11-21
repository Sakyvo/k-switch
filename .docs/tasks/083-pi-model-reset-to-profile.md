Status: done

> 验收补注：pnpm 脚本外层因环境 ERR_PNPM_IGNORED_BUILDS 前置拦截无法运行（与本次改动无关），已按 build-output 契约跑底层等价命令并绿。

## Parent

`.docs/tasks/004-pi-model-profiles-anchor.md`

## What to build

pi 供应商子页面模型展开行的 ↻「重置默认」按钮目前硬编码回全局兜底（1M/131072/恒等映射/含 image）。改为：命中画像目录的模型重置回**该模型的画像值**，未命中的仍回全局兜底。重置等价于「对当前模型 ID 重新调用 `pi_new_model_defaults` 的画像判定」，因此前端只需用同一后端命令/同一份目录判定，不必复制目录内容。

预填与重置都保持静默——不新增“已按画像预填”类界面提示，不新增三语文案。

## Acceptance criteria

- [x] 命中画像（如 glm-5.3）的模型点 ↻ 后回到画像值（纯文本、三档池映射），而不是 1M/131072 兜底（PiModelsEditor.test.tsx，mock profileDefaults ）。
- [x] 未命中模型点 ↻ 行为与改动前完全一致（调档 map 键清除、input 不动；PiModelsReset.test.tsx）。
- [x] 前端检查通过：`npx tsc --noEmit` exit 0、`npx prettier --check` exit 0、`npx vitest run` 530/530（全量首轮 1 例 App.test.tsx 重试时序抖，复跑全绿）。
- [x] 改动不引入任何新增用户可见文本。

## Blocked by

- `082-pi-model-profile-catalog-core.md`
