# Prisma Access (`scm_sdk::prisma_access`)

Parent-level Rust SDK namespace for Palo Alto Networks Prisma Access SASE configuration and telemetry APIs, derived from pinned `pan-scm-sdk 0.15.1` (Apache-2.0) and verified against official `PaloAltoNetworks/pan.dev` OpenAPI contracts (`contracts/vendor/pan-dev/fdd6556/`).

## Cargo Features

Enable the umbrella `prisma-access` feature or granular service-plane features:

| Feature | Included Planes | Model Feature |
| --- | --- | --- |
| `prisma-access` | `deployment`, `mobile_agent`, `insights` | All Prisma Access model crates |
| `prisma-access-deployment` | `scm_sdk::prisma_access::deployment` (7 services) | `models-prisma-access-deployment` |
| `prisma-access-insights` | `scm_sdk::prisma_access::insights` (`AlertsClient`) | `models-prisma-access-insights` |
| `prisma-access-mobile-agent` | `scm_sdk::prisma_access::mobile_agent` (13 services) | `models-prisma-access-mobile-agent` |

## Client Construction & Authentication

`PrismaAccessClient` accepts either:

1. **OAuth2 client credentials** via `Client::builder(endpoint).oauth(...)` against `DEFAULT_STRATA_TOKEN_ENDPOINT` (`https://auth.apps.paloaltonetworks.com/am/oauth2/access_token`), which automatically populates `tenant_id` from `AuthContext::tsg_id()`.
2. **Caller-managed stateless bearer token** via `Client::builder(endpoint).bearer_token(Secret::new(...)?)`, paired with `.with_tenant_id("...")` when invoking Insights endpoints that expect `prisma-tenant`.

### Explicit SASE Endpoint Opt-In (`DestinationPolicy`)

Most Prisma Access configuration APIs run on `DEFAULT_STRATA_ENDPOINT` (`https://api.strata.paloaltonetworks.com`), whereas **Remote Networks** (`/sse/config/v1/remote-networks`), **Mobile Users Locations** (`/sse/config/v1/mobile-agent/locations`), and **Mobile Users Enablement** (`/sse/config/v1/mobile-agent/enable`) target `DEFAULT_SASE_ENDPOINT` (`https://api.sase.paloaltonetworks.com`).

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
| `SharedInfrastructureSettingsClient` | `pa.shared_infrastructure_settings()` | `/config/deployment/v1/shared-infrastructure-settings` | Singleton config: `get` (`GET`) and `update` (`PUT`, rejecting empty payloads and oversized/blank connector CIDR block lists locally). |

## Insights Plane (`prisma_access::insights`)

`pa.alerts()` returns `AlertsClient`, attaching `X-PANW-Region` (default `"americas"`, overridable via `with_region`) and `prisma-tenant` (from OAuth2 `tsg_id` or `with_tenant_id`) on every request:

- `alerts.list(&AlertListOptions, options)` — builds filtered property queries against `/insights/v3.0/resource/query/prisma_sase_external_alerts_current` and decodes `Vec<Alert>`.
- `alerts.get(alert_id, options)` — queries by exact `alert_id` (`count = 1`), returning `Ok(None)` when absent.
- `alerts.get_statistics(&AlertStatisticsOptions, options)` — grouped `distinct_count` statistics (`Vec<AlertStatistic>`).
- `alerts.get_timeline(&AlertTimelineOptions, options)` — histogram bucket timeline statistics (`Vec<AlertStatistic>`).
- `alerts.query(&InsightsQueryRequest, options)` — typed raw query against the alerts resource returning `InsightsResponse`.
- `alerts.query_resource(resource_path, &InsightsQueryRequest, options)` — generic `POST /insights/v3.0/resource/query/{resource_path}` query supporting all Prisma Access Insights v3.0 resources while validating every `/`-separated segment against path traversal locally before dispatch.

## Mobile Agent Plane (`prisma_access::mobile_agent`)

All folder-scoped Mobile Agent configuration APIs operate within `MOBILE_USERS_FOLDER` (`"Mobile Users"`). Requests omit any conflicting container locally with `ErrorKind::Validation` (`RemoteOutcome::NotSent`) and support both paginated `{"data": [...]}` envelopes and direct JSON array responses.

| Client | Accessor on `PrismaAccessClient` | Route | Contract Notes |
| --- | --- | --- | --- |
| `AgentProfilesClient` | `pa.agent_profiles()` | `/config/mobile-agent/v1/agent-profiles` | Name-addressed (no `/{id}`): `create`/`update` (`?folder=Mobile Users`; `update` accepts empty `200 OK`), `list`/`list_all`/`fetch`, `delete(name)` (`?name=&folder=`). |
| `AgentVersionsClient` | `pa.agent_versions()` | `/config/mobile-agent/v1/agent-versions` | Read-only: `get` (`AgentVersionsModel`), `list` (`Vec<String>`), `fetch(version)` (case-insensitive exact match). |
| `AuthSettingsClient` | `pa.auth_settings()` | `/config/mobile-agent/v1/authentication-settings` | Name-addressed (API returns no `id`, no `/{id}` routes): `create`/`update` (`?folder=Mobile Users`, popping `folder` from body; `update` validates non-empty `name` locally and accepts empty `200 OK`), `get`/`fetch` (`?name=&folder=`), `list`/`list_all`, `delete(name)` (`?name=&folder=`), and `move_rule` (`POST /{encoded_name}:move?folder=Mobile Users`). |
| `ForwardingProfilesClient` | `pa.forwarding_profiles()` | `/config/mobile-agent/v1/forwarding-profiles` | Folder-scoped full CRUD + `list`/`list_all`/`fetch`. |
| `ForwardingProfileDestinationsClient` | `pa.forwarding_profile_destinations()` | `/config/mobile-agent/v1/forwarding-profile-destinations` | Folder-scoped full CRUD + `list`/`list_all`/`fetch`. |
| `ForwardingProfileRegionalAndCustomProxiesClient` | `pa.forwarding_profile_regional_and_custom_proxies()` | `/config/mobile-agent/v1/forwarding-profile-regional-and-custom-proxies` | Folder-scoped full CRUD + `list`/`list_all`/`fetch`. |
| `ForwardingProfileSourceApplicationsClient` | `pa.forwarding_profile_source_applications()` | `/config/mobile-agent/v1/forwarding-profile-source-applications` | Folder-scoped full CRUD + `list`/`list_all`/`fetch`. |
| `ForwardingProfileUserLocationsClient` | `pa.forwarding_profile_user_locations()` | `/config/mobile-agent/v1/forwarding-profile-user-locations` | Folder-scoped full CRUD + `list`/`list_all`/`fetch`. |
| `GlobalSettingsClient` | `pa.global_settings()` | `/config/mobile-agent/v1/global-settings` | Singleton: `get` (`GET`) and `update` (`PUT`, rejecting empty payloads locally and accepting empty `200 OK`). |
| `InfrastructureSettingsClient` | `pa.infrastructure_settings()` | `/config/mobile-agent/v1/infrastructure-settings` | Name-addressed (no `/{id}`): `create`/`update` (empty `201`/`200` supported), `list(name)` (requires `name` + `folder`, flattens nested arrays), `fetch(name)`, `delete(name)`. |
| `TunnelProfilesClient` | `pa.tunnel_profiles()` | `/config/mobile-agent/v1/tunnel-profiles` | Name-addressed (no `/{id}`): `create`/`update` (`?folder=Mobile Users`), `list`/`list_all`/`fetch`, `delete(name)`. |
| `MobileUsersLocationsClient` | `pa.mobile_users_locations()?` / `pa.mobile_users_locations_at(ep)?` | `/sse/config/v1/mobile-agent/locations` (SASE host) | `get`/`list` (`GET ?folder=Mobile Users`, accepting paginated envelope, array, or singleton object) and `update` (`PUT ?folder=Mobile Users`, accepting empty `200 OK`). |
| `MobileUsersEnableClient` | `pa.mobile_users_enable()?` / `pa.mobile_users_enable_at(ep)?` | `/sse/config/v1/mobile-agent/enable` (SASE host) | `get` (`GET` → `MobileUsersEnableStatus`) and `enable` (`POST`, non-replayable, accepting empty `201 Created` or JSON status). |

## Safety & Verification Status

- All generated models and option builders enforce redacted `Debug` formatting, unknown-field preservation (`Extensions<JsonValue>`), and explicit presence (`Optional<T>` / `Patch<T>`).
- Mutations (`POST`, `PUT`, `DELETE`) are never replayed automatically on ambiguous failures (`RemoteOutcome::Unknown`).
- Validation errors fail locally before authentication or transport dispatch (`ErrorKind::Validation`, `RemoteOutcome::NotSent`).
- **Offline example & parity check:** See [`crates/scm-sdk/examples/prisma_access.rs`](../crates/scm-sdk/examples/prisma_access.rs) (`cargo run --example prisma_access --no-default-features --features prisma-access`) and `python3 tools/verify_pan_scm_sdk_parity.py` (verifies 93/93 `pan-scm-sdk 0.15.1` services + Commit/Jobs).
- **Live wire compatibility:** `InsightsResponseHeader.query_input` is modeled as `Patch<TypedMap<JsonValue>>` because live Prisma Access Insights v3.0 omits `header.queryInput` when queries contain no `filter`.
- **Evidence note:** Verified with offline synthetic HTTP contract tests (`crates/scm-sdk/tests/prisma_access_deployment_contracts.rs`, `crates/scm-sdk/tests/prisma_access_insights_contracts.rs`, `crates/scm-sdk/tests/prisma_access_mobile_agent_contracts.rs`) against pinned `pan-scm-sdk 0.15.1` and `pan.dev` specs. Ad-hoc developer live read-only smoke probes verified Deployment, Mobile Agent, and Insights (`alerts.list`, `get_statistics`, `get_timeline`) endpoints; full multi-tenant live acceptance remains tracked separately.
