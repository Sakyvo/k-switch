Status: done

## Parent

None - follow-up to release 1.0.1 and the global product-delivery revision rule.

## What to build

Align K Switch's user-selected base version 1.0.1 and its three successful installer deliveries with project revision `1.0.1+3`, then deliver changed current sources as `1.0.1+4`. Preserve the original unsuffixed installer and delivered `+3`, and ensure Tauri app/NSIS use the same full version. Update the contract and delivery helper so all official output locations share the project/base-version sequence and retain earlier revisions.

## Acceptance criteria

- [x] The previously delivered `+3` artifact remains untouched; all current source/version metadata agrees on `1.0.1+4`.
- [x] The K Switch contract documents the three prior 1.0.1 installer deliveries (`+1`, `+2`, `+3`), old-file handling and next revision `+5` after the current `+4` delivery.
- [x] The pre-existing `K Switch_1.0.1_x64-setup.exe` is preserved byte-for-byte outside `!delivery/`, with SHA-256 `2c655ce6176c7cd7933c06d0c96295f6bda3c56f9ddb3947e0b7b4a466c8c0c6`.
- [x] Final source-aligned release build metadata identifies `1.0.1+4`, and its NSIS output name includes the product and full revision.
- [x] Final `!delivery/app/` and `!delivery/installer/` provenance and hashes verify; delivered `+3` and current `+4` coexist, while the unsuffixed installer is archived.
- [x] Installer refresh retains prior revisions and provenance; changed bytes under a delivered revision filename are rejected without changing files or manifest.
- [x] Relevant identity/release checks pass without changing unrelated pre-existing project edits; no Git commit or push is made.

## Verification record

- Previous delivered `+3` package and original unsuffixed installer are preserved byte-for-byte; neither is relabelled.
- `package.json`, `Cargo.toml`, `Cargo.lock`, and Tauri config are `1.0.1+4`; Cargo metadata confirms this version.
- Source-aligned release completed from current inputs: PE ProductVersion `1.0.1+4`, installer `K Switch_1.0.1+4_x64-setup.exe` ProductVersion `1.0.1+4`.
- `!delivery/installer/` retains `+3` and `+4`, each with provenance and unchanged SHA-256: `7547e6608667542a23809cac426894e1de01858f809dc60fbd8dbfac97638e5d` and `9a4dc6a38fdf083b22a6b4235863ada36c5a1a66b3cb28beb64d274c754efe00`. The unsuffixed legacy copy is `.target/legacy-installer/K Switch_1.0.1_x64-setup.exe`, SHA-256 `2c655ce6176c7cd7933c06d0c96295f6bda3c56f9ddb3947e0b7b4a466c8c0c6`.
- Both manifest source fingerprints equal current fingerprint `ec3d1fa877bacc2fecf1c5ea337ea491e51633ff4c50c9b8de388292d39772d9`; `scripts/verify.ps1` passes.
- Identity test 12/12 passes. Delivery fixture passes revision retention, provenance, and same-filename changed-content rejection. Prettier, PowerShell AST parsing, and diff checks pass.
- Three skill mirrors (tdd 6 files, migrate-target-layout 7, agents-md-init 10) are recursively SHA-256 identical to sources. Seventeen active build-output contracts scanned; no same-version overwrite clauses remain.
- No commit or push. Existing `.target/cargo` is ~57 GiB; the release reused it and created no second cache. Report budget before future cache creation or clean.

## Blocked by

None - can start immediately.
