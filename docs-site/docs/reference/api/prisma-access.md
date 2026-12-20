---
title: Prisma Access (SASE)
sidebar_position: 8
slug: /reference/api/prisma-access
---

# Prisma Access (SASE)

**Module:** `scm_sdk::prisma_access` · **Features:** `prisma-access` (or plane features `prisma-access-deployment`, `prisma-access-mobile-agent`, `prisma-access-insights`, `prisma-access-ztna`, `prisma-access-adem`)

`PrismaAccessClient::new(client)` wraps a configured SCM client authenticated
via either OAuth2 client-credentials (`AuthContext` against
`DEFAULT_STRATA_TOKEN_ENDPOINT`) or a caller-managed bearer token
(`ClientBuilder::bearer_token`).

| Plane | Feature | Accessors on `PrismaAccessClient` |
| --- | --- | --- |
| `deployment` (7 services) | `prisma-access-deployment` | `remote_networks()?` / `remote_networks_at(ep)?`, `service_connections()`, `bandwidth_allocations()`, `bgp_routing()`, `internal_dns_servers()`, `network_locations()`, `shared_infrastructure_settings()` |
| `mobile_agent` (13 services) | `prisma-access-mobile-agent` | `agent_profiles()`, `agent_versions()`, `auth_settings()`, `forwarding_profiles()`, `forwarding_profile_destinations()`, `forwarding_profile_regional_and_custom_proxies()`, `forwarding_profile_source_applications()`, `forwarding_profile_user_locations()`, `global_settings()`, `infrastructure_settings()`, `mobile_users_locations()?` / `mobile_users_locations_at(ep)?`, `mobile_users_enable()?` / `mobile_users_enable_at(ep)?`, `tunnel_profiles()` |
| `insights` (1 service) | `prisma-access-insights` | `alerts()` (`list`, `get`, `get_statistics`, `get_timeline`, `query`, `query_resource`) |
| `ztna` (37 ops, added in 0.9.0) | `prisma-access-ztna` | `ztna()?` / `ztna_at(ep)?` (`tenant`, `connectors`, `connector_groups`, `applications`, `application_groups`, `pools`, `site_services`) |
| `adem` (13 ops, added in 0.9.0) | `prisma-access-adem` | `adem()?` / `adem_at(ep)?` (`users`, `endpoints`, `applications`, `insights`, `tests`, `experience_scores`) |
| Browser convenience (added in 0.9.0) | `prisma-browser` | `browser()?` / `browser_at(ep)?` → [`PrismaBrowserClient`](./prisma-browser.md) |

## Explicit SASE host opt-in

Most Prisma Access configuration routes use `DEFAULT_STRATA_ENDPOINT`
(`https://api.strata.paloaltonetworks.com`), whereas Remote Networks
(`/sse/config/v1/remote-networks`), Mobile Users Locations
(`/sse/config/v1/mobile-agent/locations`), Mobile Users Enable
(`/sse/config/v1/mobile-agent/enable`), ZTNA, and ADEM target
`DEFAULT_SASE_ENDPOINT` (`https://api.sase.paloaltonetworks.com`). Callers opt
into the SASE origin explicitly via `.with_sase_endpoint(endpoint)` or
`.with_sase_client(client)` with an admitting `DestinationPolicy`; calling any
SASE-hosted accessor without SASE opt-in returns a local validation error before
any request is sent.

Use `.with_region(...)` and `.with_tenant_id(...)` on `PrismaAccessClient` to
set `X-PANW-Region` and `prisma-tenant` headers for Insights queries. See the
[Prisma Access product guide](/products/sase) for full setup and usage examples.

## Models and signatures

When only model features (`models`, `models-prisma-access`, or
`models-prisma-access-<plane>`) are enabled without client features, typed
models remain available under `scm_sdk::prisma_access::<plane>::models`.

See the [Prisma Access module](https://docs.rs/scm-sdk/0.10.0/scm_sdk/prisma_access/index.html).
Hosted 0.10.0 rustdoc is built with default features; generate `--all-features`
(or `--features prisma-access`) documentation locally using the
[API reference instructions](./index.md).
