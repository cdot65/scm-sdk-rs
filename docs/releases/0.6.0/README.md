# scm-sdk 0.6.0 release qualification

0.6.0 adds `shared::iam::IamAccessPoliciesClient` (`/iam/v1/access_policies`),
scope and tenant PRN helpers, typed redacted access-policy models, and
`AIGatewayClient::iam_access_policies()`. It also tidies `README.md`,
`AGENTS.md`, and `CLAUDE.md`. **0.6.0 is published**; see
[Published artifact](#published-artifact). The sections before it are the
candidate record made before publication.

These are new manual checks on a Linux x86-64 development host. Old CI,
protected private-material, fleet, and historical live-service receipts remain
historical and are not relabeled. No production comparison values, tenant
stores, or credentials were committed or used in offline candidate checks.

## What changed

- Added `shared::iam::IamAccessPoliciesClient` implementing `list`
  (`GET /access_policies` with optional `role` and `principal` filters), `get`
  (`GET /access_policies/{id}`), `create` (`POST /access_policies`),
  `assign_scope` (formats `prn:<tsg_id>::::<scope_name>` from OAuth
  `AuthContext` and calls `create`), and `delete` (`DELETE /access_policies/{id}`).
- Added `shared::iam::scope_resource_prn`, `shared::iam::tenant_resource_prn`,
  and `shared::iam::validate_access_policy_id`.
- Added typed redacted models `IamAccessPolicyCreateRequest`,
  `IamAccessPolicyListOptions`, `IamAccessPolicy`, and
  `IamAccessPolicyListResponse`, exported under both `shared::iam` (`iam`) and
  `shared::iam::models` (`models-iam` / `models`).
- Added `airs::gateway::AIGatewayClient::iam_access_policies()` sharing the
  admitted IAM endpoint and OAuth identity alongside `iam_scopes()`.
- Tidied `README.md`, `AGENTS.md`, and `CLAUDE.md`.

## What was checked

Source commit `791a732d6c723164ad26936d1bb40683a3aaeb8f`.

| Platform | Evidence | Result |
| --- | --- | --- |
| Linux x86-64 | Native. Clean package checks on Rust 1.99.0 and 1.89.0 ([1.99.0](package-qualification-1.99.0.json), [1.89.0](package-qualification-1.89.0.json)) and [9 check contexts](local-verification.json) | Pass |
| Cross targets | Compile-only (no native transports) across `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `aarch64-apple-darwin`, and `x86_64-pc-windows-msvc` ([record](cross-targets.json)) | Pass |

[Platform record](platforms.json) records the per-target scope and boundaries.

Each clean package check packaged 199 files with identical contents across both
toolchains: SHA-256
`4040a88fa8aa9556f4f264bc807866ea83fc3b730fbf64ef61fd11b2ce69a3fc` (`1,297,640`
bytes) with Cargo 1.99.0 and
`e7443013b038004936c1baf5f6fa706da0cf0ed19fe69f8f2b2810d68b351e50` (`1,297,638`
bytes) with Cargo 1.89.0.

Also checked:

- **Publish dry run.** `cargo +1.99.0 publish -p scm-sdk --dry-run --locked`
  packaged 199 files, verified and compiled cleanly, and stopped before upload
  ([output](publish-dry-run.txt)).
- **Delta.** [Delta from published 0.5.0](delta-from-0.5.0.json): 2 files added
  (`src/shared/iam/access_policies.rs`,
  `src/shared/iam/access_policy_models.rs`), 8 changed, 0 removed, 189
  unchanged. No external crate dependency changed since 0.5.0.
- **Repository tests.** All 9 Linux check contexts pass (`1.99.0`: `default`,
  `minimal`, `models`, `iam`, `gateway`, `all`; `1.89.0`: `iam`, `gateway`,
  `all`), plus standalone `models-iam` clippy (`-D warnings`) on both
  toolchains. 619 Rust tests pass with all features on both Rust 1.99.0 and
  Rust 1.89.0; 211 tests pass under `iam`.
- **Readset.** `tools/current_readset.py --check`, `tools/current_source.py --static`,
  and `tools/test_current_source.py` (36/36) all pass.
- **Interactive live IAM check (separate from offline receipts).** Using
  operator-supplied external credentials on 2026-12-15 (kept strictly in memory
  outside the repo), `IamScopesClient` (`list`, `create`, `get`, `delete`) and
  `IamAccessPoliciesClient` (`list` unfiltered and filtered by `role`+`principal`,
  `assign_scope` for an existing user account as both `superuser` and
  `view_only_admin`, `get`, and `delete`) succeeded against
  `https://api.apps.paloaltonetworks.com/iam/v1` with full disposable-resource
  cleanup.

## Not checked

- Private-material admission.
- Native macOS ARM64 and Windows x86-64 execution (only compile-only
  cross-target checks were run for those targets on 0.6.0).
- No Forgejo Actions runner executed on the release pull request head.

## Published artifact

[Registry verification](registry.json) establishes publication of scm-sdk 0.6.0
on 2026-12-15. The archive downloaded from crates.io is byte-identical to the
uploaded package, SHA-256
`1271ba91ce7a73aa1b7c4904170879f2d777f16a2b037106abe0e771a4ba5a1c` (`1,297,638`
bytes), and the registry reports the same checksum. The annotated Goshawks tag
`v0.6.0` (`20f2292c89dec1430223f8516e1f9a7e86509fc3`) binds merge commit
`4da516be8f76b77c487592137b536487247bc7d8` of reviewed pull request #18 head
`404ea5a9661df4aad976017ea2924df2e8ca1db3`; the two have the exact same tree
(`374e4c13803153a80ba557ced4bc97215a8d8603`).

[The final package](final-package-binding.json) was built from the merge commit
with Cargo 1.99.0. All 199 files match the qualified archives except
`.cargo_vcs_info.json`, which records the merge commit.
[Publish output](publish.txt).
