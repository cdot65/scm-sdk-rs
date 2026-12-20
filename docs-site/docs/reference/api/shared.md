---
title: Shared services
sidebar_position: 7
slug: /reference/api/shared
---

# Shared services

Shared SCM resources have canonical namespaces outside individual AIRS clients.

| Module | Feature | Entry point |
| --- | --- | --- |
| `scm_sdk::dlp` | `dlp` | `DlpClient` |
| `scm_sdk::shared::iam` | `iam` | `IamClient`, `IamScopesClient`, `IamAccessPoliciesClient`, `IamServiceAccountsClient`, `IamUsersClient`, `IamRolesClient`, `IamCustomRolesClient`, `IamPermissionsClient`, `IamPermissionSetsClient`, `OAuthUserInfoClient` |
| `scm_sdk::shared::tenancy` | `tenancy` | `TenantServiceGroupsClient` |
| `scm_sdk::shared::subscription` | `subscription` | `InstancesClient`, `LicensesClient` |

## Data loss prevention

`DlpClient::new` accepts a configured client. Its resource accessors are
`data_patterns()`, `data_profiles()`, `dictionaries()` and
`data_filtering_profiles()`. Since 0.3.0 it also exposes `peripherals()`, `ocr()`,
`endpoint_policies()`, `document_types()`, `edm_datasets()`, `reports()`,
`incidents()` and `legacy_incidents()`; see the [DLP guide](/shared/dlp#endpoint-incident-and-report-clients). AIRS management also provides a DLP convenience
entry point, while these resources retain their canonical `dlp` namespace.

## IAM scopes and access policies

`IamScopesClient` owns SCM IAM scope resources (`list`, `get`, `create`,
`update`, `bind_workspace`, `bind_resource`, `unbind_workspace`,
`unbind_resource`, `delete`). Since **0.7.0**, `bind_workspace` and
`unbind_workspace` target `IamScopeResourceType::AirsWorkspace`
(`"airs_workspace"`) with a workspace UUID, and `IamScopeResourceType` is
exported under both `shared::iam` and `shared::iam::models`. The module also
exposes `generate_workspace_scope_name` and `validate_scope_name`.

Since **0.6.0**, `IamAccessPoliciesClient` owns SCM IAM access policies
(`/iam/v1/access_policies`), exposing `list`, `get`, `create`, `assign_scope`,
and `delete`, together with `scope_resource_prn`, `tenant_resource_prn`,
`validate_access_policy_id`, and redacted lossless models
(`IamAccessPolicyCreateRequest`, `IamAccessPolicyListOptions`,
`IamAccessPolicy`, `IamAccessPolicyListResponse`, also under
`shared::iam::models`). Gateway configuration accesses IAM through `AIGatewayClient::iam()`,
`AIGatewayClient::iam_scopes()`, and `AIGatewayClient::iam_access_policies()`.
Since **0.9.0**, `IamClient` unifies all SCM IAM resource clients (scopes,
access policies with `inherited_from`/`custom_role_id`, service accounts with
`Secret` rotation, users, roles, custom roles, permissions, permission sets, and
`OAuthUserInfoClient`), and sibling modules `shared::tenancy`
(`TenantServiceGroupsClient`) and `shared::subscription` (`InstancesClient`,
`LicensesClient`) provide TSG hierarchy and subscription/license APIs; see
[Tenancy & Subscription](/shared/tenancy-subscription).

Use the endpoint and authentication appropriate to the resource; enabling a
Cargo feature does not grant service permissions.

## Generated reference

- [DLP module](https://docs.rs/scm-sdk/0.10.0/scm_sdk/dlp/index.html)
- [Shared IAM module](https://docs.rs/scm-sdk/0.10.0/scm_sdk/shared/iam/index.html)
- [Shared Tenancy module](https://docs.rs/scm-sdk/0.10.0/scm_sdk/shared/tenancy/index.html)
- [Shared Subscription module](https://docs.rs/scm-sdk/0.10.0/scm_sdk/shared/subscription/index.html)

Hosted 0.10.0 rustdoc uses default features, so optional client signatures and
`dlp::models` / `shared::*::models` require local documentation with
`--all-features`; see the [API reference overview](./index.md).
