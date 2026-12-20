---
title: Release notes
sidebar_position: 1
slug: /about/release-notes
---

# Release notes

These notes summarize consumer-facing changes in published `scm-sdk` releases.
The [crate registry](https://crates.io/crates/scm-sdk) provides published versions.

## 0.10.0 — Prisma Access Shared Infrastructure, Mobile Users Locations & Enablement, Name-Addressed Auth Settings, and `cdot.io/scm-sdk-rs` Consolidation

[Published crate](https://crates.io/crates/scm-sdk/0.10.0) ·
[release qualification](https://github.com/cdot65/scm-sdk-rs/blob/main/docs/releases/0.10.0/README.md) ·
[registry verification](https://github.com/cdot65/scm-sdk-rs/blob/main/docs/releases/0.10.0/registry.json)

- **Added (`prisma_access::deployment::SharedInfrastructureSettingsClient`):**
  singleton `GET`/`PUT /config/deployment/v1/shared-infrastructure-settings`
  via `PrismaAccessClient::shared_infrastructure_settings()`, with
  OpenAPI-derived models (including hyphenated `connector-connector-blocks` and
  `connector-application-blocks`), local validation, redacted `Debug`,
  unknown-field preservation, and non-replayable `PUT`.
- **Added (`prisma_access::mobile_agent::MobileUsersLocationsClient`):**
  `GET`/`PUT /sse/config/v1/mobile-agent/locations?folder=Mobile+Users` on
  caller-admitted SASE endpoints via `mobile_users_locations()` /
  `mobile_users_locations_at()`, supporting paginated envelope, array, and
  singleton `GET` responses and empty `200 OK` or JSON `PUT` responses.
- **Added (`prisma_access::mobile_agent::MobileUsersEnableClient`):**
  `GET`/`POST /sse/config/v1/mobile-agent/enable` on caller-admitted SASE
  endpoints via `mobile_users_enable()` / `mobile_users_enable_at()`, with
  `MobileUsersEnableStatus` and non-replayable `POST`.
- **Changed (`prisma_access::mobile_agent::AuthSettingsClient`, breaking in `0.x`):**
  switched from non-existent `/{id}` routes to name-addressed
  `GET`/`PUT`/`DELETE` routes matching the live
  `/config/mobile-agent/v1/authentication-settings` API (`get(name)`,
  `update(&request)` validating non-empty `request.name` locally, and
  `delete(name)`).
- **Repository metadata & CI/CD:** consolidated canonical development at
  `https://git.cdot.io/cdot.io/scm-sdk-rs` (updating `Cargo.toml` `repository`,
  `homepage`, and `documentation`), moved CI and automated `v*`-tag crates.io
  publication (`.forgejo/workflows/publish.yml`) onto dedicated `scm-sdk-rs`
  Forgejo runners.
- **Verification:** checked natively on Linux x86-64 (clean package checks on
  Rust 1.99.0 and 1.89.0 across 332 files + dedicated-runner CI matrix),
  compile-checked across ARM64 Linux, macOS ARM64, and Windows MSVC, and
  verified downloaded crates.io `.crate` bytes (`1,629,338` bytes, SHA-256
  `79e033a762080347d014566e6494a8598fa5331e13b99d5377e361fecc2a594b`). Newly
  added Prisma Access endpoints are verified with offline OpenAPI contract
  suites and remain live-write unverified.

## 0.9.1 — Live-verified Prisma Access Browser wire fixes and asset/draft/action ergonomics

[Published crate](https://crates.io/crates/scm-sdk/0.9.1) ·
[release qualification](https://github.com/cdot65/scm-sdk-rs/blob/main/docs/releases/0.9.1/README.md) ·
[registry verification](https://github.com/cdot65/scm-sdk-rs/blob/main/docs/releases/0.9.1/registry.json)

- **Fixed (`prisma_browser::BulkDeleteApplicationsRequest`):** serializes `ids`
  as `"appIds"` (`#[serde(rename = "appIds", alias = "ids")]`) to match the live
  `POST /seb-api/v1/applications/bulk-delete` contract (0.9.0 sent `"ids"` and
  was rejected with `HTTP 400`).
- **Added (`prisma_browser::BrowserAssetUpload`):** typed optional fields for
  all 6 endpoint-specific asset ID keys (`backgroundImageId`, `browserIconId`,
  `companyLogoId`, `eulaId`, `pacFileId`, `webAppIconId`) plus
  `BrowserAssetUpload::asset_id(&self) -> Option<&str>`.
- **Added (`UserRequestActionRequest` & `PublishDraftRequest`):** spec-aligned
  `admin_comment` (`adminComment`), `admin_bypass_timeframe`
  (`adminBypassTimeframe`), and `draft_update_time` (`draftUpdateTime`) with
  builders.
- **Verification:** checked natively on Linux x86-64 (Rust 1.99.0 and 1.89.0
  clean package checks across 330 files + 10-context matrix) and compile-checked
  across ARM64 Linux, macOS ARM64, and Windows MSVC, plus a **58/58 live
  disposable CRUD suite** across `shared::iam` (`custom_roles`,
  `service_accounts` + `reset` secret rotation) and `prisma_browser` (draft-only
  user groups + preview `list_members`, device groups, app tags + `bulk_update`,
  custom apps + `bulk_create`/`bulk_delete`, app groups, all 4 policy planes +
  `patch_positions`, multipart PAC upload, evidences, and `configuration.discard`
  leaving `pending_changes == 0`).

## 0.9.0 — Complete SCM IAM, Tenancy & Subscription, Prisma Access ZTNA/ADEM, and Prisma Access Browser

[Published crate](https://crates.io/crates/scm-sdk/0.9.0) ·
[release qualification](https://github.com/cdot65/scm-sdk-rs/blob/main/docs/releases/0.9.0/README.md) ·
[registry verification](https://github.com/cdot65/scm-sdk-rs/blob/main/docs/releases/0.9.0/registry.json)

- **Prisma Access Browser (`scm_sdk::prisma_browser`, feature `prisma-browser`):**
  adds `PrismaBrowserClient` (and `PrismaAccessClient::browser()` /
  `browser_at(ep)` with explicit SASE opt-in) covering **100% (79 paths / 126
  operations)** of Palo Alto Networks' pinned `pan.dev` (`fdd6556`)
  `PrismaAccess-Browser-Management-latest.yaml` Management Console API
  (`/seb-api/v1/*`) across 13 subclients: Users, User Groups, Devices, Device
  Groups, Applications, Application Groups, Application Tags, multipart
  `BinaryFile` Assets, all 4 Policy planes (48 ops), User Requests, Evidences,
  Integrations, and Configuration Management (including `text/plain`
  `export_to_terraform`). Automatically attaches all 6 required
  `x-prisma-browser-preview` headers. See
  [Prisma Access Browser](/products/browser).
- **Complete Shared SCM IAM (`scm_sdk::shared::iam`, feature `iam`):** adds
  unified `IamClient` facade (and `AIGatewayClient::iam()`),
  `IamServiceAccountsClient` (CRUD + secret rotation returning `Secret`),
  `IamUsersClient`, `IamRolesClient`, `IamCustomRolesClient`,
  `IamPermissionsClient`, `IamPermissionSetsClient`, `OAuthUserInfoClient`
  (`GET /oauth2/userinfo`), typed `IamAccessPolicy::inherited_from`,
  `custom_role_id`, `assign_scope_for_tenant`, and Bearer + OAuth compatibility.
  See [Identity and Access](/shared/iam).
- **Shared SCM Tenancy & Subscription (`shared::tenancy`, `shared::subscription`):**
  adds `TenantServiceGroupsClient` (feature `tenancy`: TSG CRUD, hierarchy,
  ancestors, children) and `InstancesClient` / `LicensesClient` (feature
  `subscription`: instance onboarding/lifecycle and license inventory). See
  [Tenancy & Subscription](/shared/tenancy-subscription).
- **Prisma Access ZTNA Connector v2.0 & ADEM Telemetry v2 (`prisma_access::ztna`, `prisma_access::adem`):**
  adds `ZtnaClient` (37 ops, feature `prisma-access-ztna`) and `AdemClient`
  (13 ops, feature `prisma-access-adem`) with explicit SASE opt-in on
  `PrismaAccessClient` (`ztna()` / `ztna_at()`, `adem()` / `adem_at()`). See
  [Prisma Access (SASE)](/products/sase).
- **Qualification:** checked natively on Linux x86-64 (Rust 1.99.0 and 1.89.0
  clean package checks across 330 files + 16-context dual-toolchain matrix +
  8-context `all`/`models` matrix) and compile-checked across ARM64 Linux,
  macOS ARM64, and Windows MSVC (including `iam`, `tenancy`, `subscription`,
  `prisma-access`, `prisma-browser`, and `strata`), plus ad-hoc live read-only
  developer verification (19/19 IAM/Tenancy/Subscription/ZTNA probes and 23/23
  Prisma Browser `/seb-api/v1/*` probes including `export_to_terraform`); see
  [platform support](/developer/platforms).

## 0.8.0 — Prisma Access and Strata Cloud Manager parity (`pan-scm-sdk 0.15.1`)

[Published crate](https://crates.io/crates/scm-sdk/0.8.0) ·
[release qualification](https://github.com/cdot65/scm-sdk-rs/blob/main/docs/releases/0.8.0/README.md) ·
[registry verification](https://github.com/cdot65/scm-sdk-rs/blob/main/docs/releases/0.8.0/registry.json)

- **Prisma Access (`scm_sdk::prisma_access`, 18 services):** adds `PrismaAccessClient`
  with explicit SASE host opt-in (`with_sase_endpoint` / `with_sase_client`)
  preserving caller `DestinationPolicy`, covering `deployment` (6 services),
  `mobile_agent` (11 services), and `insights` (`AlertsClient` + generic
  `query_resource`). See [Prisma Access (SASE)](/products/sase).
- **Strata Cloud Manager (`scm_sdk::strata`, 75 services + Commit/Jobs):** adds
  `StrataClient` with top-level `commit`, `commit_and_wait`, `list_jobs`,
  `get_job_status`, and `wait_for_job`, covering `operations` (`OperationsClient`,
  `LocalConfigClient`, `DeviceOperationsClient`), `setup` (5), `objects` (19),
  `security` (12, with `?position=pre|post` and `POST /{id}:move`), `identity`
  (6), `network` (30, including `QosRuleClient::move_rule` and `NatRuleClient`
  `?position=pre|post`), and `incidents` (1). Achieves 100% 1:1 service parity
  (93/93 services + Commit/Jobs) with pinned PyPI `pan-scm-sdk 0.15.1`,
  cross-checked against pinned `PaloAltoNetworks/pan.dev` OpenAPI contracts. See
  [Strata Config & NGFW](/products/ngfw).
- **Authentication & granular features:** adds `auth::Authentication::Bearer`,
  `ClientBuilder::bearer_token(Secret)`, `AuthKind::Strata`, and granular
  `prisma-access*`, `strata*`, `models-prisma-access*`, and `models-strata*`
  Cargo features.
- **Live wire-compatibility refinements:** `ApplicationResponseModel.risk`
  accepts both JSON integers and base-10 numeric strings while preserving
  `pub risk: i64`; `InsightsResponseHeader.query_input` is modeled as
  `Patch<TypedMap<JsonValue>>` to handle omitted `header.queryInput` on
  unfiltered Insights v3.0 queries.
- **Offline examples & verification:** adds `examples/prisma_access.rs` and
  `examples/strata_config.rs`, deterministic generator
  `tools/generate_scm_models.py`, and 93/93 parity verifier
  `tools/verify_pan_scm_sdk_parity.py`. Checked natively on Linux x86-64 (Rust
  1.99.0 and 1.89.0 clean package checks across 321 files + 10-context matrix)
  and compile-checked across ARM64 Linux, macOS ARM64, and Windows MSVC
  (including `prisma-access` and `strata`); see
  [platform support](/developer/platforms).

## 0.7.0 — IAM `airs_workspace` binding and 4-step Workspace Service provisioning

[Published crate](https://crates.io/crates/scm-sdk/0.7.0) ·
[release qualification](https://github.com/cdot65/scm-sdk-rs/blob/main/docs/releases/0.7.0/README.md) ·
[registry verification](https://github.com/cdot65/scm-sdk-rs/blob/main/docs/releases/0.7.0/registry.json)

- **Breaking (`shared::iam`):** `IamScopesClient::bind_workspace(name, workspace_id, options)`
  now binds `resource_type: "airs_workspace"` with a locally validated workspace
  UUID instead of legacy `resource_type: "workspace"` + Gateway slug (which live
  SCM rejects with `HTTP 400`). `create` and `update` preserve unset resource
  `metadata` as omitted instead of injecting `"metadata": []`. See
  [Identity and Access](/shared/iam).
- **Added (`shared::iam`):** `IamScopeResourceType` (`AirsWorkspace`,
  `Custom(String)`), `bind_resource`, `unbind_workspace`, and `unbind_resource`.
- **4-step Workspace Service provisioning (`airs::gateway`):** adds
  `DEFAULT_WORKSPACE_SERVICE_ENDPOINT`, `WorkspaceServiceClient::with_iam_endpoint`,
  automatic IAM scope + access-policy wiring in
  `AIGatewayClient::workspace_service(endpoint)`, and
  `WorkspaceServiceClient::provision` (`WorkspaceProvisionRequest`,
  `WorkspaceScopeRoleAssignment`, `WorkspaceProvisionOptions`,
  `WorkspaceProvisionResult`, `WorkspaceProvisionRecovery`,
  `WorkspaceProvisionError`, `ProvisionStage::AssignAccessPolicies`). Also aligns
  `AIGatewayWorkspacesClient::provision` to pass `workspace.id` (UUID) and verify
  the binding receipt. See [Provisioning Workflows](/core/provisioning).
- Checked natively on Linux x86-64 (Rust 1.99.0 and 1.89.0 clean package checks
  and matrix checks) plus compile-only cross-target checks across ARM64 Linux,
  macOS ARM64, and Windows MSVC; see [platform support](/developer/platforms).

## 0.6.0 — Shared IAM access policies and scope assignment

[Published crate](https://crates.io/crates/scm-sdk/0.6.0) ·
[release qualification](https://github.com/cdot65/scm-sdk-rs/blob/main/docs/releases/0.6.0/README.md) ·
[registry verification](https://github.com/cdot65/scm-sdk-rs/blob/main/docs/releases/0.6.0/registry.json)

- **Shared IAM access policies:** adds `shared::iam::IamAccessPoliciesClient`
  (`/iam/v1/access_policies`) implementing `list` (`GET /access_policies` with
  optional `role` and `principal` filters), `get` (`GET /access_policies/{id}`),
  `create` (`POST /access_policies`), `assign_scope` (formats
  `prn:<tsg_id>::::<scope_name>` from OAuth `AuthContext` and calls `create`),
  and `delete` (`DELETE /access_policies/{id}`). See
  [IAM access policies](/shared/iam#iam-access-policies).
- Adds `scope_resource_prn`, `tenant_resource_prn`, and
  `validate_access_policy_id`, plus redacted lossless models
  `IamAccessPolicyCreateRequest` (`new`, `for_scope`, `for_tenant`,
  `with_extension`), `IamAccessPolicyListOptions`, `IamAccessPolicy`, and
  `IamAccessPolicyListResponse` (exported under both `shared::iam` and
  `shared::iam::models`).
- Adds `AIGatewayClient::iam_access_policies()` sharing the gateway facade's
  admitted IAM endpoint and OAuth identity alongside `iam_scopes()`.
- Tidies `README.md`, `AGENTS.md`, and `CLAUDE.md` with clear installation,
  usage, and contributor workflow guides.
- Checked natively on Linux x86-64 (Rust 1.99.0 and 1.89.0 clean package checks
  and 9 check contexts) plus compile-only cross-target checks across ARM64 Linux,
  macOS ARM64, and Windows MSVC; see [platform support](/developer/platforms).

## 0.5.0 — AIRS management workspace header and exception patterns

[Published crate](https://crates.io/crates/scm-sdk/0.5.0) ·
[release qualification](https://github.com/cdot65/scm-sdk-rs/blob/main/docs/releases/0.5.0/README.md) ·
[registry verification](https://github.com/cdot65/scm-sdk-rs/blob/main/docs/releases/0.5.0/registry.json)

- **AIRS management workspace selection:** workspace-scoped AIRS management
  resource clients (`ProfilesClient`, `TopicsClient`, `ApiKeysClient`,
  `CustomerAppsClient`, `ScanLogsClient`, and `ExceptionPatternsClient`) now
  send `x-workspace-id` on every request, defaulting to
  `DEFAULT_WORKSPACE_ID` (`"workspace_default"`) when no explicit workspace is
  selected. See [workspace selection](/airs/management#workspace-selection).
- Adds `with_workspace(&str) -> Result<Self>`, `with_default_workspace() -> Self`,
  and `workspace_id() -> &str` on `ManagementClient` and each workspace-scoped
  subclient. Workspace identifiers are validated locally (non-empty visible
  ASCII up to 256 bytes), marked sensitive on the wire, and omitted from `Debug`
  formatting.
- Unscoped clients (`DashboardClient`, `DeploymentProfilesClient`, legacy
  `DlpProfilesClient`, `OAuthManagementClient`, and canonical `DlpClient`)
  remain free of `x-workspace-id`, even when constructed from a
  workspace-scoped `ManagementClient`.
- **Exception patterns:** adds `airs::management::ExceptionPatternsClient`
  (`ManagementClient::exception_patterns()`) implementing
  `POST /v1/mgmt/exceptionpattern`, plus redacted, lossless
  `CreateExceptionPatternRequest` and `ExceptionPattern` models (also exported
  under `airs::management::models` when `models-management` is enabled). See
  [exception patterns](/airs/management#exception-patterns).
- Checked natively on Linux x86-64, macOS ARM64, and Windows x86-64 (MSVC),
  plus Windows GNU executables under Wine; see
  [platform support](/developer/platforms).

## 0.4.0 — Generated models split by product family

[Published crate](https://crates.io/crates/scm-sdk/0.4.0) ·
[release qualification](https://github.com/cdot65/scm-sdk-rs/blob/main/docs/releases/0.4.0/README.md) ·
[registry verification](https://github.com/cdot65/scm-sdk-rs/blob/main/docs/releases/0.4.0/registry.json)

- **Breaking:** a product feature now enables only its own typed model
  namespace. Before 0.4.0 every product feature enabled all of them. With the
  default features, for example, `scm_sdk::airs::gateway::models` now needs
  `gateway`, `models-gateway` or `models`. Add `models` to keep every namespace.
- Adds `models-scan`, `models-management`, `models-model-security`,
  `models-red-team`, `models-gateway`, `models-agentguard`, `models-dlp` and
  `models-iam` for one family's models without its client; `models-core` holds
  the shared containers. See [model features](/getting-started/installation#model-features).
- Adds `shared::models::Page` and `shared::models::PageableObject`, so
  `helpers::page_schema` is available under every product feature.
- The generated models are split into one file per product family. Rebuilding
  only this crate in debug: `scan` 10.0 s → 0.7 s, `dlp` 10.1 s → 0.9 s,
  `red-team` 10.1 s → 2.4 s, `gateway` 10.3 s → 5.9 s, all features 15.0 s → 11.2 s.
- No model, field, public path or wire behavior changes. With `models` or all
  features enabled the public surface equals 0.3.0 plus the two additions above.
- Checked natively on Linux x86-64, macOS ARM64 and Windows x86-64; see
  [platform support](/developer/platforms).

## 0.3.0 — December 2026 specification adoption

[Published crate](https://crates.io/crates/scm-sdk/0.3.0) ·
[release qualification](https://github.com/cdot65/scm-sdk-rs/blob/main/docs/releases/0.3.0/README.md)

Adopts pan.dev `5c22b41` and the official AI Gateway specification
(`PaloAltoNetworks/openapi` `22c32c3`). No new operation has been exercised
against a live tenant.

- **Model Security:** artifact scans, artifacts, supply chain security groups
  and artifact overrides (21 operations), new typed fields and list filters. See
  [Model Security](/airs/model-security#artifacts-and-supply-chain-groups).
- **Red Teaming:** `with_workspace`, `without_workspace` and `workspace_id`
  send `x-workspace-id` on the 88 operations that declare it;
  `WorkspaceScopeError` classifies scope refusals. See
  [workspace selection](/airs/red-team#workspace-selection).
- **DLP:** peripherals, OCR, endpoint policies, document types, EDM datasets,
  reports, incidents and legacy incidents (37 operations). See
  [DLP](/shared/dlp#endpoint-incident-and-report-clients).
- **AI Gateway:** egress allowlist, Workspace Service, `create_message`,
  `count_message_tokens` and `create_decisions` (12 operations);
  `AIGatewayClient::with_workspace`; integration `tags` and `list_with_options`;
  `redact_ai_gateway_official_secrets`. See
  [official specification additions](/airs/gateway#official-specification-additions).
- **Fixed:** Model Security rules decode when `editable_fields`,
  `constant_values` or `default_values` is absent (as empty); DLP data profiles
  decode with an unfamiliar detection `rule_type`; responses are no longer
  rejected for a number outside a bound the specification declares for requests.
- **Compatibility:** no public item is removed and no method signature changes.
  Six generated models validate against adopted schema roots and change their
  `SCHEMA` identifier: `ModelSecurityRuleResponse`, `CustomRuleCreateRequest`,
  `DataProfileResponse`, `PageDataProfileResponse`,
  `GatewayIntegrationCreateRequest` and `GatewayIntegrationUpdateRequest`.
  Without a workspace selection, requests are byte-identical to 0.2.6.
- **Security:** requires `serde_json` 1.0.157 or later (RUSTSEC-2026-0649,
  RUSTSEC-2026-0650, RUSTSEC-2026-0659) and `url` 2.5.9 or later
  (RUSTSEC-2026-0592).
- Adds the offline `spec_adoption` example.

## 0.2.6 — Structured validation diagnostics

[Published crate](https://crates.io/crates/scm-sdk/0.2.6)

- Adds optional, value-free [validation diagnostics](/core/errors#validation-diagnostics)
  through `Error::diagnostic()`: failure stage, bounded schema-owned path,
  reason, expected and received JSON kinds, and truncation.
- Distinguishes request validation, response JSON parsing, response contract
  validation and typed response decoding, and keeps HTTP status, identifiers
  and remote outcome when remapping buffered response failures.
- Ordinary error formatting stays redacted; schema acceptance, defaults and
  validation limits are unchanged.

## 0.2.5 — Portkey MCP tags

[Published crate](https://crates.io/crates/scm-sdk/0.2.5)

- Adds `tags: Patch<TypedMap<String>>` to MCP integration and server create and
  update requests. Omitted, `null` and value stay distinct: on update, `null` clears
  the tags and a value replaces them. Keys must match `^[a-zA-Z0-9_-]+$` and values
  must be strings; both are checked before authentication.
- Adds typed `tags` to MCP integration and server responses and list items.
  Non-conforming response values stay unchanged in `extensions`.
- Adds the `tags` filter to `GatewayMcpServersClientListOptions` and the new
  `AIGatewayMcpIntegrationsClient::list_with_options` with
  `GatewayMcpIntegrationsClientListOptions`. Adds `airs::gateway::mcp_tags_filter`
  for building filters.
- Makes `scm_sdk::data::TypedMap` and `Extensions` publicly nameable, with
  `collect()` and `From<BTreeMap>` constructors.
- Frozen standalone schema names are unchanged. MCP requests validate against
  versioned `portkey:8e5da0e:` roots that add only `tags`.
- Live acceptance verified the complete integration and server tags workflow and
  cleaned up both fixtures. See the [MCP tags guide](/airs/gateway-control#mcp-tags-portkey-8e5da0e).

## 0.2.4 — Directional security profiles

[Published crate](https://crates.io/crates/scm-sdk/0.2.4)

- Adds `ContentTypeConfiguration` and `ContentTypeConfigurations`, their builders,
  and two named validators for independently optional prompt, response, tool-call,
  and tool-response protections.
- Adds optional content mode and directional configurations to `AiSecurityProfile`,
  full-conversation inspection to `ModelConfiguration`, and `dlp_tenant_id` to
  both profile and create/update request models.
- Validates profile create/update against the current TypeScript 0.35.0 request
  schema before authentication or I/O. Newly known fields with null or wrong types
  now fail request validation, including values supplied through extensions.
- Retains tolerant Rust profile responses, preserving invalid newly known values
  and explicit null in extensions. Upstream TypeScript 0.35.0 responses reject
  those values. Explicit typed values take precedence over same-key extensions.
- Refreshes the root and native-probe lockfiles to `rustls-webpki` 0.103.16 and
  `webpki-root-certs` 1.0.10 for RUSTSEC-2026-0382 and RUSTSEC-2026-0383.
  Applications retain their own lockfiles: update these transitive packages where
  present and audit the resolved graph. Installing the SDK does not replace an
  application lockfile. See the [TLS dependency note](/developer/security#024-tls-dependency-patches).

Existing standalone schema names retain historical validation; use versioned
`typescript:0.35.0:<SchemaName>` roots for current standalone validation. Shared
protections, list defaults, endpoint methods, Rust 1.89, features, and direct
dependency declarations remain. Directional live acceptance remains unverified. See the
[directional profile guide](/airs/directional-profiles) for fields and migration.

## 0.2.3 — AIRS management compatibility

[Published crate](https://crates.io/crates/scm-sdk/0.2.3)

- Aligns Red Team management contracts with version 0.86.0 while retaining existing
  routes and SDK-only capabilities.
- Adds schema-bound connection names `VERTEX_AI` and `N8N`, response mode
  `REALTIME`, Vertex AI connection models and client-session multi-turn config.
- Adds optional basic-auth and audio projections. Representable values move from
  extension storage into typed fields; serialization retains omission and null.
- Adds `TargetListOptions::profiling_status`, including across pagination.

**Migration:** move `FAILED`, `IN_PROGRESS` and `COMPLETED` profiling filters to
`profiling_status`. Legacy `status` values are still sent unchanged and may be
rejected by the service. `QUEUED` and `PARTIALLY_COMPLETE` have no declared
replacement. Some previously unknown union shapes now decode into new named
branches; frozen compatibility enums still retain unknown values.

Rust 1.89, default features, endpoint defaults, G10 behavior and G25 tolerance
remain unchanged. Tenant filter probes returned HTTP 403; provider workflows
without credentials or compatible fixtures remain experimental/live-unverified.
Publication does not imply successful live acceptance of every feature.

## 0.2.2 — G25 response compatibility

[Published crate](https://crates.io/crates/scm-sdk/0.2.2)

Both response modes stop enforcing string formats such as UUID and RFC 3339.
Existing Red Team operations retain the compatibility baseline's response
presence, nullability, type and string-bound rules. Unknown response enum strings
and object keys were already accepted and remain accepted.

Request validation is unchanged. Target error-log requests still accept only
`limit`; `skip` and `search` are rejected. Missing `category_display_name`, numeric
`tsg_id` and null `sub_category` remain invalid where the baseline schema rejects
them. This is a compatibility correction, not an unrestricted response parser.

## 0.2.1 — Gateway access policies

[Published crate](https://crates.io/crates/scm-sdk/0.2.1)

Adds typed create/list/get/update/delete access-policy calls for the separate
key-authenticated control plane. Omission/null, optimistic concurrency and
non-replayable writes are preserved. Existing interfaces remain unchanged;
these new policy calls are experimental and live-unverified.

## 0.2.0 — Red Team data-plane coverage

[Published crate](https://crates.io/crates/scm-sdk/0.2.0)

Adds native methods and wire fixtures for all 47 operations in the pinned Red
Team data-plane OpenAPI 0.93.0, including eleven new operations and 152 vendor
component models. Existing routes and SDK-only capabilities remain available.
The release also introduces stricter vendor query-option validation; consult the
[complete migration notes](https://github.com/cdot65/scm-sdk-rs/blob/efe9de04d9f60d48e6ba8528d1a07e86376d706d/CHANGELOG.md#changed--migration-from-01x).
Response format compatibility was subsequently corrected in 0.2.2.

## 0.1.1 — G10 response defaults

[Published crate](https://crates.io/crates/scm-sdk/0.1.1)

Adds `RequestOptions::without_response_defaults()`, `response_defaults()` and
`Mode::ResponseWithoutDefaults`. Consumers can retain missing server fields
without inserting defaults such as `ws_response_timeout: 110`, while explicit
null survives. Default behavior and the set of accepted documents are unchanged.

See [Core client and policies](../reference/api/core.md) for the current response
policy and [Red Teaming](../reference/api/red-teaming.md) for target behavior.

## 0.1.0 — Initial native Rust release

[Published crate](https://crates.io/crates/scm-sdk/0.1.0)

Implements the frozen TypeScript SDK 0.34.0 surface through 448 concrete methods
and 3,820 mapped capabilities: scanning, management, shared DLP/IAM, Model
Security, Red Team, Gateway, experimental AgentGuard/realtime, and provisioning.
Includes native typed models, omission/null/value handling, bounded transports,
explicit credentials, and application-owned async runtimes. Implementation
coverage is separate from tenant and provider live qualification.
