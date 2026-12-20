---
title: SCM SDK for Rust
slug: /overview
---

# One SDK for Strata Cloud Manager

`scm-sdk` is a community-maintained, native async Rust SDK for Strata Cloud Manager covering **Prisma AIRS**, **Prisma Access (SASE, ZTNA, ADEM)**, **Prisma Access Browser**, **Strata Cloud Manager configuration & operations (NGFW + SASE)**, and shared **IAM**, **Tenancy**, **Subscription**, and **DLP** services.

The current published release is **0.10.0**, with Rust **1.89** as its minimum supported compiler. Applications own their async runtime, credentials, transport configuration, and enforcement decisions. Node.js is used to build this documentation site, not by the Rust crate.

**0.10.0** consolidates canonical development into
`https://git.cdot.io/cdot.io/scm-sdk-rs` (with automated crates.io publishing on
dedicated Forgejo runners), adds Prisma Access
[`SharedInfrastructureSettingsClient`](/products/sase),
`MobileUsersLocationsClient`, and `MobileUsersEnableClient`, and switches
`AuthSettingsClient` to name-addressed routes matching live GlobalProtect
Authentication Settings.
**0.9.1** aligns [`scm_sdk::prisma_browser`](/products/browser)
`BulkDeleteApplicationsRequest` (`appIds`), `BrowserAssetUpload` typed
endpoint-specific IDs + `asset_id()`, `UserRequestActionRequest`
(`adminComment`/`adminBypassTimeframe`), and `PublishDraftRequest`
(`draftUpdateTime`) with live-verified wire contracts (58/58 live disposable
CRUD probes passing with verified cleanup).
**0.9.0** completes full shared SCM [`shared::iam`](/shared/iam) (`IamClient`,
service accounts with `Secret` rotation, users, roles, custom roles,
permissions, permission sets, and OAuth `userinfo`), adds
[`shared::tenancy` and `shared::subscription`](/shared/tenancy-subscription),
extends [`scm_sdk::prisma_access`](/products/sase) with ZTNA Connector v2.0
(37 ops) and ADEM Telemetry v2 (13 ops), and adds top-level
[`scm_sdk::prisma_browser`](/products/browser) covering 100% (79 paths / 126
operations) of the Prisma Access Browser Management Console API (`/seb-api/v1/*`).
**0.8.0** adds top-level [`scm_sdk::prisma_access`](/products/sase) (18 services
across Deployment, Mobile Agent, and Insights) and [`scm_sdk::strata`](/products/ngfw)
(75 services + Commit/Jobs across Operations, Setup, Objects, Security, Identity,
Network, and Incidents) achieving 100% 1:1 service parity (93/93 services) with
pinned `pan-scm-sdk 0.15.1`, plus bearer-token authentication
(`ClientBuilder::bearer_token`), live wire-compatibility fixes, and offline
examples.
**0.7.0** fixes [`IamScopesClient::bind_workspace`](/shared/iam) to match live
SCM (`resource_type: "airs_workspace"` + workspace UUID, preserving omitted
`metadata`), adds `IamScopeResourceType`, `bind_resource`, `unbind_workspace`,
and `unbind_resource`, and adds 4-step
[`WorkspaceServiceClient::provision`](/core/provisioning) with stage-level
recovery and optional role assignments.
**0.6.0** adds [`shared::iam::IamAccessPoliciesClient`](/shared/iam#iam-access-policies)
(`/iam/v1/access_policies`), scope/tenant PRN helpers, and
`AIGatewayClient::iam_access_policies()` for assigning users and service
accounts to scopes or tenant roots.
**0.5.0** adds `x-workspace-id` workspace selection (defaulting to
`workspace_default`) across workspace-scoped
[AIRS management](/airs/management#workspace-selection) resource clients and
adds [`ExceptionPatternsClient`](/airs/management#exception-patterns)
(`POST /v1/mgmt/exceptionpattern`).
**0.4.0** compiles each product's typed models only with that product, which
makes single-product builds much faster; see
[model features](/getting-started/installation#model-features).
**0.3.0** adopted the December 2026 vendor specifications: new
[Model Security](/airs/model-security#artifacts-and-supply-chain-groups),
[DLP](/shared/dlp#endpoint-incident-and-report-clients) and
[AI Gateway](/airs/gateway#official-specification-additions) clients, and
workspace selection for [Red Team](/airs/red-team#workspace-selection) and Gateway.
**0.2.6** added [structured validation diagnostics](/core/errors#validation-diagnostics).
See the [release notes](/about/release-notes) for every change.

## Choose your starting point

| Area | What is available |
| --- | --- |
| [Prisma AIRS](/products/overview) | Runtime Security, security management, Model Security, AI Red Teaming, AI Gateway, and explicitly experimental clients. |
| [Prisma Access (SASE)](/products/sase) | Deployment (7 services), Mobile Agent (13 services), Insights (`AlertsClient` + generic `query_resource`), ZTNA Connector v2.0 (37 ops), and ADEM Telemetry v2 (13 ops). |
| [Prisma Access Browser](/products/browser) | Full Management Console API (`/seb-api/v1/*`, 79 paths / 126 operations) across Users, Devices, Applications, Multipart Assets, all 4 Policy Planes, User Requests, Evidences, Integrations, and Configuration/Terraform HCL export. |
| [Strata Config & NGFW](/products/ngfw) | Operations (Commit/Jobs, Local Config, Device Operations), Setup (5), Objects (19), Security (12), Identity (6), Network (30), and Incidents (1). |
| [Shared SCM services](/shared/oauth) | OAuth / Bearer auth, [DLP](/shared/dlp), full [IAM](/shared/iam), and [Tenancy & Subscription](/shared/tenancy-subscription). |

## Build with Rust

```toml
[dependencies]
scm = { package = "scm-sdk", version = "=0.10.0" }
```

Start with [installation](/getting-started/installation) and the [quick start](/getting-started/quick-start). Select optional product features as needed. Use the [API reference](/reference/api/) for client families and Rust API documentation.

## Compatibility and qualification

The SDK preserves the frozen TypeScript SDK capability surface and adds separately documented vendor API updates. [Response compatibility](/core/response-compatibility), [default handling](/core/response-defaults), and [unknown model fields](/core/models) are explicit parts of the Rust contract.

Implementation and offline contract coverage do not imply live acceptance for every tenant or workflow. Consult [live qualification](/developer/live-qualification) and [release notes](/about/release-notes) before deployment.
