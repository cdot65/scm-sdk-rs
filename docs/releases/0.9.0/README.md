# scm-sdk 0.9.0 release qualification

0.9.0 completes the shared SCM IAM plane (`IamClient`, service accounts with
secret rotation, users, roles, custom roles, permissions, permission sets, and
OAuth `userinfo`), adds shared SCM Tenancy (`shared::tenancy`) and Subscription
(`shared::subscription`), extends `scm_sdk::prisma_access` with ZTNA Connector
v2.0 (37 ops) and ADEM Telemetry v2 (13 ops), and adds top-level
`scm_sdk::prisma_browser` covering 100% (79 paths / 126 operations) of Palo
Alto Networks' pinned `PaloAltoNetworks/pan.dev` (`fdd6556`)
`PrismaAccess-Browser-Management-latest.yaml` specification (`/seb-api/v1/*`).

This document records the candidate qualification checks performed before
publication. **0.9.0 is published**; see [Published artifact](#published-artifact).

These are new manual checks on a Linux x86-64 development host. Old CI,
protected private-material, fleet, and historical live-service receipts remain
historical and are not relabeled. No production comparison values, tenant
stores, or credentials were committed or used in offline candidate checks.

## What changed

- **Complete Shared SCM IAM (`scm_sdk::shared::iam`, feature `iam` / `models-iam`):**
  Pinned `pan.dev` (`fdd6556`) `scm/iam/*` and `scm/auth/AuthService.yaml`
  contracts; added unified `IamClient` facade (and `AIGatewayClient::iam()`),
  `IamServiceAccountsClient` (CRUD + `Secret` rotation), `IamUsersClient`,
  `IamRolesClient`, `IamCustomRolesClient`, `IamPermissionsClient`,
  `IamPermissionSetsClient`, `OAuthUserInfoClient`, typed
  `IamAccessPolicy::inherited_from`, `custom_role_id`,
  `assign_scope_for_tenant`, and Bearer + OAuth auth compatibility (PR #53).
- **Shared SCM Tenancy & Subscription (`shared::tenancy`, `shared::subscription`):**
  Pinned `scm/tenancy/*` and `scm/subscription/*` contracts; added
  `TenantServiceGroupsClient` (TSG CRUD, hierarchy, ancestors, children) and
  `InstancesClient` / `LicensesClient` (onboard, list, get, update, deboard,
  license inventory) plus `docs/TENANCY_AND_SUBSCRIPTION.md` (PR #54).
- **Prisma Access ZTNA Connector v2.0 & ADEM Telemetry v2 (`prisma_access::ztna`, `prisma_access::adem`):**
  Pinned `access/ztna/*` and `access/adem/*` contracts; added `ZtnaClient`
  (37 ops) and `AdemClient` (13 ops) with explicit SASE opt-in on
  `PrismaAccessClient` (`ztna()` / `ztna_at()`, `adem()` / `adem_at()`) (PR #55).
- **Prisma Access Browser (`scm_sdk::prisma_browser`, feature `prisma-browser` / `models-prisma-browser`):**
  Pinned `prisma-browser/PrismaAccess-Browser-Management-latest.yaml`; added
  `PrismaBrowserClient` (and `PrismaAccessClient::browser()` / `browser_at()`)
  with all 13 subclients covering 79 paths / 126 operations, auto-attached
  `x-prisma-browser-preview` headers, bounded multipart `BinaryFile` asset
  uploads, `text/plain` `export_to_terraform`, `docs/PRISMA_BROWSER.md`, and full
  offline contract suite (PR #57).

## What was checked

Source commit `5e3f8bb058608cdf60bcae792437a60c3ad316b8`.

| Platform | Evidence | Result |
| --- | --- | --- |
| Linux x86-64 | Native. Clean package checks on Rust 1.99.0 and 1.89.0 ([1.99.0](package-qualification-1.99.0.json), [1.89.0](package-qualification-1.89.0.json)) and [local matrix verification](local-verification.json) | Pass |
| Cross targets | Compile-only (no native transports) across `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `aarch64-apple-darwin`, and `x86_64-pc-windows-msvc` including `iam`, `tenancy`, `subscription`, `prisma-access`, `prisma-browser`, and `strata` ([record](cross-targets.json)) | Pass |

[Platform record](platforms.json) records the per-target scope and boundaries.

Each clean package check packaged 330 files with identical file contents across
both toolchains: SHA-256
`9b28cb1ea027a9ac2c7e6982c2b132d6d8600c415b44f212c3979312a3a9b4d0` (`1,623,929`
bytes) with Cargo 1.99.0 and
`23bf564a716026c2edf9a311351bd3819591b166e3dd37217059b55324a3107a` (`1,623,926`
bytes) with Cargo 1.89.0.

Also checked:

- **Publish dry run.** `cargo +1.99.0 publish -p scm-sdk --dry-run --locked`
  packaged 330 files (17.5 MiB uncompressed / 1.5 MiB compressed), verified and
  compiled cleanly, and stopped before upload ([output](publish-dry-run.txt)).
- **Delta.** [Delta from published 0.8.0](delta-from-0.8.0.json): 9 files
  added, 15 changed, 0 removed, 306 unchanged. No external runtime crate
  dependency changed since 0.8.0.
- **Repository tests.** On `5e3f8bb`, all 16 contexts (`minimal`, `default`,
  `iam`, `tenancy`, `subscription`, `prisma-access`, `prisma-browser`, `strata`
  on both Rust 1.99.0 and 1.89.0, including executing `prisma_access` and
  `strata_config` examples) passed in
  [local-verification.json](local-verification.json). Clean extracted package
  tests (`--lib --no-default-features`, `--lib --all-features`, `--examples`,
  `--doc`, all 9 offline examples, and external consumer probes) passed on both
  Rust 1.99.0 and Rust 1.89.0. Full 8-context `models` and `all` matrix also
  passed on PR #57 (`6d6c9c3`).
- **Readset.** `tools/current_readset.py --check`,
  `tools/current_source.py --static`, and `tools/test_current_source.py`
  (36/36) all pass.
- **Ad-hoc live developer read-only smoke checks (separate from offline receipts).**
  Using operator-supplied external credentials on 2026-12-19 (kept strictly
  outside the repo and logs), read-only Rust SDK verification probes passed:
  - 19/19 probes across extended `shared::iam`, `shared::tenancy`,
    `shared::subscription`, and `prisma_access::ztna` (clean `424` on
    un-onboarded ZTNA tenant) on PR #55.
  - 23/23 probes across `prisma_browser` (`/seb-api/v1/*`, including automatic
    `x-prisma-browser-preview` headers, `applications.get`,
    `application_groups.get`, all 4 policy plane overviews, `export_to_terraform`
    HCL output, and `PrismaAccessClient::browser()`) on PR #57.

## Not checked

- Private-material admission.
- Native macOS ARM64 and Windows x86-64 execution (only compile-only
  cross-target checks were run for those targets on 0.9.0).
- No Forgejo Actions runner executed on the release pull request head.

## Published artifact

[Registry verification](registry.json) establishes publication of scm-sdk 0.9.0
on 2026-12-19. The archive downloaded from crates.io matches the registry
checksum, SHA-256
`c4f7662afa1fbb931ecd7cbaeb6f4411afb1ab175fed4d198a5af80dcb5315fc` (`1,623,927`
bytes). The annotated Goshawks tag `v0.9.0`
(`d70db39cea1c2c648bb18e943fcf1094b044bf7d`) binds merge commit
`74e85cc3e6d42ac4b08321bb017c48c300a717b9` of reviewed pull request #58; the
merge commit and reviewed PR head have the exact same tree
(`2a5432723d1169acd334b2770aa8ed22ecd80603`).

[The final package](final-package-binding.json) was built from the merge commit
with Cargo 1.99.0. All 330 files match the qualified archives except
`.cargo_vcs_info.json`, which records the merge commit.
[Publish output](publish.txt).
