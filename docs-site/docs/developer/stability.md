---
title: Stability and Compatibility
---

The current Rust crate version is [**0.10.0**](https://crates.io/crates/scm-sdk/0.10.0).
0.10.0 consolidates canonical development into `https://git.cdot.io/cdot.io/scm-sdk-rs`,
adds Prisma Access `SharedInfrastructureSettingsClient`, `MobileUsersLocationsClient`,
and `MobileUsersEnableClient`, and updates `AuthSettingsClient` to use name-addressed
routes matching the live GlobalProtect Authentication Settings API.
0.9.1 aligned [`scm_sdk::prisma_browser`](/products/browser)
`BulkDeleteApplicationsRequest` (`appIds`), `BrowserAssetUpload` typed asset IDs
+ `asset_id()`, `UserRequestActionRequest`, and `PublishDraftRequest` with
live-verified wire contracts (58/58 live disposable CRUD probes passing).
0.9.0 completed shared SCM [`shared::iam`](/shared/iam) (`IamClient`, service
accounts with secret rotation, users, roles, custom roles, permissions,
permission sets, and OAuth `userinfo`), adds
[`shared::tenancy` and `shared::subscription`](/shared/tenancy-subscription),
extends [`scm_sdk::prisma_access`](/products/sase) with ZTNA Connector v2.0
(37 ops) and ADEM Telemetry v2 (13 ops), and adds top-level
[`scm_sdk::prisma_browser`](/products/browser) covering 100% (79 paths / 126
operations) of the Prisma Access Browser Management Console API (`/seb-api/v1/*`).
0.8.0 added top-level [`scm_sdk::prisma_access`](/products/sase) (18 services across
Deployment, Mobile Agent, and Insights) and [`scm_sdk::strata`](/products/ngfw)
(75 services + Commit/Jobs across Operations, Setup, Objects, Security, Identity,
Network, and Incidents) at 100% 1:1 service parity (93/93 services + Commit/Jobs)
with pinned PyPI `pan-scm-sdk 0.15.1`, along with caller-managed bearer-token
authentication (`ClientBuilder::bearer_token`) and live wire-compatibility fixes.
0.7.0 fixed [`IamScopesClient::bind_workspace`](/shared/iam) to match live SCM
(`resource_type: "airs_workspace"` + workspace UUID, preserving omitted
`metadata`), added `IamScopeResourceType`, `bind_resource`, `unbind_workspace`,
and `unbind_resource`, and added 4-step
[`WorkspaceServiceClient::provision`](/core/provisioning). 0.6.0 added
[`shared::iam::IamAccessPoliciesClient`](/shared/iam#iam-access-policies)
(`/iam/v1/access_policies`), scope and tenant PRN helpers, and
`AIGatewayClient::iam_access_policies()`. 0.5.0 added `x-workspace-id` workspace
selection (defaulting to `workspace_default`) across workspace-scoped AIRS
management resource clients and `ExceptionPatternsClient`, 0.4.0 split the
generated models by product family ([model features](/getting-started/installation#model-features)),
0.3.0 adopted the December 2026 vendor specifications, and 0.2.6 added
validation diagnostics; see the [release notes](/about/release-notes). The
[0.10.0 registry verification](https://github.com/cdot65/scm-sdk-rs/blob/main/docs/releases/0.10.0/registry.json)
records the verified archive and source identity. Publication remains separate
from formal live acceptance receipts; the operations added in 0.3.0, 0.5.0, and
0.10.0 have not been run against a live tenant, while 0.6.0/0.7.0 IAM and
Workspace Service workflows, 0.8.0 Strata/Prisma Access read-only and disposable
no-commit CRUD smoke probes, and 0.9.0/0.9.1 IAM/Tenancy/Subscription/ZTNA and
Prisma Access Browser read-only + 58/58 disposable CRUD probes passed
interactive developer live checks recorded separately in the
[0.10.0 release qualification](https://github.com/cdot65/scm-sdk-rs/blob/main/docs/releases/0.10.0/README.md),
[0.9.1 release qualification](https://github.com/cdot65/scm-sdk-rs/blob/main/docs/releases/0.9.1/README.md),
[0.9.0 release qualification](https://github.com/cdot65/scm-sdk-rs/blob/main/docs/releases/0.9.0/README.md),
[0.8.0 release qualification](https://github.com/cdot65/scm-sdk-rs/blob/main/docs/releases/0.8.0/README.md),
and
[0.7.0 release qualification](https://github.com/cdot65/scm-sdk-rs/blob/main/docs/releases/0.7.0/README.md).
The [access-policy family](/airs/access-policies) remains experimental/live-unverified;
its Portkey key/control-plane contract is separate from SCM OAuth.

The [0.1.1 publication receipt](https://github.com/cdot65/scm-sdk-rs/blob/6f18529a47cc273feca1000af6e4fc0d96da757e/docs/checks/release-registry-0.1.1.json) establishes the
available G10 patch and its immutable source/archive identity. The opt-in response
policy and default behavior are retained. The 0.2.0 minor increment
is required because twelve legacy query options now fail before credentials;
[CHANGELOG](https://github.com/cdot65/scm-sdk-rs/blob/6f18529a47cc273feca1000af6e4fc0d96da757e/CHANGELOG.md) lists every migration binding.

The vendor dataplane has a separate 47-operation ledger and current contract
fixtures. It does not change the frozen TypeScript denominator or imply successful
live execution. New methods retain explicit live-unverified status.

The initial Rust version **0.1.0** was published on
[crates.io](https://crates.io/crates/scm-sdk/0.1.0). The
[publication receipt](https://github.com/cdot65/scm-sdk-rs/blob/6f18529a47cc273feca1000af6e4fc0d96da757e/docs/checks/release-registry-0.1.0.json) records its exact source
and archive checksum. The frozen parity
baseline is TypeScript SDK **0.34.0** at
`4a80dbdb3dc14365e1c25d838ac0bd139485d48c`. All 448 concrete methods and 3,820
exported capabilities have implemented native mappings. [EXPORTS.md](/developer/parity)
explains the independent validation, behavior and public-consumer evidence.

## Directional profile release

The [TypeScript 0.35.0 directional profile addition](/airs/directional-profiles) is
separate from the published 0.2.3 source. It adds two model types and two named
schemas, plus five typed field occurrences on existing profile models. This is
an additive maintenance delta; the historical 3,820 capabilities and 448 methods
remain the TypeScript 0.34.0 baseline. Publication and delivery are established by the version-specific verified receipts.

Create/update requests use the versioned current root and intentionally reject
newly known null/wrong-type values, including raw extensions that the historical
root accepted. Existing unprefixed standalone validators retain their frozen
semantics. Use the six `typescript:0.35.0:` roots documented in the guide for
current standalone validation.

Upstream TypeScript 0.35.0 response schemas also reject invalid newly known
fields. Rust profile responses intentionally preserve the older acceptance and
lossless typed projections in both `Mode::Response` and
`Mode::ResponseWithoutDefaults`. Unrepresentable values, including explicit
null, remain in extensions; omitted fields stay absent. A supplied typed value
wins over a same-key extension. Disabling response defaults changes only default
insertion, including the existing list `[]` default.

Independent pinned-Zod fixtures and local model/wire tests provide offline
compatibility evidence. Directional service behavior remains live-unverified;
historical tenant receipts do not qualify this changed source. Reviewed
publication, registry verification and remote CI remain separate delivery gates.
Existing service limitations and vendor-unsupported Red Team query bindings
retain their status.

## Separate claims

| Claim | Evidence |
| --- | --- |
| Implemented | Concrete native public API, complete options, source/test bindings |
| Offline contracts verified | Executed independent request/response, validation and lifecycle checks |
| Live accepted | Successful native workflow in the selected service deployment and tenant scope |
| Platform qualified | Actual compiler/runtime evidence for the documented target and feature set |
| Released | Accepted source, clean commit, verified archive and recorded publication |

A denied permission, unavailable provider, missing fixture or blocked service does
not become a passing live result. Experimental AgentGuard and realtime remain
explicitly labeled. Other operations retain their actual live classifications;
implementation parity alone does not advertise every service workflow as stable.
Consult [LIVE_ACCEPTANCE.md](/developer/live-qualification), the
[operation matrix](https://github.com/cdot65/scm-sdk-rs/blob/6f18529a47cc273feca1000af6e4fc0d96da757e/contracts/native-operations.json), and
[PLATFORMS.md](/developer/platforms).

## Version policy

The accepted design uses incremental public `0.x` releases. Patch releases remain
source compatible, including experimental interfaces. Breaking changes require a
new `0.y` minor version and migration notes. An experimental feature label does
not waive that policy. Additive Cargo features select code and dependencies;
they do not grant service permissions or weaken runtime security checks.

The declared minimum Rust version is 1.89 and applies to minimal builds too.
Compiler minimum, public API, feature/dependency and documented behavior changes
receive compatibility review and release notes. Supported feature combinations
are tested alongside the minimum and current pinned compiler. Platform execution
and downstream dependency resolution remain separate qualification boundaries.

Public extensible types use non-exhaustive representations where appropriate.
Responses preserve unknown fields and future vocabulary while validating known
required structure; literal discriminators stay strict. Unknown security outcomes
remain explicit. Applications own enforcement decisions and must not turn an
unfamiliar outcome into an implicit allow.

## Language adaptations

Native parity preserves capabilities through Rust interfaces: isolated client
configuration replaces a global singleton, native validation replaces exported
Zod objects, traits replace fetch/factory inputs, owned streams replace listeners,
and bounded collections retain partial results and resumable positions. The
[export ledger](https://github.com/cdot65/scm-sdk-rs/blob/6f18529a47cc273feca1000af6e4fc0d96da757e/contracts/native-exports.json) records each adaptation.

Literal objects using either reserved Serde JSON protocol key are rejected at
SDK JSON boundaries to prevent object-to-scalar coercion under feature
unification. See [the exact restriction](/core/models#reserved-json-protocol-keys).
This security adaptation does not silently discard unknown fields.

Cancellation releases local resources and can leave remote writes or billed
inference uncertain. Mutations do not inherit permissive read retries. Explicit
secret/data access and serialization preserve API data; ordinary formatting and
SDK tracing omit sensitive contents. See [FOUNDATION.md](/core/transport),
[SECURITY.md](/developer/security) and [OBSERVABILITY.md](/core/observability).

`cdot65` owns compatibility decisions, security exceptions and releases. Future
SCM product modules enter scope with their own contracts and qualification;
this AIRS baseline does not claim coverage of every SCM product API.
