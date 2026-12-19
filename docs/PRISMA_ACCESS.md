# Prisma Access (`scm_sdk::prisma_access`)

Parent-level Rust SDK namespace for Palo Alto Networks Prisma Access SASE configuration and telemetry APIs, derived from pinned `pan-scm-sdk 0.15.1` (Apache-2.0) and verified against official `PaloAltoNetworks/pan.dev` OpenAPI contracts (`contracts/vendor/pan-dev/fdd6556/`).

## Cargo Features

Enable the umbrella `prisma-access` feature or granular service-plane features:

| Feature | Included Planes | Model Feature |
| --- | --- | --- |
| `prisma-access` | `deployment`, `mobile_agent`, `insights` | All Prisma Access model crates |
| `prisma-access-deployment` | `scm_sdk::prisma_access::deployment` (6 services) | `models-prisma-access-deployment` |
| `prisma-access-insights` | `scm_sdk::prisma_access::insights` (`AlertsClient`) | `models-prisma-access-insights` |
| `prisma-access-mobile-agent` | `scm_sdk::prisma_access::mobile_agent` (11 services; Issue #29) | `models-prisma-access-mobile-agent` |

## Client Construction & Authentication

`PrismaAccessClient` accepts either:

1. **OAuth2 client credentials** via `Client::builder(endpoint).oauth(...)` against `DEFAULT_STRATA_TOKEN_ENDPOINT` (`https://auth.apps.paloaltonetworks.com/am/oauth2/access_token`), which automatically populates `tenant_id` from `AuthContext::tsg_id()`.
2. **Caller-managed stateless bearer token** via `Client::builder(endpoint).bearer_token(Secret::new(...)?)`, paired with `.with_tenant_id("...")` when invoking Insights endpoints that expect `prisma-tenant`.

### Explicit SASE Endpoint Opt-In (`DestinationPolicy`)

Most Prisma Access configuration APIs run on `DEFAULT_STRATA_ENDPOINT` (`https://api.strata.paloaltonetworks.com`), whereas **Remote Networks** (`/sse/config/v1/remote-networks`) targets `DEFAULT_SASE_ENDPOINT` (`https://api.sase.paloaltonetworks.com`).

To preserve caller `DestinationPolicy` guarantees, `scm-sdk` never implicitly switches hosts:

```rust
use scm_sdk::{
    Client, Endpoint, OriginPolicy, Secret,
    prisma_access::{DEFAULT_SASE_ENDPOINT, DEFAULT_STRATA_ENDPOINT, PrismaAccessClient},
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
```

Calling `pa.remote_networks()` without explicit `with_sase_endpoint(...)` or `with_sase_client(...)` fails locally with `ErrorKind::Configuration` (`RemoteOutcome::NotSent`).

## Deployment Plane (`prisma_access::deployment`)

| Client | Accessor on `PrismaAccessClient` | Route | Contract Notes |
| --- | --- | --- | --- |
| `RemoteNetworksClient` | `pa.remote_networks()?` / `pa.remote_networks_at(ep)?` | `/sse/config/v1/remote-networks` (SASE host) | Full CRUD, `list`, `list_all`, `fetch(name, container)`; supports `folder`/`snippet`/`device`; strips read-only `id` from `PUT` body. |
| `ServiceConnectionsClient` | `pa.service_connections()` | `/config/deployment/v1/service-connections` | Full CRUD, `list`, `list_all`, `fetch(name)`; always scopes queries to `folder="Service Connections"` and rejects conflicting containers locally. |
| `BandwidthAllocationsClient` | `pa.bandwidth_allocations()` | `/config/deployment/v1/bandwidth-allocations` | `create` (`POST`), `update` (`PUT` without `/{id}`), `get`/`fetch` (`GET ?name=`), `delete(name, spn_name_list)` (`DELETE ?name=&spn_name_list=`), `list`, `list_all`. |
| `BgpRoutingClient` | `pa.bgp_routing()` | `/config/deployment/v1/bgp-routing` | Singleton config: `get` (`GET`), `create`/`update` (`PUT` rejecting empty payloads locally), `delete` (`PUT` default reset payload). |
| `InternalDnsServersClient` | `pa.internal_dns_servers()` | `/config/deployment/v1/internal-dns-servers` | Full CRUD, `list`, `list_all`, `fetch(name)` (no container query parameter). |
| `NetworkLocationsClient` | `pa.network_locations()` | `/config/deployment/v1/locations` | Read-only: `list` decodes the direct JSON array response (`Vec<NetworkLocationModel>`), `fetch(value)` matches case-insensitively. |

## Insights Plane (`prisma_access::insights`)

`pa.alerts()` returns `AlertsClient`, attaching `X-PANW-Region` (default `"americas"`, overridable via `with_region`) and `prisma-tenant` (from OAuth2 `tsg_id` or `with_tenant_id`) on every request:

- `alerts.list(&AlertListOptions, options)` — builds filtered property queries against `/insights/v3.0/resource/query/prisma_sase_external_alerts_current` and decodes `Vec<Alert>`.
- `alerts.get(alert_id, options)` — queries by exact `alert_id` (`count = 1`), returning `Ok(None)` when absent.
- `alerts.get_statistics(&AlertStatisticsOptions, options)` — grouped `distinct_count` statistics (`Vec<AlertStatistic>`).
- `alerts.get_timeline(&AlertTimelineOptions, options)` — histogram bucket timeline statistics (`Vec<AlertStatistic>`).
- `alerts.query(&InsightsQueryRequest, options)` — typed raw query against the alerts resource returning `InsightsResponse`.
- `alerts.query_resource(resource_path, &InsightsQueryRequest, options)` — generic `POST /insights/v3.0/resource/query/{resource_path}` query supporting all Prisma Access Insights v3.0 resources while validating every `/`-separated segment against path traversal locally before dispatch.

## Safety & Verification Status

- All generated models and option builders enforce redacted `Debug` formatting, unknown-field preservation (`Extensions<JsonValue>`), and explicit presence (`Optional<T>` / `Patch<T>`).
- Mutations (`POST`, `PUT`, `DELETE`) are never replayed automatically on ambiguous failures (`RemoteOutcome::Unknown`).
- Validation errors fail locally before authentication or transport dispatch (`ErrorKind::Validation`, `RemoteOutcome::NotSent`).
- **Evidence note:** Verified with offline synthetic HTTP contract tests (`crates/scm-sdk/tests/prisma_access_deployment_contracts.rs`, `crates/scm-sdk/tests/prisma_access_insights_contracts.rs`) against pinned `pan-scm-sdk 0.15.1` and `pan.dev` specs. Live tenant verification has not been executed for Prisma Access deployment/insights endpoints.
