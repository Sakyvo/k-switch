Status: open

## Parent

.docs/prd/2026-07-15-cc-switch-lite.md (User stories 133–141)

## What to build

Make model test target a permanently available provider override with one deterministic resolution rule shared by single and batch checks. Preserve the rest of the established test request, adapter, streaming, retry, threshold, and result behavior.

## Acceptance criteria

- [ ] Every provider editor shows a “model test target” input independently of the separate-test-config switch.
- [ ] Blank or whitespace-only input resolves strictly to the application's global test model.
- [ ] A nonblank provider value is trimmed, treated as an actual upstream model ID, and has highest priority.
- [ ] Runtime model, common-config profile model, Codex menu display name, and first menu mapping never influence test-target resolution.
- [ ] Single-provider and batch checks call the same resolution path and send the same model for equivalent state.
- [ ] The existing `testConfig.testModel` value is interpreted under the new rule without losing stored explicit targets.
- [ ] The separate-test-config switch continues to control timeout, prompt, thresholds, and retry only.
- [ ] The global Codex default test target is `gpt-5.6-sol@low` for new/default settings without rewriting explicit existing values.
- [ ] Existing protocol adapters, request bodies apart from the resolved model, retries, streaming checks, and result criteria remain unchanged.
- [ ] Local HTTP/mock tests cover Claude, Codex, Gemini, a GLM-only provider, blank fallback, explicit override, and single/batch parity without real network credentials.
- [ ] React tests cover always-visible input, persistence, and independence from the separate-config control.

## Blocked by

None - can start immediately
