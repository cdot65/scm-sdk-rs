---
title: Prisma Access (SASE)
---

# Prisma Access (`scm_sdk::prisma_access`)

**Available in `scm-sdk` 0.10.0** — native async Rust clients for Palo Alto Networks
Prisma Access SASE configuration, Insights telemetry, ZTNA Connector v2.0 (37
ops), and ADEM Telemetry v2 (13 ops) APIs, backed by pinned `pan-scm-sdk 0.15.1`
and `PaloAltoNetworks/pan.dev` (`fdd6556`) OpenAPI contracts.

## Cargo features

```toml
[dependencies]
scm = { package = "scm-sdk", version = "=0.10.0", default-features = false, features = ["reqwest-transport", "prisma-access"] }
tokio = { version = "1", features = ["macros", "rt"] }
```

| Feature | Included Planes | Model-Only Feature |
| --- | --- | --- |
| `prisma-access` | `deployment`, `mobile_agent`, `insights`, `ztna`, `adem` | `models-prisma-access` |
| `prisma-access-deployment` | `scm::prisma_access::deployment` (7 services) | `models-prisma-access-deployment` |
| `prisma-access-mobile-agent` | `scm::prisma_access::mobile_agent` (13 services) | `models-prisma-access-mobile-agent` |
| `prisma-access-insights` | `scm::prisma_access::insights` (`AlertsClient` + generic `query_resource`) | `models-prisma-access-insights` |
| `prisma-access-ztna` | `scm::prisma_access::ztna` (`ZtnaClient`, 37 ZTNA Connector v2.0 endpoints) | `models-prisma-access-ztna` |
| `prisma-access-adem` | `scm::prisma_access::adem` (`AdemClient`, 13 ADEM Telemetry v2 endpoints) | `models-prisma-access-adem` |

## Authentication & explicit SASE host opt-in

`PrismaAccessClient` accepts either OAuth2 client-credentials (`AuthContext`
against `DEFAULT_STRATA_TOKEN_ENDPOINT`) or a caller-managed stateless bearer
token (`ClientBuilder::bearer_token`).

Most Prisma Access configuration routes target `DEFAULT_STRATA_ENDPOINT`
(`https://api.strata.paloaltonetworks.com`), whereas **Remote Networks**
(`/sse/config/v1/remote-networks`), **Mobile Users Locations**
(`/sse/config/v1/mobile-agent/locations`), **Mobile Users Enable**
(`/sse/config/v1/mobile-agent/enable`), **ZTNA**, and **ADEM** target
`DEFAULT_SASE_ENDPOINT` (`https://api.sase.paloaltonetworks.com`). To preserve
caller `DestinationPolicy`, those SASE-hosted clients require explicit
`.with_sase_endpoint(...)` or `.with_sase_client(...)` opt-in:

```rust
use scm::{
    Client, Endpoint, OriginPolicy, Secret,
    prisma_access::{
        Container, DEFAULT_SASE_ENDPOINT, DEFAULT_STRATA_ENDPOINT, ListOptions, PrismaAccessClient,
    },
};
use std::sync::Arc;

let strata = Endpoint::parse(DEFAULT_STRATA_ENDPOINT)?;
let sase = Endpoint::parse(DEFAULT_SASE_ENDPOINT)?;

let client = Client::builder(strata.clone())
    .bearer_token(Secret::new(token)?)
    .destination_policy(Arc::new(OriginPolicy::new(vec![strata, sase.clone()])))
    .build()?;

let pa = PrismaAccessClient::new(client)?
    .with_sase_endpoint(sase)?
    .with_region("americas")?
    .with_tenant_id("1234567890")?;

let remote_networks = pa
    .remote_networks()?
    .list(
        &ListOptions::new().container(Container::folder("Remote Networks")?),
        None,
    )
    .await?;
```

## Service planes

### Deployment (`prisma_access::deployment` — 7 services)

| Client | Accessor on `PrismaAccessClient` | Route |
| --- | --- | --- |
| `RemoteNetworksClient` | `pa.remote_networks()?` / `pa.remote_networks_at(ep)?` | `/sse/config/v1/remote-networks` (SASE host) |
| `ServiceConnectionsClient` | `pa.service_connections()` | `/config/deployment/v1/service-connections` |
| `BandwidthAllocationsClient` | `pa.bandwidth_allocations()` | `/config/deployment/v1/bandwidth-allocations` |
| `BgpRoutingClient` | `pa.bgp_routing()` | `/config/deployment/v1/bgp-routing` |
| `InternalDnsServersClient` | `pa.internal_dns_servers()` | `/config/deployment/v1/internal-dns-servers` |
| `NetworkLocationsClient` | `pa.network_locations()` | `/config/deployment/v1/locations` |
| `SharedInfrastructureSettingsClient` | `pa.shared_infrastructure_settings()` | `/config/deployment/v1/shared-infrastructure-settings` (singleton, added in 0.10.0) |

### Mobile Agent (`prisma_access::mobile_agent` — 13 services)

Folder-scoped Mobile Agent routes operate under `"Mobile Users"` (`MOBILE_USERS_FOLDER`):

- `pa.agent_profiles()` (`/config/mobile-agent/v1/agent-profiles`)
- `pa.agent_versions()` (`/config/mobile-agent/v1/agent-versions`)
- `pa.auth_settings()` (`/config/mobile-agent/v1/authentication-settings`, name-addressed `get(name)`/`update(&req)`/`delete(name)` + `move_rule` via `POST /{name}:move`)
- `pa.forwarding_profiles()` (`/config/mobile-agent/v1/forwarding-profiles`)
- `pa.forwarding_profile_destinations()`, `pa.forwarding_profile_regional_and_custom_proxies()`, `pa.forwarding_profile_source_applications()`, `pa.forwarding_profile_user_locations()`
- `pa.global_settings()` (`/config/mobile-agent/v1/global-settings`, singleton)
- `pa.infrastructure_settings()` (`/config/mobile-agent/v1/infrastructure-settings`)
- `pa.mobile_users_locations()?` / `pa.mobile_users_locations_at(ep)?` (`/sse/config/v1/mobile-agent/locations`, SASE host, added in 0.10.0)
- `pa.mobile_users_enable()?` / `pa.mobile_users_enable_at(ep)?` (`/sse/config/v1/mobile-agent/enable`, SASE host, added in 0.10.0)
- `pa.tunnel_profiles()` (`/config/mobile-agent/v1/tunnel-profiles`)

### Insights (`prisma_access::insights`)

`pa.alerts()` injects `X-PANW-Region` and `prisma-tenant` headers and provides:

- `list(&AlertListOptions, options)` / `get(alert_id, options)`
- `get_statistics(&AlertStatisticsOptions, options)` / `get_timeline(&AlertTimelineOptions, options)`
- `query(&InsightsQueryRequest, options)` and generic `query_resource(resource_path, &InsightsQueryRequest, options)` for any Prisma Access Insights v3.0 query path.
- `InsightsResponseHeader.query_input` is modeled as `Patch<TypedMap<JsonValue>>` to handle live Insights v3.0 responses that omit `header.queryInput` on unfiltered queries.

### ZTNA Connector v2.0 (`prisma_access::ztna` — 37 operations, added in 0.9.0)

`pa.ztna()?` / `pa.ztna_at(ep)?` (requiring explicit SASE opt-in) exposes all 37
ZTNA Connector v2.0 endpoints on `https://api.sase.paloaltonetworks.com`:

- `tenant()` (status, onboard), `connectors()` (CRUD + token/cert/actions),
  `connector_groups()`, `applications()`, `application_groups()`, `pools()`, and
  `site_services()`.

### ADEM Telemetry v2 (`prisma_access::adem` — 13 operations, added in 0.9.0)

`pa.adem()?` / `pa.adem_at(ep)?` (requiring explicit SASE opt-in) exposes all 13
ADEM Telemetry v2 endpoints across `users()`, `endpoints()`, `applications()`,
`insights()`, `tests()`, and `experience_scores()`.

### Prisma Access Browser convenience (`pa.browser()?`, added in 0.9.0)

When `prisma-browser` is also enabled, `pa.browser()?` and `pa.browser_at(ep)?`
return [`PrismaBrowserClient`](/products/browser) sharing the admitted SASE
origin and credentials.

## Examples & qualification

- Offline runnable example: [examples/prisma_access.rs](https://github.com/cdot65/scm-sdk-rs/blob/v0.10.0/crates/scm-sdk/examples/prisma_access.rs)
- See [Prisma Access Browser](/products/browser), [Strata Config & NGFW](/products/ngfw), and [API Reference](/reference/api/prisma-access).
- Verified with offline synthetic HTTP contract suites and ad-hoc developer read-only live smoke checks; formal multi-tenant live acceptance remains separate (see [Live Qualification](/developer/live-qualification)).
