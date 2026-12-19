---
title: Identity and Access
---

`shared::iam::IamScopesClient` owns the canonical SCM scope API and
`shared::iam::IamAccessPoliciesClient` owns the canonical SCM IAM access-policy
API (distinct from the Portkey control-plane `airs::gateway::AccessPoliciesClient`).
Enable `iam` and configure the client's endpoint explicitly, including `/iam/v1`.
The frozen default service is `https://api.apps.paloaltonetworks.com/iam/v1`; the SDK does
not infer another origin from an AIRS endpoint. An endpoint selected with
`Client::with_endpoint` must already be admitted by the caller's policy.

The constructor requires SCM OAuth and derives `x-tsg-id` from the provider's
immutable tenant identity. It retains that provider, the destination policy,
transport, cancellation session, and concurrency limiter. No caller header can
replace tenant or authentication fields. IAM requires a tenant administrator;
workspace-scoped authorization does not establish access to these resources.

| Method | Contract |
| --- | --- |
| `list` | `GET /scopes`; return observed `count` and `items`, including unknown response fields |
| `get` | `GET /scopes/{name}`; the display ID `name:tsg` is not a path key |
| `create` | `POST /scopes`; omitted description/resources become `""`/`[]`; unset resource `metadata` stays omitted |
| `update` | `PUT /scopes/{name}`; full replacement with path name repeated in body; unset resource `metadata` stays omitted |
| `bind_workspace` | Read, preserve existing bindings/metadata, append one missing `airs_workspace` UUID binding, then replace |
| `bind_resource` | Read, preserve existing bindings/metadata, append one missing `(resource_type, resource_id)` binding, then replace |
| `unbind_workspace` | Read, remove an `airs_workspace` UUID binding while preserving other bindings/metadata, then replace |
| `unbind_resource` | Read, remove a `(resource_type, resource_id)` binding while preserving other bindings/metadata, then replace |
| `delete` | `DELETE /scopes/{name}`; deletes the scope (404/405 remains an explicit service rejection) |

Names used as path keys follow the frozen grammar
`[A-Za-z0-9_][A-Za-z0-9_.-]*`, within the shared identifier bound. Create retains
the frozen request schema's nonempty body-name rule. Since **0.7.0**, unset
resource `metadata` remains omitted on writes (matching live SCM scope
responses), while explicitly provided `metadata` arrays are preserved verbatim.
Create-input extension fields are ignored because the helper constructs an
explicit write body. Resource-input extensions remain subject to the strict
write schema.

`update` clears resources when they are omitted. Since **0.7.0**,
`bind_workspace` and `unbind_workspace` target
`IamScopeResourceType::AirsWorkspace` (`"airs_workspace"`) with a workspace UUID
(such as `Workspace.id` from `WorkspaceServiceClient` or
`GatewayWorkspaceCreateResponse.id`). Live SCM rejects legacy
`resource_type: "workspace"` (`HTTP 400: invalid resource_type: workspace`) and
rejects non-UUID values such as Gateway slugs (`ws-...`) for `"airs_workspace"`.
Accordingly, `bind_workspace`, `unbind_workspace`, and `bind_resource` /
`unbind_resource` (when `resource_type == "airs_workspace"`) validate UUID
syntax locally before authentication or dispatch (`ErrorKind::Validation`,
`RemoteOutcome::NotSent`). For other or future resource types, pass
`IamScopeResourceType::Custom(...)` or a non-blank string to `bind_resource` /
`unbind_resource`. `IamScopeResourceType` is exported from both `shared::iam`
and `shared::iam::models` with redacted `Debug` formatting.

`bind_workspace` and `bind_resource` preserve known resource bindings and
metadata and do not append an identical `(resource_type, resource_id)` binding
twice. Unrecognized response resource fields are not copied into the strict
write schema.

Both read-modify-write steps share one absolute deadline and cancellation token. Reads
permit bounded safe retries; POST, PUT, and DELETE do not automatically replay,
including a PUT whose intended result is idempotent. Cancellation or failure
after dispatch can leave the remote mutation outcome unknown. Inspect server
state before deciding whether to repeat a write. Binding and unbinding are
read-modify-write workflows without an upstream transaction or conditional write;
concurrent writers can overwrite each other's changes.

Controlled live checks against disposable scopes confirmed `GET`, `POST`,
`PUT` (`resource_type: "airs_workspace"` + UUID as well as empty
`resources: []`), and `DELETE /iam/v1/scopes/{name}`; automated rollback still
avoids assuming deletion succeeded if a tenant rejects `DELETE`.

## IAM access policies

Since **0.6.0**, `shared::iam::IamAccessPoliciesClient` (also available via
`AIGatewayClient::iam_access_policies()`) manages role assignments for users and
service accounts against tenant or scope PRNs under `/iam/v1/access_policies`.
It shares the same SCM OAuth authentication plane and `x-tsg-id` tenant header
derivation as `IamScopesClient`.

| Method | Contract |
| --- | --- |
| `list` | `GET /access_policies` with optional `role` and `principal` query filters |
| `get` | `GET /access_policies/{id}` |
| `create` | `POST /access_policies` with `principal`, `role`, and `resource` PRN |
| `assign_scope` | Format `prn:<tsg_id>::::<scope_name>` from OAuth `AuthContext` and call `create` |
| `delete` | `DELETE /access_policies/{id}` |

Use `scope_resource_prn(tsg_id, scope_name)` or
`IamAccessPolicyCreateRequest::for_scope` for named scopes
(`prn:<tsg_id>::::<scope_name>`), and `tenant_resource_prn(tsg_id)` or
`IamAccessPolicyCreateRequest::for_tenant` for tenant-root assignments
(`prn:<tsg_id>::::`). `validate_access_policy_id` validates path identifiers
before authentication or dispatch.

```rust,no_run
use scm_sdk::{
    Client, Result,
    shared::iam::IamAccessPoliciesClient,
};

async fn assign_user_to_scope(oauth_iam_client: Client) -> Result<()> {
    let policies = IamAccessPoliciesClient::new(oauth_iam_client)?;
    let _assigned = policies
        .assign_scope("user@example.com", "view_only_admin", "ws_team_a1b2c3", None)
        .await?;
    Ok(())
}
```

Models (`IamAccessPolicyCreateRequest`, `IamAccessPolicyListOptions`,
`IamAccessPolicy`, `IamAccessPolicyListResponse`) are exported under both
`shared::iam` (with `iam`) and `shared::iam::models` (with `models-iam` or
`models`). Responses preserve omission, explicit `null`, unknown fields, and
unfamiliar future field types losslessly via `Optional`, `Patch`, and
`Extensions`; all request, option, and response types redact ordinary `Debug`
formatting. Reads permit bounded safe retries; `create`, `assign_scope`, and
`delete` never replay automatically and retain `RemoteOutcome::Unknown` on
ambiguous failures.

## Complete SCM IAM client (`IamClient`, added in 0.9.0)

Since **0.9.0**, `shared::iam::IamClient` (also accessible via
`AIGatewayClient::iam()`) unifies the full SCM IAM plane backed by pinned
`pan.dev` (`fdd6556`) `scm/iam/*` and `scm/auth/AuthService.yaml` OpenAPI
specifications on `DEFAULT_SASE_IAM_ENDPOINT` (`https://api.sase.paloaltonetworks.com/iam/v1`)
or `DEFAULT_IAM_ENDPOINT` (`https://api.apps.paloaltonetworks.com/iam/v1`),
accepting either SCM OAuth2 or caller-managed bearer tokens:

| Subclient | Accessor on `IamClient` | Coverage |
| --- | --- | --- |
| `IamScopesClient` | `iam.scopes()` | Scope CRUD + `bind_workspace` / `bind_resource` / `unbind_*` |
| `IamAccessPoliciesClient` | `iam.access_policies()` | Access policies CRUD + `assign_scope`, `assign_scope_for_tenant`, `custom_role_id`, typed `inherited_from` |
| `IamServiceAccountsClient` | `iam.service_accounts()` | Service account CRUD + secret rotation returning `Secret` |
| `IamUsersClient` | `iam.users()` | User listing, lookup, and management |
| `IamRolesClient` | `iam.roles()` | Built-in role catalog (`list`, `get`) |
| `IamCustomRolesClient` | `iam.custom_roles()` | Custom role CRUD (path key is role `name`; live SCM enforces `<= 20` characters on `name`) |
| `IamPermissionsClient` | `iam.permissions()` | Permission catalog (`list` with service filter, `get`) |
| `IamPermissionSetsClient` | `iam.permission_sets()` | Permission set catalog (`list`, `get`) |
| `OAuthUserInfoClient` | `iam.userinfo(auth_ep)?` | `GET /oauth2/userinfo` against explicitly admitted `DEFAULT_AUTH_ENDPOINT` |

Note: live checks on `api.sase` and `api.apps` returned `404` for
`GET /iam/v1/sso_users`; `IamUsersClient` implements the documented
`UserAccounts.yaml` contract while surfacing non-2xx statuses explicitly.

See also [Tenancy & Subscription](/shared/tenancy-subscription) for the sibling
shared SCM Tenancy Service Group and Subscription/Licensing planes.

## Management token administration

`airs::management::OAuthManagementClient` administers application tokens using
the management endpoint and SCM OAuth bearer authentication. It omits `x-tsg-id`
as the frozen management client does, while keeping the same provider identity
and shared resources. These operations do not alter the service-token cache.

`get_access_token` sends the generated `ClientIdAndCustomerApp` body to
`POST /v1/mgmt/oauth/client_credential/accesstoken`. `GetTokenOptions` optionally
adds `tokenTtlInterval` and `tokenTtlUnit` query values. Intervals use finite
numbers with JavaScript-compatible decimal formatting; units and permitted
ranges remain service-defined. The generated `Oauth2Token` result preserves
unknown response fields and redacts ordinary formatting. Its token data is
available through explicit field access.

`invalidate_token` takes `&Secret`, sends the same body to
`POST /v1/mgmt/oauth/invalidateToken`, and encodes the token as query data. The
response is a JSON string confirmation. Arbitrary text or another JSON type
produces a sanitized decode error. Both POST operations prohibit automatic
replay after an uncertain failure. Models, options, requests, clients, and errors
omit token values from ordinary formatting; callers own any explicit API data
they choose to log.
