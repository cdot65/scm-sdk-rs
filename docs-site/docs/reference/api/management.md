---
title: AIRS management
sidebar_position: 3
slug: /reference/api/management
---

# AIRS management

**Module:** `scm_sdk::airs::management` · **Feature:** `management`

`ManagementClient::new` wraps a configured OAuth client. Its resource accessors
keep resource-specific requests and response models together.

| Accessor | Resources | `x-workspace-id` (0.5.0) |
| --- | --- | --- |
| `profiles()` | AI security profiles | Scoped (`workspace_default` fallback) |
| `topics()` | Custom topics | Scoped (`workspace_default` fallback) |
| `api_keys()` | Runtime API keys | Scoped (`workspace_default` fallback) |
| `customer_apps()` | Customer applications | Scoped (`workspace_default` fallback) |
| `scan_logs()` | Scan log queries | Scoped (`workspace_default` fallback) |
| `exception_patterns()` | Exception patterns (`POST /v1/mgmt/exceptionpattern`) | Scoped (`workspace_default` fallback) |
| `deployment_profiles()` | Deployment profiles | Unscoped (omitted) |
| `dashboard()` | Dashboard queries | Unscoped (omitted) |
| `dlp_profiles()` | AIRS DLP profile operations | Unscoped (omitted) |
| `oauth()` | OAuth management operations | Unscoped (omitted) |

Since **0.5.0**, `ManagementClient` and every workspace-scoped subclient expose
`with_workspace(&str) -> Result<Self>`, `with_default_workspace() -> Self`, and
`workspace_id() -> &str`, with `DEFAULT_WORKSPACE_ID` (`"workspace_default"`)
sent when no explicit workspace is chosen. See the
[workspace selection guide](/airs/management#workspace-selection).

Use `with_dashboard_endpoint` when dashboard requests require a separately
selected endpoint. `dlp(endpoint)` creates the canonical DLP client with an
explicit endpoint; the `management` feature also enables `dlp`.

Collection helpers expose pagination and bounded collection outcomes. Do not
assume that a bounded collection is complete without inspecting its completion
status. Mutating operations can report an uncertain remote outcome after a
transport failure; reconcile service state before retrying a write.

## Models and signatures

Hosted 0.10.0 rustdoc is built with default features, so optional management
client signatures and `airs::management::models` are omitted; generate
documentation with `--all-features` (or `--features management`) as described in
the [API reference overview](./index.md). See the
[management module](https://docs.rs/scm-sdk/0.10.0/scm_sdk/airs/management/index.html).

## Exception patterns in 0.5.0

`ExceptionPatternsClient` (`ManagementClient::exception_patterns()`) exposes
`create(&CreateExceptionPatternRequest, Option<&RequestOptions>) -> Result<ExceptionPattern>`.
Both `CreateExceptionPatternRequest` and `ExceptionPattern` are redacted in
`Debug` output, preserve omission, explicit `null`, and unknown fields
losslessly, and are also exported under `airs::management::models` when
`models-management` is enabled. See the
[exception patterns guide](/airs/management#exception-patterns).

## Profile models in 0.2.4

`ContentTypeConfiguration` and `ContentTypeConfigurations` add typed directional
protections using the existing protection models. Profile create/update keeps
`CreateSecurityProfileRequest`, with current request validation and tolerant
response projections. These additions require 0.2.4 or later. See the
[directional profile guide](/airs/directional-profiles) for exact fields, builders,
versioned schema names, and the request-validation migration.
