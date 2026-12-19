# scm-sdk 0.9.1 release qualification

0.9.1 is a SemVer-compatible patch release addressing live wire-contract
findings surfaced during disposable end-to-end CRUD testing against an operator
tenant (58/58 operations passed with verified cleanup, PR #61):

- **`prisma_browser::BulkDeleteApplicationsRequest`:** serializes `ids` as
  `"appIds"` (`#[serde(rename = "appIds", alias = "ids")]`) to match live
  `POST /seb-api/v1/applications/bulk-delete`.
- **`prisma_browser::BrowserAssetUpload`:** adds typed optional fields for all
  6 live endpoint-specific asset ID keys (`backgroundImageId`, `browserIconId`,
  `companyLogoId`, `eulaId`, `pacFileId`, `webAppIconId`) and
  `BrowserAssetUpload::asset_id(&self) -> Option<&str>`.
- **`prisma_browser::UserRequestActionRequest` & `PublishDraftRequest`:** adds
  spec-aligned `admin_comment` (`adminComment`), `admin_bypass_timeframe`
  (`adminBypassTimeframe`), and `draft_update_time` (`draftUpdateTime`) with
  builders.
- **Docs (`docs/IAM.md`, `docs/PRISMA_BROWSER.md`):** documents live-verified
  IAM custom-role `name` path key & 20-character server limit, `/iam/v1/sso_users`
  404 observation, `BrowserAssetUpload::asset_id()`, and `appIds` bulk delete.

This document records the candidate qualification checks performed before
publication. **0.9.1 is published**; see [Published artifact](#published-artifact).

These are new manual checks on a Linux x86-64 development host. Old CI,
protected private-material, fleet, and historical live-service receipts remain
historical and are not relabeled. No production comparison values, tenant
stores, or credentials were committed or used in offline candidate checks.

## What was checked

Source commit `55a3b63ff9dcd690ead878b8e175cc7614e2d24c`.

| Platform | Evidence | Result |
| --- | --- | --- |
| Linux x86-64 | Native. Clean package checks on Rust 1.99.0 and 1.89.0 ([1.99.0](package-qualification-1.99.0.json), [1.89.0](package-qualification-1.89.0.json)) and [local matrix verification](local-verification.json) | Pass |
| Cross targets | Compile-only (no native transports) across `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `aarch64-apple-darwin`, and `x86_64-pc-windows-msvc` ([record](cross-targets.json)) | Pass |

[Platform record](platforms.json) records the per-target scope and boundaries.

Each clean package check packaged 330 files with identical file contents across
both toolchains: SHA-256
`8e90ef62a6b7616f95227968c6bdf7dbe70987a97f6e8cd2ddc1af1fa8bdcede` (`1,624,653`
bytes) with Cargo 1.99.0 and
`0ca8d47154276852782d96ddca79ed441d9a32770ba1460a57b58071f371fbdb` (`1,624,651`
bytes) with Cargo 1.89.0.

Also checked:

- **Publish dry run.** `cargo +1.99.0 publish -p scm-sdk --dry-run --locked`
  packaged 330 files (17.6 MiB uncompressed / 1.5 MiB compressed), verified and
  compiled cleanly, and stopped before upload ([output](publish-dry-run.txt)).
- **Delta.** [Delta from published 0.9.0](delta-from-0.9.0.json): 0 files
  added, 6 changed (only `src/prisma_browser/models_impl.rs` plus Cargo/README
  metadata), 0 removed, 324 unchanged. No external runtime crate dependency
  changed since 0.9.0.
- **Repository tests.** On `55a3b63`, all 10 affected contexts (`minimal`,
  `default`, `iam`, `prisma-browser`, `prisma-access` on both Rust 1.99.0 and
  1.89.0) passed in [local-verification.json](local-verification.json). Clean
  extracted package tests (`--lib --no-default-features`, `--lib --all-features`,
  `--examples`, `--doc`, all 9 offline examples, and external consumer probes)
  passed on both Rust 1.99.0 and Rust 1.89.0.
- **Readset.** `tools/current_readset.py --check`,
  `tools/current_source.py --static`, and `tools/test_current_source.py`
  (36/36) all pass.
- **Ad-hoc live developer end-to-end CRUD check (separate from offline receipts).**
  Using operator-supplied external credentials on 2026-12-19 (kept strictly
  outside Git and logs), a disposable live CRUD suite passed **58/58 operations
  with 0 failures** and verified clean post-run tenant state:
  - `shared::iam`: `custom_roles` (create/get/update/delete/404) and
    `service_accounts` (create with redacted `Secret`, get, update, `reset`
    rotation, delete, 404).
  - `prisma_browser` (draft-only, never published): `user_groups` CRUD +
    preview `list_members`, `device_groups` CRUD, `application_tags` CRUD +
    `bulk_update`, custom `applications` CRUD + `bulk_create` + `bulk_delete`
    (`appIds`), `application_groups` CRUD, all 4 policy planes section/rule
    CRUD + `patch_positions`, multipart `upload_pac_file` (`asset_id()`),
    `evidences` `list_recordings`/`list_screenshots`, and
    `configuration.discard` leaving `pending_changes == 0`.

## Not checked

- Private-material admission.
- Native macOS ARM64 and Windows x86-64 execution (compile-only cross-target
  checks only).
- No Forgejo Actions runner executed on the release pull request head.
- Live destructive/production operations (`configuration.publish`,
  `partial_publish`, real user/device actions, TSG/Subscription mutations,
  un-onboarded ZTNA/ADEM planes).

## Published artifact

[Registry verification](registry.json) establishes publication of scm-sdk 0.9.1
on 2026-12-19. The archive downloaded from crates.io matches the registry
checksum, SHA-256
`c10d72f449e6510c6c0f679fc3a9be983d015eedb1c03f6cedd11d3008be8cdf` (`1,624,654`
bytes). The annotated Goshawks tag `v0.9.1`
(`4f054eb44da4065f1f5003e7659a6c055e0dbb5a`) binds merge commit
`f00f6d44410ba800b14b7e622fb40b08c33877a9` of reviewed pull request #62; the
merge commit and reviewed PR head have the exact same tree
(`146e802cd59981b7c6736dc186ab5000fe4f5c10`).

[The final package](final-package-binding.json) was built from the merge commit
with Cargo 1.99.0. All 330 files match the qualified archives except
`.cargo_vcs_info.json`, which records the merge commit.
[Publish output](publish.txt).
