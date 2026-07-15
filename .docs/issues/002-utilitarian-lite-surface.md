Status: open

## Parent

.docs/prd/2026-07-15-cc-switch-lite.md (User stories 142–149)

## What to build

Turn the branded shell into a restrained utility surface. Remove promotional welcome and partner marketing displays, replace the current About presentation with compact operational information, and retain every functional preset, API-key acquisition link, risk notice, upstream attribution, and MIT license reference.

## Acceptance criteria

- [ ] The promotional first-run welcome no longer appears; the later migration workflow can own first-run decisions when applicable.
- [ ] Partner star badges and discount/promotion copy cards are absent from provider creation and editing.
- [ ] Provider presets remain available with their existing functional configuration.
- [ ] “Get API Key” links retain existing upstream URLs and referral parameters.
- [ ] The compact About view shows Lite version, upstream 3.15.0 base, repository attribution, MIT/license information, environment diagnostics, and necessary local paths.
- [ ] Product website, upstream release-note, and updater controls are absent rather than presented as Lite-owned destinations.
- [ ] Migration, proxy, WebDAV, model-test, and other functional safety notices remain visible.
- [ ] Chinese, English, and Japanese copy describes Lite accurately without adding new marketing content.
- [ ] Full-App integration tests prove the removed elements stay absent and retained operational elements remain usable.

## Blocked by

- `001-independent-lite-identity.md`
