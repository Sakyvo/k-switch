# ADR 0012: Built-in Curated Pi Model Profile Catalog Replaces the Image-veto List

## Status

Accepted (2026-09-29)。下表「拒绝在线目录」这一条分支已被 ADR 0015 取代（目录改为远端上游 + 内置种子兜底）；本文仍是表格格式、收录规则与匹配语义的权威。

## Context

`pi_new_model_defaults` wrote identical fallback initial values for every model (1M contextWindow / 131072 maxTokens / five-level identity `thinkingLevelMap`, image allowed) and kept only a five-entry exact-match image-veto list. CONTEXT.md (*Pi 模型初值*) and the pi PRD archived an expert ruling: "no capability-catalog prefill — always write the Pi model initial values and let the user adjust before saving."

That pure-fallback shape misfires against how pi itself consumes `thinkingLevelMap` (verified in pi's distributed chunks): **a level missing from the map is passed through verbatim to the upstream API**. For low/high/max-only models (kimi-k3, glm-5.3, deepseek-v4.x …) the identity map sends `medium`/`xhigh` raw and the provider answers with an error. Likewise a 1M contextWindow prefill for grok (500K) or practical gpt (272K) models is wrong out of the box.

## Decision

The fallback remains the base, but on top of it K Switch keeps a **Pi 模型画像目录** — a hand-curated, built-in difference table, stored as `src-tauri/pi-model-profiles.md` which is the single source of truth (`include_str!` at compile time; a parser test keeps it valid). An entry exists only for models that (a) were released in 2026 or later and (b) differ from the fallback in at least one of: contextWindow, maxTokens, thinkingLevelMap diff, image denial.

Matching semantics: case-insensitive substring against the model ID; when several keywords hit, the one whose occurrence starts **earliest in the input** wins (so `kimi-k3-glm-5.3` → `kimi-k3`); ties are broken by the **longer keyword** (the table is authored longer-first, so `glm-5.3-flash` outranks `glm-5.3`).

Token numbers are always multiples of 1024 to match the pi world's binary-K convention (272k → 278528; models.dev's decimal 500000 → 512000, etc.).

The old exact-match image-veto constant `PI_NO_IMAGE_MODEL_IDS` is deleted; image denial becomes a profile field. Per verified catalog data, `deepseek-v4-flash` and `minimax-m3` regain image support; `deepseek-v4-pro` joins the text-only set.

The row-level ↻ "reset to default" now resets to the model's **profile** values, not the global fallback.

Catalog content was researched 2026-09-24/28/29 against models.dev's structured dump plus vendor docs (z.ai API reference confirms glm-5.3 is low/high/max-only while glm-5.2 accepts all seven levels with server-side normalization — `low`/`medium`→`high`, `xhigh`→`max`, `none`/`minimal` skip thinking; the user additionally directs `low→none` for glm-5.2). gpt-5.4/5.5/5.6 contextWindow is curated to 278528 (272k) rather than the advertised ~1M, as the non-API path cannot use 1M.

## Considered Options

- **Keep pure fallback + image veto** (the archived expert ruling): superseded — pi's verbatim passthrough of unmapped thinking levels makes the identity map actively broken for low/high/max-only models, which the ruling predates.
- **Runtime-refresh from an online catalog** (models.dev and similar): rejected — reintroduces network dependence, churn, and third-party data quality into a disk-truth tool; the curated table is only refreshed when K Switch itself ships.
- **Catalog every known model**: rejected — pre-2026 models and entries identical to the fallback are excluded by design; the table is a difference table, not an encyclopedia.
- **Rust constant table + mirrored doc** (two heads): rejected — the markdown file alone is compiled into the binary; no drift surface.

## Consequences

- Adding or correcting a profile is a one-line edit to `src-tauri/pi-model-profiles.md`; parser/matcher unit tests fail the build on malformed rows.
- Unknown or stale models still receive the unchanged fallback values; missing entries are a data issue, not a bug.
- The frontend "add model" and remote-fetch paths both call the same `pi_new_model_defaults`, so profile prefill applies to both without frontend changes; only the ↻ reset semantics change.
- Terminology in CONTEXT.md (*Pi 模型初值*, *Pi 模型画像目录*) supersedes the earlier "no capability catalog" scenario answer.

## Amendment 2026-11-18 — Default row, diff-only rule repealed, alphabetical order

The original decision admitted an entry only when it differed from the fallback. That rule kept the fallback itself invisible in the user-facing *pi 模型默认填入表* and forced the table to omit legitimate rows. This amendment supersedes the affected sentences above:

- The catalog now starts with a `通用设置` row carrying the fallback values (contextWindow 1048576, maxTokens 131072, identity thinkingLevelMap, image allowed). It is an ordinary catalog row — not a display-only special case — and documents what every unmatched model receives.
- The "differs from the fallback" admission rule is repealed. Entries may now coincide with the fallback; `-` keeps meaning "use the fallback / identity". The curated 2026-or-later scope remains, so the table does not become an encyclopedia.
- Every row after `通用设置` is ordered by keyword ascending (ASCII). Matching stays order-independent: earliest occurrence in the input wins, ties go to the longer keyword.
- The About subpage draws a separator under the `通用设置` row.

Rationale: the table's job is to answer "what will `添加模型` prefill?", so the default must be visible and live in the same single source. The diff-only rule optimized for compactness at the cost of legibility. Alternatives that split the default into a separate block or synthesized it in the frontend were rejected as a second source of truth or a second rendering path.
