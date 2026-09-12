Status: done

## Parent

.docs/prd/2026-07-15-cc-switch-lite.md (User stories 21–28)

## What to build

Extend the migration tracer into a versioned, stable, read-only official source reader. Support every agreed official SQLite schema and legacy JSON, make multiple-source selection explicit, reject unknown future formats, and prove that a source changing during import causes a complete rollback without plaintext staging or secret-bearing diagnostics.

## Acceptance criteria

- [x] The source reader recognizes official SQLite schemas v1 through v11 through explicit logical adapters.
- [x] Legacy official `config.json` is recognized and mapped through the same normalized migration representation.
- [x] A schema newer than v11 is refused read-only with its version and safe source metadata, without guessing fields.
- [x] Multiple official sources with user data are listed for explicit selection and are never automatically merged.
- [x] SQLite is read through a stable read transaction rather than copied as a database file.
- [x] External settings, OAuth-store candidates, and Skill inputs are fingerprinted before and after reading.
- [x] Any database or external-source change before commit aborts the entire migration, leaves Lite empty, and recommends closing official CC Switch before retry.
- [x] Lite never locks, terminates, writes, renames, or archives an official source.
- [x] No SQL dump, credential JSON export, or other plaintext migration staging file is created.
- [x] Errors, logs, and migration reports contain source/version/field-path metadata only and never fixture secret values.
- [x] Table-driven integration fixtures cover v1–v11, legacy JSON, future rejection, multiple-source choice, concurrent mutation, rollback, and retry.

## Blocked by

- `013-first-run-migration-tracer.md`
