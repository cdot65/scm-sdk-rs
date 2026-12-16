---
title: Provisioning Workflows
---

The SDK provides two bounded workspace provisioning workflows that share the same
stage-level recovery semantics (`ProvisionStage`, `ProvisionScopeState`,
`ProvisionWorkspaceState`, `ProvisionCleanup`):

1. **`WorkspaceServiceClient::provision`** *(added in 0.7.0 — recommended for
   SCM-managed Prisma AIRS tenants)* orchestrates the 4-step workflow across IAM
   and the Workspace Service:
   1. Create an IAM scope (`POST /iam/v1/scopes`), or reuse a caller-owned scope
      when `WorkspaceProvisionOptions::existing_scope` is `true`.
   2. Create a workspace via the Workspace Service
      (`POST /airs/workspace/v1/workspaces`, omitting `x-tsg-id`). Live Workspace
      Service leaves `scope.resources` empty even after the workspace reaches
      `status: "active"`, so explicit Step 3 binding is required.
   3. Bind the created workspace UUID to the IAM scope
      (`PUT /iam/v1/scopes/{name}` with `resource_type: "airs_workspace"` and
      `resource_id: workspace.id`) and verify the returned binding receipt.
   4. Optionally assign principals/roles to the scope
      (`POST /iam/v1/access_policies` with `prn:<tsg_id>::::<scope_name>`) for
      each `WorkspaceScopeRoleAssignment` in
      `WorkspaceProvisionRequest::role_assignments`.
2. **`AIGatewayWorkspacesClient::provision`** orchestrates the 3-step Gateway
   admin-plane sequence (`POST /iam/v1/scopes` -> `POST /ai_gw/admin/v2/workspaces`
   -> `PUT /iam/v1/scopes/{name}` binding `resource_type: "airs_workspace"` and
   `workspace.id`). Note that SCM-managed tenants reject direct Gateway
   admin-plane workspace mutations with HTTP 403 (`AB03`); use
   `WorkspaceServiceClient::provision` on those tenants.

## Wiring IAM and endpoints

`AIGatewayClient::workspace_service(endpoint)` (using
`DEFAULT_WORKSPACE_SERVICE_ENDPOINT`,
`https://api.sase.paloaltonetworks.com/airs/workspace/v1`) attaches the facade's
admitted `IamScopesClient` and `IamAccessPoliciesClient` automatically. A
standalone `WorkspaceServiceClient::new(client)` requires
`.with_iam_endpoint(admitted_iam_endpoint)` before calling `provision`. Similarly,
`AIGatewayClient::workspaces()` inherits IAM automatically while a standalone
`AIGatewayWorkspacesClient::new(...)` requires `.with_iam_endpoint(...)`.

```rust,no_run
use scm_sdk::{
    Endpoint, Result,
    airs::gateway::{
        AIGatewayClient, DEFAULT_WORKSPACE_SERVICE_ENDPOINT,
        WorkspaceProvisionOptions, WorkspaceProvisionRequest,
    },
};

async fn provision_workspace(gateway: &AIGatewayClient) -> Result<()> {
    let ws_ep = Endpoint::parse(DEFAULT_WORKSPACE_SERVICE_ENDPOINT)?;
    let req = WorkspaceProvisionRequest::new("Team Workspace")
        .with_description("Provisioned via scm-sdk")
        .with_role_assignment("user@example.com", "superuser")
        .with_role_assignment("auditor@example.com", "view_only_admin");
    let _result = gateway
        .workspace_service(ws_ep)?
        .provision(&req, &WorkspaceProvisionOptions::default(), None)
        .await
        .map_err(|err| err.error().clone())?;
    Ok(())
}
```

All derived clients retain the caller's OAuth identity, destination policy,
transport, cancellation session, and concurrency limiter. Complete scope,
workspace, and access-policy inputs are validated locally before authentication
or the first mutation (`ProvisionStage::Preflight`, `RemoteOutcome::NotSent`).

Both request types (`WorkspaceProvisionRequest` and
`GatewayWorkspaceProvisionRequest`) accept an optional `scope_name`. Omission
generates `ws_<normalized-name>_<six random characters>` using fallible
operating-system entropy and unbiased alphabet selection. An explicit name must
pass `validate_scope_name`. `existing_scope: true` requires an explicit
`scope_name`, skips Step 1, and never deletes the reused scope.

One absolute `RequestOptions` deadline and cancellation token cover every step
and any cleanup. Mutations (`POST`, `PUT`, `DELETE`) are never automatically
replayed, including when retries are configured. Existing scope descriptions,
resources, and resource metadata survive Step 3's additive binding.

## Recovery facts

### `WorkspaceServiceClient::provision`

Success returns `WorkspaceProvisionResult { scope, workspace, scope_created, access_policies }`.

Failure returns `WorkspaceProvisionError`. `error()` exposes the safe underlying
SDK error; `recovery()` exposes explicit, bounded reconciliation facts:

| Fact | Meaning |
| --- | --- |
| `stage` | `Preflight`, `CreateScope`, `CreateWorkspace`, `BindWorkspace`, or `AssignAccessPolicies` |
| `scope_name` / `scope_state` | Name plus existing/created/unknown/deleted certainty |
| `workspace_outcome` / `workspace_state` | Workspace create outcome and not-created/unknown/created certainty |
| `workspace` | Workspace Service creation receipt when one was received |
| `scope` | Bound IAM scope receipt when Step 3 succeeded before a Step 4 failure |
| `access_policies` | Confirmed access policies created before a later assignment failed |
| `failed_assignment_index` | Zero-based index of the failing `role_assignments` entry in Step 4 |
| `cleanup` / `cleanup_error` | Whether owned-scope deletion succeeded or failed |

### `AIGatewayWorkspacesClient::provision`

Success returns `GatewayWorkspaceProvisionResult { scope, workspace, scope_created }`.
Failure returns `ProvisionError` with `ProvisionRecovery { stage, scope_name,
scope_state, workspace_outcome, workspace_state, workspace, cleanup, cleanup_error }`.

### Rollback and reconciliation rules

- **Redaction:** Recovery structs, errors, and model bodies redact identifiers,
  principals, and payloads in ordinary `Debug`/`Display`. Values remain available
  through explicit field getters for application-owned reconciliation.
- **Definite workspace rejection:** Only a newly created IAM scope is eligible
  for automatic `DELETE /iam/v1/scopes/{name}` when Step 2 fails with a definite
  rejection or never-sent outcome. Cleanup uses the remaining original deadline;
  its failure never replaces the original error.
- **Uncertain workspace creation:** An ambiguous Step 2 failure (transport error,
  5xx, timeout, decode error, or mismatched receipt) retains the scope so a
  potentially created workspace is never orphaned.
- **No workspace deletion on Workspace Service:** Controlled live probing
  confirmed that `DELETE /airs/workspace/v1/workspaces/{id}` returns HTTP 405
  (`METHOD_NOT_ALLOWED`) and Gateway admin `DELETE /ai_gw/admin/v2/workspaces/{slug}`
  returns HTTP 403 (`AB03`) on SCM-managed tenants. Once Step 2 confirms a
  workspace, the SDK never attempts to delete the workspace or its IAM scope.
- **Step 3 or Step 4 failure:** A binding failure retains the confirmed workspace
  receipt so callers can finish with
  `IamScopesClient::bind_workspace(scope_name, &workspace.id, options)`. A
  partial Step 4 failure retains the confirmed `scope`, `workspace`, and any
  already-created `access_policies`, along with `failed_assignment_index`, so
  callers can resume remaining assignments via
  `IamAccessPoliciesClient::assign_scope`.

## Evidence

- **Offline contracts:** `gateway_provision_contracts.rs` independently asserts
  both `WorkspaceServiceClient::provision` (Steps 1–4, exact origins and
  `x-tsg-id` header handling, generated/reused scopes, rollback, ambiguity,
  binding verification, partial Step 4 recovery, redaction, preflight validation,
  cancellation, and shared deadlines) and `AIGatewayWorkspacesClient::provision`.
- **Controlled live check:** Live probing against disposable test resources
  confirmed Steps 1 -> 2 -> 3 -> 4 end-to-end (`POST /iam/v1/scopes`,
  `POST /airs/workspace/v1/workspaces`, `PUT` + `GET /iam/v1/scopes/{name}` with
  `resource_type: "airs_workspace"` and workspace UUID, and `access_policies`
  CRUD for `superuser` and `view_only_admin`), plus unbinding and scope deletion.
