Status: done

## Parent

.docs/prd/2026-07-15-cc-switch-lite.md (User stories 142–149)

## What to build

Turn the branded shell into a restrained utility surface. Remove promotional welcome and partner marketing displays, replace the current About presentation with compact operational information, and retain every functional preset, API-key acquisition link, risk notice, upstream attribution, and MIT license reference.

## Acceptance criteria

- [x] The promotional first-run welcome no longer appears; the later migration workflow can own first-run decisions when applicable.
- [x] Partner star badges and discount/promotion copy cards are absent from provider creation and editing.
- [x] Provider presets remain available with their existing functional configuration.
- [x] “Get API Key” links retain existing upstream URLs and referral parameters.
- [x] The compact About view shows Lite version, upstream 3.15.0 base, repository attribution, MIT/license information, environment diagnostics, and necessary local paths.
- [x] Product website, upstream release-note, and updater controls are absent rather than presented as Lite-owned destinations.
- [x] Migration, proxy, WebDAV, model-test, and other functional safety notices remain visible.
- [x] Chinese, English, and Japanese copy describes Lite accurately without adding new marketing content.
- [x] Full-App integration tests prove the removed elements stay absent and retained operational elements remain usable.

## Blocked by

- `001-independent-lite-identity.md`

## Verification

- Full-App tests prove the promotional first-run dialog and update badge are absent while provider create/edit/switch workflows remain usable.
- About component and Full-App tests verify Lite version, upstream 3.15.0 base, MIT/repository attribution, environment diagnostics, local paths, and the absence of website, release-note, updater, or other upstream-owned actions.
- API-key component tests retain the existing acquisition URL and referral parameters without rendering promotional copy; provider preset regression tests remain green.
- Static searches and three-locale parity checks confirm removed marketing components/copy have no active entry while functional migration, proxy, WebDAV, and model-test notices remain in their owning views.
