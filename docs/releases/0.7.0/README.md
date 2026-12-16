# scm-sdk 0.7.0 release qualification

0.7.0 fixes IAM scope-to-workspace binding to match the verified live SCM
`PUT /iam/v1/scopes/{name}` wire contract (`resource_type: "airs_workspace"` +
workspace UUID, omitting unset resource `metadata`), adds `IamScopeResourceType`
and `bind_resource` / `unbind_workspace` / `unbind_resource`, aligns
`AIGatewayWorkspacesClient::provision` to bind `workspace.id`, and adds a
first-class 4-step `WorkspaceServiceClient::provision` workflow with stage-level
recovery and safe rollback.

These are new manual checks on a Linux x86-64 development host. Old CI,
protected private-material, fleet, and historical live-service receipts remain
historical and are not relabeled. No production comparison values, tenant
stores, or credentials were committed or used in offline candidate checks.

## What changed

- **Breaking (`shared::iam`):** `IamScopesClient::bind_workspace(name, workspace_id, options)`
  now binds `resource_type: "airs_workspace"` and validates `workspace_id` as a
  UUID locally before authentication or dispatch (`ErrorKind::Validation`,
  `RemoteOutcome::NotSent`). Legacy `"workspace"` bindings and Gateway slugs
  (`ws-...`) are rejected by live SCM (`HTTP 400`).
- **Wire fidelity (`shared::iam`):** `IamScopesClient::create` and `update`
  preserve unset resource `metadata` as omitted on the wire instead of injecting
  `"metadata": []`, while preserving explicit `metadata` arrays verbatim.
- **Added (`shared::iam`):** `IamScopeResourceType` (`AirsWorkspace`,
  `Custom(String)`), `bind_resource`, `unbind_workspace`, and `unbind_resource`.
- **Added (`airs::gateway`):** `DEFAULT_WORKSPACE_SERVICE_ENDPOINT`,
  `WorkspaceServiceClient::with_iam_endpoint`, automatic IAM scope +
  access-policy wiring on `AIGatewayClient::workspace_service(endpoint)`, and
  4-step `WorkspaceServiceClient::provision` (`WorkspaceProvisionRequest`,
  `WorkspaceScopeRoleAssignment`, `WorkspaceProvisionOptions`,
  `WorkspaceProvisionResult`, `WorkspaceProvisionRecovery`,
  `WorkspaceProvisionError`, `ProvisionStage::AssignAccessPolicies`).
- **Aligned (`airs::gateway`):** `AIGatewayWorkspacesClient::provision` passes
  `workspace.id` (UUID) instead of `workspace.slug` to `bind_workspace` and
  verifies the returned binding receipt.

## What was checked

Source commit `c52404d79d1b889617d6232d3529cac6f899affd`.

| Platform | Evidence | Result |
| --- | --- | --- |
| Linux x86-64 | Native. Clean package checks on Rust 1.99.0 and 1.89.0 ([1.99.0](package-qualification-1.99.0.json), [1.89.0](package-qualification-1.89.0.json)) and [local matrix verification](local-verification.json) | Pass |
| Cross targets | Compile-only (no native transports) across `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `aarch64-apple-darwin`, and `x86_64-pc-windows-msvc` ([record](cross-targets.json)) | Pass |

[Platform record](platforms.json) records the per-target scope and boundaries.

Each clean package check packaged 199 files with identical contents across both
toolchains: SHA-256
`ee378e60fec78ff356420a45e34465c23b79189e5ae556d7df521900cfbda1ed` (`1,301,429`
bytes) with Cargo 1.99.0 and
`1633a194dd59752977651a044558aad1eff9e17269b10108548d55b28da4445f` (`1,301,425`
bytes) with Cargo 1.89.0.

Also checked:

- **Publish dry run.** `cargo +1.99.0 publish -p scm-sdk --dry-run --locked`
  packaged 199 files, verified and compiled cleanly, and stopped before upload
  ([output](publish-dry-run.txt)).
- **Delta.** [Delta from published 0.6.0](delta-from-0.6.0.json): 0 files added,
  11 changed, 0 removed, 188 unchanged. No external crate dependency changed
  since 0.6.0.
- **Repository tests.** On PR #22 (`d5a2fdd`, identical Rust implementation),
  all 6 `iam` / `gateway` / `all` check contexts passed on both Rust 1.99.0 and
  Rust 1.89.0 alongside standalone `models-iam` clippy (`-D warnings`). On
  `c52404d`, `minimal`, `default`, `models`, and `iam` (both toolchains) passed
  in [local-verification.json](local-verification.json), and clean extracted
  package tests passed on both Rust 1.99.0 and Rust 1.89.0.
- **Readset.** `tools/current_readset.py --check`, `tools/current_source.py --static`,
  and `tools/test_current_source.py` (36/36) all pass.
- **Interactive live IAM + Workspace Service check (separate from offline receipts).**
  Using operator-supplied external credentials on 2026-12-16 (kept strictly in
  memory outside the repo), live probing confirmed the `PUT /iam/v1/scopes/{name}`
  contract (`resource_type: "airs_workspace"` + UUID), verified Steps 1 -> 2 ->
  3 -> 4 end-to-end (`POST /iam/v1/scopes`, `POST /airs/workspace/v1/workspaces`,
  `PUT` + `GET /iam/v1/scopes/{name}`, and `POST`/`GET`/filtered `GET`/`DELETE`
  `/iam/v1/access_policies` for `superuser` and `view_only_admin`), and verified
  the patched `IamScopesClient::bind_workspace` and `unbind_workspace` against
  disposable scopes.

## Not checked

- Private-material admission.
- Native macOS ARM64 and Windows x86-64 execution (only compile-only
  cross-target checks were run for those targets on 0.7.0).
- No Forgejo Actions runner executed on the release pull request head.
