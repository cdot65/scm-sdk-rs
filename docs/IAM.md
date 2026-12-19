# Shared IAM scopes, access policies, and management OAuth

`shared::iam::IamClient` is the unified facade for the canonical Strata Cloud
Manager IAM plane (`/iam/v1/*`), exposing `scopes()`, `access_policies()`,
`service_accounts()`, `users()`, `roles()`, `custom_roles()`, `permissions()`,
`permission_sets()`, and `userinfo(auth_endpoint)`. Individual clients
(`IamScopesClient`, `IamAccessPoliciesClient`, `IamServiceAccountsClient`,
`IamUsersClient`, `IamRolesClient`, `IamCustomRolesClient`,
`IamPermissionsClient`, `IamPermissionSetsClient`, and `OAuthUserInfoClient`)
are also constructible directly.

Enable `iam` and configure the client's endpoint explicitly, including `/iam/v1`.
The frozen default service is `https://api.apps.paloaltonetworks.com/iam/v1`
(`constants::DEFAULT_IAM_ENDPOINT`), and `shared::iam::DEFAULT_SASE_IAM_ENDPOINT`
(`https://api.sase.paloaltonetworks.com/iam/v1`) is equivalent on the wire; the
SDK never infers another origin from an AIRS or Strata endpoint. An endpoint
selected with `Client::with_endpoint` must already be admitted by the caller's
policy.

Constructors accept either SCM OAuth2 (automatically deriving `x-tsg-id` from
the provider's immutable tenant identity) or a caller-managed bearer token
(`ClientBuilder::bearer_token`, omitting `x-tsg-id`). They retain the caller's
destination policy, transport, cancellation session, and concurrency limiter. No
caller header can replace tenant or authentication fields. IAM requires a tenant
administrator; workspace-scoped authorization does not establish access to these
resources.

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
the frozen request schema's nonempty body-name rule. Unset resource `metadata`
remains omitted on writes (matching live SCM scope responses), while explicitly
provided `metadata` arrays are preserved verbatim. Create-input extension
fields are ignored because the helper constructs an explicit write body.
Resource-input extensions remain subject to the strict write schema.

`update` clears resources when they are omitted. `bind_workspace` and
`unbind_workspace` target `IamScopeResourceType::AirsWorkspace` (`"airs_workspace"`)
with a workspace UUID (such as `Workspace.id` from `WorkspaceServiceClient` or
`GatewayWorkspaceCreateResponse.id`). Live SCM rejects legacy
`resource_type: "workspace"` (`HTTP 400: invalid resource_type: workspace`) and
rejects non-UUID values such as Gateway slugs (`ws-...`) for `"airs_workspace"`.
Accordingly, `bind_workspace`, `unbind_workspace`, and `bind_resource` /
`unbind_resource` (when `resource_type == "airs_workspace"`) validate UUID syntax
locally before authentication or network dispatch (`ErrorKind::Validation`,
`RemoteOutcome::NotSent`). For other or future resource types, pass
`IamScopeResourceType::Custom(...)` or a non-blank string to `bind_resource` /
`unbind_resource`. `IamScopeResourceType` is exported from both `shared::iam`
and `shared::iam::models` with redacted `Debug` formatting.

`bind_workspace` and `bind_resource` preserve known resource bindings and
metadata and do not append an identical `(resource_type, resource_id)` binding
twice. As in the baseline helper, they still send the `PUT` when the binding
already exists. Unrecognized response resource fields are not copied into the
strict write schema.

Both read-modify-write steps share one absolute deadline and cancellation token. Reads
permit bounded safe retries; POST, PUT, and DELETE do not automatically replay,
including a PUT whose intended result is idempotent. Cancellation or failure
after dispatch can leave the remote mutation outcome unknown. Inspect server
state before deciding whether to repeat a write. Binding and unbinding are
read-modify-write workflows without an upstream transaction or conditional write;
concurrent writers can overwrite each other's changes.

Independent credential-free contract tests in `crates/scm-sdk/tests/iam_contracts.rs`
cover all scope methods, exact paths/headers/bodies, omitted vs. explicit metadata,
additive binding and idempotent unbinding, typed/custom resource types, deadlines,
cancellation, validation before authentication, sanitized failures, and mutation
replay prevention. Controlled live verification on disposable test scopes confirmed
`GET`, `POST`, `PUT` (`resource_type: "airs_workspace"` + UUID, as well as empty
`resources: []`), and `DELETE /iam/v1/scopes/{name}`; automated rollback still avoids
assuming deletion succeeded if a tenant rejects `DELETE`.

## IAM access policies

`shared::iam::IamAccessPoliciesClient` (also available from
`AIGatewayClient::iam_access_policies()`) manages role assignments for users and
service accounts against tenant or scope PRNs under `/iam/v1/access_policies`.
It uses the same SCM OAuth authentication plane and `x-tsg-id` tenant header
derivation as `IamScopesClient`.

| Method | Contract |
| --- | --- |
| `list` | `GET /access_policies` with optional `role` and `principal` query filters |
| `get` | `GET /access_policies/{id}` |
| `create` | `POST /access_policies` with `principal`, `role`, and `resource` PRN |
| `assign_scope` | Format `prn:<tsg_id>::::<scope_name>` from OAuth `AuthContext` and call `create` |
| `assign_scope_for_tenant` | Format `prn:<tsg_id>::::<scope_name>` from an explicit `tsg_id` (works with Bearer tokens too) and call `create` |
| `delete` | `DELETE /access_policies/{id}` |

Use `scope_resource_prn(tsg_id, scope_name)` or `IamAccessPolicyCreateRequest::for_scope`
for named scopes (`prn:<tsg_id>::::<scope_name>`), `tenant_resource_prn(tsg_id)` or
`IamAccessPolicyCreateRequest::for_tenant` for tenant-root assignments
(`prn:<tsg_id>::::`), and `custom_role_id(name, tsg_id)` (`<name>:<tsg_id>`) when
assigning a custom role. `IamAccessPolicy::inherited_from` exposes the lowest-level
TSG owning an inherited access policy. `validate_access_policy_id` validates path
identifiers before authentication or dispatch.

> **SSO user account note:** Per Palo Alto `AccessPolicies.yaml`, assigning an
> access policy to an email address unknown to SCM creates an IAM tracking record
> without creating a Palo Alto Networks SSO login account. Use `IamUsersClient`
> (`/iam/v1/sso_users`) when verifying or registering SSO login profiles.

Models (`IamAccessPolicyCreateRequest`, `IamAccessPolicyListOptions`,
`IamAccessPolicy`, `IamAccessPolicyListResponse`) are exported under both
`shared::iam` (with `iam`) and `shared::iam::models` (with `models-iam` or `models`).
Responses preserve omission, explicit `null`, unknown fields, and unfamiliar future
field types losslessly via `Optional`, `Patch`, and `Extensions`; all request, option,
and response types redact ordinary `Debug` formatting. Reads permit bounded safe
retries; `create`, `assign_scope`, `assign_scope_for_tenant`, and `delete` never
replay automatically and retain `RemoteOutcome::Unknown` on ambiguous transport or
decode failures. Duplicate-policy 409 rejections return `RemoteOutcome::Rejected`
with the raw response body sanitized.

Offline synthetic contract tests live in
`crates/scm-sdk/tests/iam_access_policies_contracts.rs`. Controlled live
verification against disposable test scopes confirmed `POST /access_policies`
(via `assign_scope` for both `superuser` and `view_only_admin`),
`GET /access_policies/{id}`, filtered `GET /access_policies`, and
`DELETE /access_policies/{id}`.

## Full `pan.dev` `scm/iam` surface & wire audit

Auditing all seven pinned `PaloAltoNetworks/pan.dev` (`fdd6556`) IAM OpenAPI
specs (`AccessPolicies.yaml`, `ServiceAccounts.yaml`, `UserAccounts.yaml`,
`Roles.yaml`, `CustomRoles.yaml`, `Permissions.yaml`, `PermissionSets.yaml`) plus
`AuthService.yaml` against live SCM responses produced the following complete
client surface under `scm_sdk::shared::iam` (and `AIGatewayClient::iam()`):

| Client | Routes | Operations |
| --- | --- | --- |
| `IamScopesClient` | `/scopes`, `/scopes/{name}` | `list`, `get`, `create`, `update`, `bind_workspace`, `bind_resource`, `unbind_workspace`, `unbind_resource`, `delete` |
| `IamAccessPoliciesClient` | `/access_policies`, `/access_policies/{id}` | `list`, `get`, `create`, `assign_scope`, `assign_scope_for_tenant`, `delete` |
| `IamServiceAccountsClient` | `/service_accounts`, `/service_accounts/{id}`, `.../operations/reset` | `list`, `get`, `create`, `update`, `reset` (rotates `Secret`), `delete` |
| `IamUsersClient` | `/sso_users` | `verify(email)`, `create` |
| `IamRolesClient` | `/roles`, `/roles/{name}` | `list`, `get` |
| `IamCustomRolesClient` | `/custom_roles`, `/custom_roles/{name}` | `list`, `get`, `create`, `update`, `delete` |
| `IamPermissionsClient` | `/permissions`, `/permissions/{name}` | `list(&IamPermissionListOptions)`, `get` |
| `IamPermissionSetsClient` | `/permission_sets`, `/permission_sets/{name}` | `list`, `get` |
| `OAuthUserInfoClient` | `/auth/v1/oauth2/userinfo` (on `DEFAULT_AUTH_ENDPOINT`) | `get` |

### Live-observed `pan.dev` spec drifts handled automatically

1. **`GET /iam/v1/service_accounts` envelope:** `ServiceAccounts.yaml` declares a
   raw JSON array, whereas live SCM returns `{"count": N, "items": [...]}` with
   extra `type` and `inherited_from` fields. `IamServiceAccountListResponse`
   decodes both shapes, and `IamServiceAccount::client_secret` wraps one-time
   secrets from `create`/`reset` in `Secret` (zeroized on drop, redacted in `Debug`).
2. **`GET /iam/v1/permissions` `access_types` casing:** `Permissions.yaml` defines
   `accessTypes` in its schema property while live SCM (and the spec example)
   returns snake_case `access_types`. `IamPermission` accepts both keys.
3. **`GET /iam/v1/roles` permission-set grants:** `IamPermissionSetAccess` accepts
   live plural `access_types: [...]` and spec-example singular `access_type: "..."`.
   Large catalog responses (`GET /iam/v1/roles` ~2.3 MiB, `GET /iam/v1/permissions`
   ~1.9 MiB, `GET /iam/v1/permission_sets` ~1.7 MiB) fit comfortably inside the
   SDK's 8 MiB default `Limits::max_response_bytes`.
4. **`GET /iam/v1/sso_users`:** Live read-only checks on `api.sase` and `api.apps`
   returned `404 page not found` for an unknown probe email; `IamUsersClient`
   implements the documented `UserAccounts.yaml` contract while surfacing
   non-2xx statuses explicitly.
5. **Custom roles (`IamCustomRolesClient`):** Live CRUD checks confirmed that
   `GET`/`PUT`/`DELETE /iam/v1/custom_roles/{name}` take the custom role's
   `name` (not display ID `name:tsg_id`), and live SCM enforces a 20-character
   maximum on `name` during `POST /iam/v1/custom_roles`.
6. **Undocumented live IAM routes:** Querying `GET /iam/v1/permissions?service=iam`
   reveals additional tenant-level routes not yet published in `pan.dev` OpenAPI
   specs (`federation_access_mappings`, `federation_mappings`,
   `ip_restriction_policy`, `scim/**`, and `access_policies:request`/`:approve`).
   These remain out of typed SDK scope until official schemas or captures exist.

Offline synthetic contract tests for all extended clients live in
`crates/scm-sdk/tests/iam_extended_contracts.rs`.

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
