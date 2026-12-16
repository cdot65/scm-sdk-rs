---
title: SCM SDK for Rust
slug: /overview
---

# One SDK for Strata Cloud Manager

`scm-sdk` is a community-maintained, native async Rust SDK for Strata Cloud Manager. **Prisma AIRS is the first implemented product family**, alongside shared DLP and IAM clients. NGFW and SASE are planned product areas; this release does not provide those clients.

The current published release is **0.7.0**, with Rust **1.89** as its minimum supported compiler. Applications own their async runtime, credentials, transport configuration, and enforcement decisions. Node.js is used to build this documentation site, not by the Rust crate.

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
| [Shared SCM services](/shared/oauth) | OAuth, [DLP](/shared/dlp), and [IAM](/shared/iam). |
| [NGFW](/products/ngfw) | Planned; no client surface is advertised for this release. |
| [SASE](/products/sase) | Planned; no client surface is advertised for this release. |

## Build with Rust

```toml
[dependencies]
scm = { package = "scm-sdk", version = "=0.7.0" }
```

Start with [installation](/getting-started/installation) and the [quick start](/getting-started/quick-start). Select optional product features as needed. Use the [API reference](/reference/api/) for client families and Rust API documentation.

## Compatibility and qualification

The SDK preserves the frozen TypeScript SDK capability surface and adds separately documented vendor API updates. [Response compatibility](/core/response-compatibility), [default handling](/core/response-defaults), and [unknown model fields](/core/models) are explicit parts of the Rust contract.

Implementation and offline contract coverage do not imply live acceptance for every tenant or workflow. Consult [live qualification](/developer/live-qualification) and [release notes](/about/release-notes) before deployment.
