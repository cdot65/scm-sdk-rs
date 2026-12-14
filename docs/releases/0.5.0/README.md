# scm-sdk 0.5.0 release qualification

0.5.0 adds `x-workspace-id` workspace selection (defaulting to
`workspace_default`) across workspace-scoped AIRS management resource clients
and adds `ExceptionPatternsClient` (`POST /v1/mgmt/exceptionpattern`).
**0.5.0 is published**; see [Published artifact](#published-artifact). The
sections before it are the candidate record made before publication.

These are new manual checks on development hosts. Old CI, protected
private-material, fleet and live-service receipts remain historical and are not
relabeled. No production comparison values, tenant stores or credentials were
used.

## What changed

- Workspace-scoped AIRS management resource clients (`ProfilesClient`,
  `TopicsClient`, `ApiKeysClient`, `CustomerAppsClient`, `ScanLogsClient`, and
  `ExceptionPatternsClient`) always send `x-workspace-id`, defaulting to
  `DEFAULT_WORKSPACE_ID` (`"workspace_default"`). `ManagementClient` and each
  scoped subclient expose `with_workspace(&str) -> Result<Self>`,
  `with_default_workspace() -> Self`, and `workspace_id() -> &str`.
- Unscoped management clients (`DashboardClient`, `DeploymentProfilesClient`,
  legacy `DlpProfilesClient`, `OAuthManagementClient`, and canonical
  `DlpClient`) never send `x-workspace-id`, even when constructed from a
  workspace-scoped `ManagementClient`.
- Added `ExceptionPatternsClient` (`ManagementClient::exception_patterns()`)
  implementing `POST /v1/mgmt/exceptionpattern`, together with redacted,
  lossless `CreateExceptionPatternRequest` and `ExceptionPattern` models (also
  exported under `airs::management::models` when `models-management` is
  enabled).

## What was checked

Source commit `ae8fddafa2a883a6fb934f6ea6e354e22fd424b2`.

| Platform | Evidence | Result |
| --- | --- | --- |
| Linux x86-64 | Native. Clean package checks on Rust 1.99.0 and 1.89.0 ([1.99.0](package-qualification-1.99.0.json), [1.89.0](package-qualification-1.89.0.json)) and [24 check contexts](local-verification.json) | Pass |
| macOS ARM64 | Native. Eight check contexts (`all`, `default`, `minimal`, `management` on `1.99.0` and `1.89.0`) and both clean package checks, from a fresh clone | Pass; archives byte-identical to Linux |
| Windows x86-64 (MSVC) | Native, Windows Server 2022. `cargo test` with all, default and no features on Rust 1.99.0, all features on 1.89.0, plus Clippy and the `spec_adoption` and `directional_profiles` offline examples | Pass: 599 tests with all features on each toolchain |
| Windows x86-64 (GNU) | Windows PE32+ executables run under Wine 11.23: 39 test programs, 567 tests | Pass |

[Platform record](platforms.json) has the per-run detail and what each kind of
evidence does and does not show.

Each clean package check ran 151 library tests with no default features, 232
with all features, 16 doctests, seven offline examples inside the extracted
archive, the frozen export probes from a separate consumer crate, and the same
seven examples from that consumer. The archives from the two toolchains contain
197 files with identical contents: SHA-256
`099e2a1108f407236385eb71e2a0ad844d1da82fddb55d23641bf131d4b6c8b7` (`1,295,253`
bytes) with Cargo 1.99.0 and
`91fe616cee0cf84f556f0610ee5b7fbfbe1637e74a35f490256495b38e5c2584` (`1,295,255`
bytes) with Cargo 1.89.0.

Also checked:

- **Dependencies.** `scripts/check-dependencies.py` passes against fresh RustSec
  advisory database revision `65a1036c9f9dd0462391d097dc7c0933d33e7e65` with
  pinned `cargo-audit 0.22.2` and `cargo-deny 0.20.2` across 206 resolved
  packages ([receipt](dependency-policy.json)). No external crate dependency
  changed since 0.4.0.
- **Cross targets.** `scripts/check-cross.py` passes compile-only qualification
  for all four targets (`x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`,
  `aarch64-apple-darwin`, `x86_64-pc-windows-msvc`) ([record](cross-targets.json)).
- **Publish dry run.** `cargo +1.99.0 publish -p scm-sdk --dry-run --locked`
  packaged 197 files, verified and compiled cleanly, and stopped before upload
  ([output](publish-dry-run.txt)).
- **Delta.** [Delta from published 0.4.0](delta-from-0.4.0.json): 2 files added
  (`src/airs/management/exception_pattern_models.rs`,
  `src/airs/management/exception_patterns.rs`), 11 changed, 0 removed, 184
  unchanged.
- **Repository tests.** All 24 Linux check contexts pass (`1.89.0`: `all`,
  `default`, `dlp`, `gateway`, `management`, `minimal`, `model-security`,
  `red-team`, `scan`; `1.99.0`: `agentguard`, `all`, `default`, `dlp`,
  `gateway`, `iam`, `management`, `minimal`, `model-security`, `models`,
  `native-probes`, `realtime`, `red-team`, `scan`, `ws-transport`). 600 Rust
  tests pass with all features on both Rust 1.99.0 and Rust 1.89.0 (+8 new
  contract tests over 0.4.0: 5 in `management_workspace_contracts.rs` and 3 in
  `exception_patterns_contracts.rs`); 272 tests pass under `management` on both
  toolchains.
- **Contracts and readset.** `tools/verify-contracts.py`,
  `tools/current_readset.py --check`, `tools/current_source.py --static`, and
  `tools/test_current_source.py` (36/36) all pass.

## Not checked

- Private-material admission and live tenants.
- On Windows, `scripts/check-rust.py` and `scripts/check-package.py` were not
  run because the host has no Git or Python; `cargo` was run directly, without
  the rustfmt and rustdoc steps.
- No Forgejo Actions runner executed on the release pull request head; all
  qualification checks were run natively on development hosts.

## Published artifact

[Registry verification](registry.json) establishes publication of scm-sdk 0.5.0
on 2026-12-14. The archive downloaded from crates.io is byte-identical to the
uploaded package, SHA-256
`0e0379f4982402842f632fcee2cce8abc6c009cf9b56facbc9f53d53d66538f4`, and the
registry reports the same checksum. The annotated Goshawks tag `v0.5.0` binds
source `483f5ce29b91da94e866e6b1164cc7657e7a4d0f`, the merge of the reviewed
pull request head `17f94c4239ce40fe3a48daa691df3f81c8d5760c`; the two have the
same tree.

[The final package](final-package-binding.json) was built from the merge commit
with Cargo 1.99.0. All 197 files match the qualified archives except
`.cargo_vcs_info.json`, which records the commit. [Publish output](publish.txt).
