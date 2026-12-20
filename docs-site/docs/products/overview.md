# Strata Cloud Manager products

`scm-sdk` is organized around Strata Cloud Manager, providing native async Rust
clients for **Prisma AIRS**, **Prisma Access (SASE, ZTNA, ADEM)**, **Prisma
Access Browser**, **Strata Cloud Manager configuration & operations**, and
shared **IAM**, **Tenancy**, **Subscription**, and **DLP** services.

The crate is community-maintained and is not an official Palo Alto Networks SDK.

## Available in 0.10.0

| Area | Rust module | Cargo feature | Start here |
| --- | --- | --- | --- |
| AIRS runtime security | `scm::airs::scan` | `scan` — default | [Scanning](/airs/scanning) |
| AIRS management | `scm::airs::management` | `management` | [Management](/airs/management) |
| AIRS Red Teaming | `scm::airs::red_team` | `red-team` | [Red Teaming](/airs/red-team) |
| AIRS Model Security | `scm::airs::model_security` | `model-security` | [Model Security](/airs/model-security) |
| AI Gateway | `scm::airs::gateway` | `gateway` | [Gateway](/airs/gateway) |
| Prisma Access (SASE) | `scm::prisma_access` | `prisma-access` *(or granular `prisma-access-*`)* | [Prisma Access (SASE)](/products/sase) |
| Prisma Access Browser | `scm::prisma_browser` | `prisma-browser` | [Prisma Access Browser](/products/browser) |
| Strata Config & NGFW | `scm::strata` | `strata` *(or granular `strata-*`)* | [Strata Config & NGFW](/products/ngfw) |
| Shared DLP | `scm::dlp` | `dlp` | [DLP](/shared/dlp) |
| Shared IAM | `scm::shared::iam` | `iam` | [IAM](/shared/iam) |
| Shared Tenancy & Subscription | `scm::shared::tenancy`, `scm::shared::subscription` | `tenancy`, `subscription` | [Tenancy & Subscription](/shared/tenancy-subscription) |

Runtime scanning supports synchronous scans, asynchronous batches, and result
and report queries. Management, Red Teaming, Model Security, and Gateway each
have their own resources and authentication requirements. Consult their guides
before sharing a client or selecting a service endpoint.

AgentGuard and realtime capabilities are experimental and feature-gated.
Experimental Gateway access-policy APIs also have separate qualification
limitations. Enabling a feature does not establish that a tenant has access to
every service workflow.

## How coverage is described

The SDK has a frozen TypeScript compatibility baseline plus separately pinned
vendor OpenAPI updates. Native implementation, offline contract coverage, and
successful live service calls are distinct claims.

OpenAPI documents are used to identify additions and changed contracts. Existing
SDK functionality is retained when it is absent from a newer vendor document.
Per-product documentation records relevant compatibility differences and live
qualification limitations.

## Parity baselines

- **Prisma AIRS:** Frozen `@cdot65/prisma-airs-sdk` `0.34.0` baseline (448 methods, 3,820 exports) plus separately pinned December 2026 vendor OpenAPI adoptions and live-verified IAM / Workspace Service updates.
- **Prisma Access & Strata Cloud Manager:** 100% 1:1 service parity (93/93 services + Commit/Jobs) with pinned PyPI `pan-scm-sdk 0.15.1` (Apache-2.0), cross-checked against pinned `PaloAltoNetworks/pan.dev` OpenAPI contracts (`contracts/vendor/pan-dev/fdd6556/`).

## Start building

Install only the product features your application needs. All implemented
clients use the native Rust foundation, with application-owned async execution
and explicit credentials.

- [Installation and feature selection](/getting-started/installation)
- [First runtime scan](/getting-started/quick-start)
- [Configuration and authentication](/getting-started/configuration)
- [Rust API reference](/reference/api/)
