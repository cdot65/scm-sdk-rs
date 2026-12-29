# Strata Cloud Manager (`scm_sdk::strata`)

Parent-level Rust SDK namespace for Palo Alto Networks Strata Cloud Manager (SCM) configuration, operations, and incidents APIs, derived from pinned `pan-scm-sdk 0.15.1` (Apache-2.0) and cross-checked against official `PaloAltoNetworks/pan.dev` OpenAPI contracts (`contracts/vendor/pan-dev/fdd6556/`).

## Cargo Features

Enable the umbrella `strata` feature or individual domain features:

| Feature | Included Plane | Model Feature |
| --- | --- | --- |
| `strata` | All Strata planes (`operations`, `setup`, `objects`, `security`, `identity`, `network`, `incidents`) | All Strata model features |
| `strata-operations` | `OperationsClient` (Commit/Jobs), `LocalConfigClient`, `DeviceOperationsClient` | `models-strata-operations` |
| `strata-setup` | `DeviceClient`, `FolderClient`, `LabelClient`, `SnippetClient`, `VariableClient` | `models-strata-setup` |
| `strata-incidents` | `IncidentsClient` (Unified Incident Framework) | `models-strata-incidents` |
| `strata-objects` | Shared configuration objects (all 19 services) | `models-strata-objects` |
| `strata-security` | Security policies & profiles (all 12 services) | `models-strata-security` |
| `strata-identity` | Identity & authentication profiles (all 6 services) | `models-strata-identity` |
| `strata-network` | Networking, VPN tunnels, zones, QoS, DNS, NAT, PBF, interfaces & routing (all 30 services) | `models-strata-network` |

## Client Construction & Authentication

`StrataClient` accepts either OAuth2 client-credentials (`AuthContext` against `DEFAULT_STRATA_TOKEN_ENDPOINT`) or a caller-managed bearer token (`ClientBuilder::bearer_token`).

```rust
use scm_sdk::{
    Client, Endpoint, OriginPolicy, Secret,
    strata::{DEFAULT_STRATA_ENDPOINT, StrataClient},
};
use std::sync::Arc;

let strata_ep = Endpoint::parse(DEFAULT_STRATA_ENDPOINT)?;
let client = Client::builder(strata_ep.clone())
    .bearer_token(Secret::new(token)?)
    .destination_policy(Arc::new(OriginPolicy::new(vec![strata_ep])))
    .build()?;

let strata = StrataClient::new(client)?
    .with_region("americas")?
    .with_tenant_id("1234567890")?;
```

When OAuth2 is configured on `Client`, `tenant_id` is automatically populated from `AuthContext::tsg_id()`.

## Operations Plane (`strata::operations`)

- **Commit & Jobs (`strata.operations()` + top-level convenience methods on `StrataClient`):**
  - `commit(&CandidatePushRequestModel, options)` — `POST /config/operations/v1/config-versions/candidate:push` (non-replayable; validates folders, admins, and 1–255 char description locally).
  - `commit_and_wait(&CandidatePushRequestModel, &JobPollOptions, options)` — pushes candidate config and polls until `status_str == "FIN"`.
  - `list_jobs(limit, offset, parent_id, options)` — `GET /config/operations/v1/jobs` with optional client-side `parent_id` filtering.
  - `get_job_status(job_id, options)` / `wait_for_job(job_id, &JobPollOptions, options)` — `GET /config/operations/v1/jobs/{job_id}` honoring timeout (`ErrorKind::Deadline`) and `Session` cancellation (`ErrorKind::Cancelled`).
- **Local Config (`strata.local_config()`):**
  - `list_versions(device_serial, options)` — `GET /operations/v1/local-config/versions?device=...` (validates 14–15 digit serial locally).
  - `download(device_serial, version, options)` — `GET /operations/v1/local-config/download?device=...&version=...` returning bounded `bytes::Bytes` enforcing `Limits::max_response_bytes`.
- **Device Operations (`strata.device_operations()`):**
  - `get_job_status(job_id, options)` and `wait_for_job(job_id, &JobPollOptions, options)` (`GET /operations/v1/device/jobs/{job_id}`).
  - All 7 non-replayable async dispatch methods + `_and_wait` bounded polling counterparts (locally validating 1–5 device serial numbers of 14–15 ASCII digits):
    - `route_table` (`/operations/v1/jobs/route-table`)
    - `fib_table` (`/operations/v1/jobs/fib-table`)
    - `dns_proxy` (`/operations/v1/jobs/dns-proxy`)
    - `device_interfaces` (`/operations/v1/jobs/device-interfaces`)
    - `device_rules` (`/operations/v1/jobs/device-rules`)
    - `bgp_policy_export` (`/operations/v1/jobs/bgp-policy-export`)
    - `logging_service_status` (`/operations/v1/jobs/logging-service-forwarding-status`)

## Setup Plane (`strata::setup`)

| Client | Accessor on `StrataClient` | Route | Contract Notes |
| --- | --- | --- | --- |
| `DeviceClient` | `strata.devices()` | `/config/setup/v1/devices` | `get`, `update`, `list`, `list_all`, `fetch` (no create/delete; field names as the service spells them, also `available_licensess` and `gp_client_verion`; decodes both `{...}` and single-element `[{...}]` responses). |
| `FolderClient` | `strata.folders()` | `/config/setup/v1/folders` | Full CRUD + `list`/`list_all`/`fetch`; manage folder snippet associations via `snippets` on `FolderUpdateModel`. |
| `LabelClient` | `strata.labels()` | `/config/setup/v1/labels` | Full CRUD + `list`/`list_all`/`fetch` (handles single-element array responses on `PUT`). |
| `SnippetClient` | `strata.snippets()` | `/config/setup/v1/snippets` | Full CRUD + `list`/`list_all`/`fetch`. |
| `VariableClient` | `strata.variables()` | `/config/setup/v1/variables` | Full CRUD + container-scoped `list`/`list_all`/`fetch(name, container)` (`folder`, `snippet`, or `device`). |

## Objects Plane (`strata::objects`)

All 19 SCM configuration object services are exposed on `StrataClient` under `strata-objects`:

- Standard `folder`/`snippet`/`device` CRUD + `list`/`list_all`/`fetch`: `addresses()`, `address_groups()`, `application_groups()`, `auto_tag_actions()`, `dynamic_user_groups()`, `external_dynamic_lists()`, `hip_profiles()`, `http_server_profiles()`, `log_forwarding_profiles()`, `regions()`, `schedules()`, `services()`, `service_groups()`, `syslog_server_profiles()`, `tags()`.
- `folder`/`snippet`-only CRUD + `list`/`list_all`/`fetch` (rejects `Container::Device` locally): `applications()`, `application_filters()`.
- `hip_objects()` — extracts `folder`/`snippet`/`device` fields into query parameters on `PUT /{id}` per SCM wire contract.
- `quarantined_devices()` — `create`, `list(host_id, serial_number)` (direct JSON array), and `delete(host_id)` (`DELETE ?host_id=...`).

## Security Plane (`strata::security`)

All 12 SCM security policy and profile services are exposed on `StrataClient` under `strata-security`:

- Rulebase policies (`?position=pre|post` on create/update/list/fetch/delete + `move_rule` via `POST /{id}:move`): `security_rules()`, `decryption_rules()`, `app_override_rules()`, `authentication_rules()`.
- Security profiles (`folder`/`snippet`/`device` CRUD + `list`/`list_all`/`fetch`): `anti_spyware_profiles()`, `decryption_profiles()`, `dns_security_profiles()`, `file_blocking_profiles()`, `url_access_profiles()`, `url_categories()`, `vulnerability_protection_profiles()`, `wildfire_antivirus_profiles()`.

## Identity Plane (`strata::identity`)

All 6 SCM identity server/authentication profile services are exposed on `StrataClient` under `strata-identity` (`folder`/`snippet`/`device` CRUD + `list`/`list_all`/`fetch`):

- `authentication_profiles()`, `kerberos_server_profiles()`, `ldap_server_profiles()`, `radius_server_profiles()`, `saml_server_profiles()`, `tacacs_server_profiles()`.

## Network Plane (`strata::network`)

All 30 SCM network configuration services are exposed on `StrataClient` under `strata-network` (`folder`/`snippet`/`device` container scope):

- **VPN & Tunnels:** `ike_crypto_profiles()`, `ike_gateways()`, `ipsec_crypto_profiles()`, `ipsec_tunnels()`.
- **Zones, QoS, DNS & PBF:** `security_zones()`, `zone_protection_profiles()`, `qos_profiles()`, `qos_rules()` (supports `move_rule` via `POST /{id}:move`), `dns_proxies()`, `pbf_rules()`.
- **NAT Rules:** `nat_rules()` (`?position=pre|post` on create/update/list/fetch; `DELETE /{id}` without a position query parameter).
- **Interfaces:** `aggregate_interfaces()`, `ethernet_interfaces()`, `layer2_subinterfaces()`, `layer3_subinterfaces()`, `loopback_interfaces()`, `tunnel_interfaces()`, `vlan_interfaces()`, `dhcp_interfaces()`, `interface_management_profiles()`.
- **Logical Routers & Routing Profiles:** `logical_routers()`, `bgp_address_family_profiles()`, `bgp_auth_profiles()`, `bgp_filtering_profiles()`, `bgp_redistribution_profiles()`, `bgp_route_maps()`, `bgp_route_map_redistributions()`, `ospf_auth_profiles()`, `route_access_lists()`, `route_prefix_lists()`.

## Incidents Plane (`strata::incidents`)

`strata.incidents()` returns `IncidentsClient`, injecting `X-PANW-Region` and `prisma-tenant` headers on every request:

- `search(&IncidentSearchOptions, options)` / `search_raw(&IncidentSearchRequestModel, options)` — `POST /incidents/v1/search`.
- `get_details(incident_id, options)` — `GET /incidents/v1/details/{incident_id}` with local path-traversal validation.

## Safety & Verification Status

- All generated models preserve unknown response fields (`Extensions<JsonValue>`), distinguish omitted vs. `null` vs. value (`Optional<T>` / `Patch<T>`), and redact ordinary `Debug` output.
- Mutations (`POST`, `PUT`, `DELETE`) are never replayed automatically on ambiguous failures (`RemoteOutcome::Unknown`).
- Validation errors fail locally before authentication or transport dispatch (`ErrorKind::Validation`, `RemoteOutcome::NotSent`).
- **Offline example & parity check:** See [`crates/scm-sdk/examples/strata_config.rs`](../crates/scm-sdk/examples/strata_config.rs) (`cargo run --example strata_config --no-default-features --features strata`) and `python3 tools/verify_pan_scm_sdk_parity.py` (verifies 93/93 `pan-scm-sdk 0.15.1` services + Commit/Jobs).
- **Live wire compatibility:** `ApplicationResponseModel.risk` accepts both JSON integers and base-10 numeric strings (as returned by live SCM for predefined applications) while preserving `pub risk: i64`.
- **Corrected models:** The service differs from `pan-scm-sdk 0.15.1` in fields of DNS proxies, interface management profiles, route prefix lists, BGP route maps and their redistributions, logical routers, applications, application filters, HIP objects, services, regions, HTTP server profiles and devices. The models follow the service there, as tried on one real tenant on 2026-12-28/29 with raw requests, or else the vendor's specification. [`contracts/pan-scm-sdk-corrections.json`](../contracts/pan-scm-sdk-corrections.json) says which, for each field. The models themselves were tried on that tenant on 2026-12-29: test items were made, read and sent back unchanged, without a loss that is not documented. HIP objects, HTTP server profiles, regions and services were not updated, and devices were only read. The raw request client carried those requests; through the resource clients, such as `applications()`, the corrected models were tried only with invented answers (`strata_live_verified_models_contracts.rs`).
- **Applications of the vendor:** The vendor's own applications (snippet `predefined-snippet`) come back with the old names, such as `evasive`, `ports` and a top-level `ident_by_ip_protocol`, and with `tag` as an object. Applications that somebody made come back with the new ones, such as `evasive_behavior` and `default.port`. `ApplicationResponseModel` types both, and the names of the other form are unset; the models for a request have only the new names. The fields of both forms, the timeouts, `parent_app` and `signature` are an `OpenValue`: only 1,000 of 5,630 applications of the vendor were counted for their types, and `OpenValue::Unknown` keeps a value of another type instead of failing the list.
- **AS path numbers:** The service takes the numbers of `aspath_prepend` as whole numbers or texts. Route maps give back whole numbers, and redistributions texts, so both types have both forms.
- **Evidence note:** Verified with offline synthetic HTTP contract tests (`strata_foundation_contracts.rs`, `strata_setup_ops_incidents_contracts.rs`, `strata_objects_contracts.rs`, `strata_security_identity_contracts.rs`, `strata_network_core_contracts.rs`, `strata_network_routing_interfaces_contracts.rs`) against pinned `pan-scm-sdk 0.15.1` and `pan.dev` specs. Ad-hoc developer live smoke probes exercised read-only listing across Strata domains and disposable no-commit CRUD lifecycles for `Tag`, `Address`, `IkeCryptoProfile`, `SecurityRule` (including `:move`), and `NatRule`; full multi-tenant release qualification remains tracked separately.
