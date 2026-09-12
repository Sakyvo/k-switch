Status: review

## Parent

.docs/prd/2026-07-31-disk-truth-and-layered-configuration.md

## What to build

Retire Lite's private Skill master copy and its storage-location setting so the shared Skill location becomes the only shared home, discovered like any application directory. On first run, retarget any application Skill link still pointing at a CC Switch master — the official instance's or a previous Lite one — by copying that content into the shared Skill location and repointing the link. Never convert a link into a copy to work around a failure.

## Acceptance criteria

- [x] The Skill storage location setting is removed and the Lite-private master directory is no longer used.
- [x] The shared Skill location participates in discovery as an ordinary, publicly visible location.
- [x] On first run, application Skill links pointing at a CC Switch master have their content copied into the shared Skill location and the link repointed there.
- [x] Links already resolving to the shared Skill location are left unchanged.
- [x] Plain skill directories inside an application are left unchanged.
- [x] The originating master content is preserved rather than deleted, so the official instance keeps working.
- [x] A name already present in the shared Skill location with different content is kept as a separate variant and the application link is left as is.
- [x] The retarget runs atomically and rolls back completely on failure.
- [x] When a link cannot be created, the item is left exactly as it was and is never converted to a copy.
- [x] Such an item is marked as still depending on an external master and offers a retry action.
- [x] The routine records completion and does not run again automatically.
- [x] Backend tests cover the retarget, the already-correct case, plain directories, name collision, and rollback.
- [x] A backend test covers the link-creation-denied path, following the existing convention of skipping the symbolic-link assertion where the platform denies the privilege.
- [x] Frontend tests cover the external-master marker and its retry entry point.
- [x] User-visible strings ship in Chinese, English, and Japanese.
- [x] No API key, token, or account value appears in logs, interface text, or error details.

## Blocked by

- `016-skill-disk-discovery.md`
- `019-explicit-distribution.md`
