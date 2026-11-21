# ADR 0010: Remove BYOK Usage Query (Provider Quota Scripts)

## Status

Accepted (2026-09-19)

## Context

ADR 0009 removed token-usage statistics but deliberately kept the BYOK quota-query
feature: per-provider `usage_script` in `provider.meta`, the "配置用量查询" entry on
every provider card, `UsageScriptModal` (script editor + test), the card-mounted quota
footers (`UsageFooter`, `SubscriptionQuotaFooter`, `CopilotQuotaFooter`,
`CodexOauthQuotaFooter`), the `useUsageQuery` polling hook, the `testUsageScript`
command and `usage_script.rs` module, tray quota display, coding-plan auto-injection,
and the deeplink `usageScript` parameter that auto-wires a script into an imported
provider.

Product stance (ADR 0001, 小工具形态) values a lean surface. The quota-query feature is
dead weight: it carries a script DSL, polling, and four footer variants for information
that provider consoles show better. US decision: K Switch does not need any usage-query
capability.

## Decision

Remove the entire feature surface:

1. **Frontend UI**: 配置用量查询 buttons, `UsageScriptModal`, all four quota footers and
   their auto-polling (`useUsageQuery`), multi-plan expansion in `ProviderCard`, usage
   sections in provider add/edit forms, and related i18n keys.
2. **Frontend logic**: `lib/api/usage.ts`, `saveUsageScript`/`injectCodingPlanUsageScript`
   and other usage-script plumbing in hooks and configs.
3. **Backend**: `testUsageScript` command, `usage_script.rs` module, tray quota display
   paths keyed on `has_usage_script_enabled`.
4. **Kept for compatibility**: the deeplink `usageScript` parameter is still parsed
   (ignored after import, no longer written into `provider.meta`), and stored
   `meta.usage_script` values in existing databases are left untouched — no schema
   migration, no data loss, no re-activation path.

## Consequences

- Provider cards drop the inline usage/quota slot entirely; the card layout slot can be
  reused by other metadata (see pi card rewrite).
- Upstream backports touching quota scripts are excluded by policy (ADR 0002), same as
  ADR 0009.
- Existing databases keep dormant `meta.usage_script` JSON; it is inert and never read.

## Rejected alternatives

- **Also delete the deeplink parameter and the `meta.usage_script` field** — would
  require a persistence migration and would break old deeplink URLs for zero functional
  gain; the dormant field costs nothing.
- **Keep the feature enabled only for specific provider kinds** — re-opens maintenance
  surface for the exact templates we are retiring; the decision is feature-level, not
  per-kind.
