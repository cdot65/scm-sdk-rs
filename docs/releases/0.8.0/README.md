# scm-sdk 0.8.0 release qualification

0.8.0 adds top-level `scm_sdk::prisma_access` (18 services across Deployment,
Mobile Agent, and Insights) and `scm_sdk::strata` (75 services + Commit/Jobs
across Operations, Setup, Objects, Security, Identity, Network, and Incidents)
delivering 100% 1:1 service parity (93/93 services + Commit/Jobs) with pinned
PyPI `pan-scm-sdk 0.15.1` (Apache-2.0), cross-checked against pinned official
`PaloAltoNetworks/pan.dev` OpenAPI contracts (`contracts/vendor/pan-dev/fdd6556/`).
It also adds caller-managed bearer-token authentication
(`Authentication::Bearer`, `ClientBuilder::bearer_token`), deterministic offline
Rust model generation across all 10 domains, offline runnable examples, and
live-verified wire-compatibility fixes (`ApplicationResponseModel.risk`
string-or-int decoding and optional `InsightsResponseHeader.query_input`).

This document records the candidate qualification checks performed before
publication. **0.8.0 is published**; see [Published artifact](#published-artifact).

These are new manual checks on a Linux x86-64 development host. Old CI,
protected private-material, fleet, and historical live-service receipts remain
historical and are not relabeled. No production comparison values, tenant
stores, or credentials were committed or used in offline candidate checks.

## What changed

- **Authentication & shared SCM config:** Added `auth::Authentication::Bearer`,
  `ClientBuilder::bearer_token`, `AuthKind::Strata`, shared `scm_config`
  primitives (`Container`, `ListOptions`, `ListPage`, `Rulebase`,
  `MoveDestination`, `RuleMoveRequest`, `JobPollOptions`), and granular Cargo
  features (`prisma-access`, `prisma-access-*`, `strata`, `strata-*`,
  `models-prisma-access*`, `models-strata*`).
- **Prisma Access (`scm_sdk::prisma_access`, 18 services):** Added
  `PrismaAccessClient` with explicit SASE host opt-in (`with_sase_endpoint` /
  `with_sase_client`) preserving caller `DestinationPolicy`, covering
  `deployment` (6), `mobile_agent` (11), and `insights` (`AlertsClient` +
  generic `query_resource`).
- **Strata Cloud Manager (`scm_sdk::strata`, 75 services + Commit/Jobs):**
  Added `StrataClient` with top-level `commit`, `commit_and_wait`, `list_jobs`,
  `get_job_status`, and `wait_for_job`, covering `operations` (`OperationsClient`,
  `LocalConfigClient`, `DeviceOperationsClient`), `setup` (5), `objects` (19),
  `security` (12, with `?position=pre|post` and `POST /{id}:move` on all 4 rule
  clients), `identity` (6), `network` (30, including `QosRuleClient::move_rule`
  and `NatRuleClient` `?position=pre|post`), and `incidents` (1).
- **Live wire-compatibility refinements:** `ApplicationResponseModel.risk`
  accepts both JSON integers and base-10 numeric strings while preserving
  `pub risk: i64`; `InsightsResponseHeader.query_input` is modeled as
  `Patch<TypedMap<JsonValue>>` to handle omitted `header.queryInput` on
  unfiltered Insights v3.0 queries.
- **Examples & tooling:** Added offline examples `examples/prisma_access.rs`
  and `examples/strata_config.rs`, stdlib-only model generator
  `tools/generate_scm_models.py`, and 93/93 parity verifier
  `tools/verify_pan_scm_sdk_parity.py`.

## What was checked

Source commit `ca26bf6ff8016b58e3d7cb41f06e555a551d60cc`.

| Platform | Evidence | Result |
| --- | --- | --- |
| Linux x86-64 | Native. Clean package checks on Rust 1.99.0 and 1.89.0 ([1.99.0](package-qualification-1.99.0.json), [1.89.0](package-qualification-1.89.0.json)) and [local matrix verification](local-verification.json) | Pass |
| Cross targets | Compile-only (no native transports) across `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `aarch64-apple-darwin`, and `x86_64-pc-windows-msvc` including `prisma-access` and `strata` ([record](cross-targets.json)) | Pass |

[Platform record](platforms.json) records the per-target scope and boundaries.

Each clean package check packaged 321 files with identical file contents across
both toolchains: SHA-256
`d4eedc4bc4df44705a90da3eaba75b4f63545663d1c19c264579dcbdb9038e30` (`1,586,810`
bytes) with Cargo 1.99.0 and
`51bfe9ae9d776c136dee0fc1d38eaf142720952bcd47823539f973c232289475` (`1,586,809`
bytes) with Cargo 1.89.0.

Also checked:

- **Publish dry run.** `cargo +1.99.0 publish -p scm-sdk --dry-run --locked`
  packaged 321 files (17.3 MiB uncompressed / 1.5 MiB compressed), verified and
  compiled cleanly, and stopped before upload ([output](publish-dry-run.txt)).
- **Delta.** [Delta from published 0.7.0](delta-from-0.7.0.json): 122 files
  added, 11 changed, 0 removed, 188 unchanged. No external runtime crate
  dependency changed since 0.7.0.
- **Repository tests.** On `ca26bf6`, all 10 contexts (`minimal`, `default`,
  `prisma-access`, `strata`, `models` on both Rust 1.99.0 and 1.89.0, including
  executing `prisma_access` and `strata_config` examples) passed in
  [local-verification.json](local-verification.json). Clean extracted package
  tests (`--lib --no-default-features`, `--lib --all-features`, `--examples`,
  `--doc`, all 9 offline examples, and external consumer probes) passed on both
  Rust 1.99.0 and Rust 1.89.0. Full 12-context matrix (including `1.99.0:all`
  and `1.89.0:all`) also passed on PR #44 prior to the two-field wire fix, and
  `serde_json/arbitrary_precision` regression tests passed on PR #46.
- **Parity & generator checks.** `python3 tools/verify_pan_scm_sdk_parity.py`
  verified 93/93 services (100.0%) + Commit/Jobs;
  `python3 tools/generate_scm_models.py --all --check` passed across all 10
  domains (`test_generate_scm_models.py`: 10/10).
- **Readset.** `tools/current_readset.py --check`,
  `tools/current_source.py --static`, and `tools/test_current_source.py`
  (36/36) all pass.
- **Ad-hoc live developer smoke check (separate from offline receipts).**
  Using operator-supplied external credentials on 2026-12-19 (kept strictly
  outside the repo and logs), read-only live smoke probes verified ~80 Strata
  Cloud Manager and Prisma Access endpoints (including `applications.list` and
  unfiltered `alerts.list()` after PR #46), and disposable no-commit CRUD
  lifecycles (`create` -> `get` -> `update` -> `fetch` -> `delete` -> `404`
  verify-gone) passed across `Tag`, `Address`, `IkeCryptoProfile`,
  `SecurityRule` (including `move_rule` `POST /{id}:move`), and `NatRule`
  (`DELETE` without `?position=`) — 31/31 operations with full cleanup.

## Not checked

- Private-material admission.
- Native macOS ARM64 and Windows x86-64 execution (only compile-only
  cross-target checks were run for those targets on 0.8.0).
- No Forgejo Actions runner executed on the release pull request head.

## Published artifact

[Registry verification](registry.json) establishes publication of scm-sdk 0.8.0
on 2026-12-19. The archive downloaded from crates.io matches the registry
checksum, SHA-256
`9f3b62de670a5a6b19b455a42904cdebd757173a05cef3bfde9334d87b05df58` (`1,586,812`
bytes). The annotated Goshawks tag `v0.8.0`
(`477eec8a8118d91a065f280289642ae6f609bd5c`) binds merge commit
`5f3575a660f30753d61fbc638872dbb994b9325e` of reviewed pull request #47; the
merge commit and reviewed PR head have the exact same tree
(`9cbb310d8b867aafb3b2996749429ffd650ded91`).

[The final package](final-package-binding.json) was built from the merge commit
with Cargo 1.99.0. All 321 files match the qualified archives except
`.cargo_vcs_info.json`, which records the merge commit.
[Publish output](publish.txt).
