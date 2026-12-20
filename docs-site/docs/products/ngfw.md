---
title: Strata Config & NGFW
---

# Strata Cloud Manager (`scm_sdk::strata`)

**Available since `scm-sdk` 0.8.0 (current: 0.10.0)** — native async Rust clients for shared Strata
Cloud Manager configuration, operations, and incidents APIs used across both
NGFW and Prisma Access deployments, achieving 100% 1:1 parity (all 75 services +
Commit/Jobs) with pinned PyPI `pan-scm-sdk 0.15.1` (Apache-2.0) and
cross-checked against pinned `PaloAltoNetworks/pan.dev` OpenAPI contracts.

## Cargo features

```toml
[dependencies]
scm = { package = "scm-sdk", version = "=0.10.0", default-features = false, features = ["reqwest-transport", "strata"] }
tokio = { version = "1", features = ["macros", "rt"] }
```

| Feature | Included Plane | Model-Only Feature |
| --- | --- | --- |
| `strata` | All 7 Strata planes (75 services + Commit/Jobs) | `models-strata` |
| `strata-operations` | `OperationsClient` (Commit/Jobs), `LocalConfigClient`, `DeviceOperationsClient` | `models-strata-operations` |
| `strata-setup` | `DeviceClient`, `FolderClient`, `LabelClient`, `SnippetClient`, `VariableClient` | `models-strata-setup` |
| `strata-objects` | All 19 shared configuration object services | `models-strata-objects` |
| `strata-security` | All 12 security policy rule & profile services | `models-strata-security` |
| `strata-identity` | All 6 identity & authentication server profile services | `models-strata-identity` |
| `strata-network` | All 30 network, VPN, zone, QoS, DNS, NAT, PBF, interface & routing services | `models-strata-network` |
| `strata-incidents` | `IncidentsClient` (Unified Incident Framework) | `models-strata-incidents` |

## Client construction

`StrataClient` accepts either OAuth2 client-credentials (`AuthContext` against
`DEFAULT_STRATA_TOKEN_ENDPOINT`) or a caller-managed bearer token
(`ClientBuilder::bearer_token`):

```rust
use scm::{
    Client, Endpoint, OriginPolicy, Secret,
    data::Patch,
    strata::{
        DEFAULT_STRATA_ENDPOINT, RuleMoveRequest, Rulebase, StrataClient,
        objects::models::address::AddressCreateModel,
        security::models::security_rules::SecurityRuleCreateModel,
    },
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

let addr = strata
    .addresses()
    .create(
        &AddressCreateModel::builder()
            .name("web-vip".into())
            .ip_netmask(Patch::Value("198.51.100.10/32".into()))
            .folder(Patch::Value("Shared".into()))
            .build()?,
        None,
    )
    .await?;

let rule = strata
    .security_rules()
    .create(
        &SecurityRuleCreateModel::builder()
            .name("allow-https".into())
            .folder(Patch::Value("Shared".into()))
            .build()?,
        Rulebase::Pre,
        None,
    )
    .await?;

strata
    .security_rules()
    .move_rule(&rule.id, &RuleMoveRequest::top(), None)
    .await?;
```

## Service planes

- **Operations (`strata::operations`):** Top-level `commit`, `commit_and_wait`, `list_jobs`, `get_job_status`, and `wait_for_job` on `StrataClient`, plus `local_config()` (versions & bounded XML download) and `device_operations()` (all 7 async dispatch + `_and_wait` helpers).
- **Setup (`strata::setup` — 5 services):** `devices()`, `folders()`, `labels()`, `snippets()`, `variables()`.
- **Objects (`strata::objects` — 19 services):** `addresses()`, `address_groups()`, `applications()` (supports both JSON integer and live predefined string `risk` values into `pub risk: i64`), `application_filters()`, `application_groups()`, `auto_tag_actions()`, `dynamic_user_groups()`, `external_dynamic_lists()`, `hip_objects()` (moves container fields to query params on `PUT`), `hip_profiles()`, `http_server_profiles()`, `log_forwarding_profiles()`, `quarantined_devices()`, `regions()`, `schedules()`, `services()`, `service_groups()`, `syslog_server_profiles()`, `tags()`.
- **Security (`strata::security` — 12 services):**
  - Rulebase clients (`?position=pre|post` + `move_rule` via `POST /{id}:move`): `security_rules()`, `decryption_rules()`, `app_override_rules()`, `authentication_rules()`.
  - Security profiles: `anti_spyware_profiles()`, `decryption_profiles()`, `dns_security_profiles()`, `file_blocking_profiles()`, `url_access_profiles()`, `url_categories()`, `vulnerability_protection_profiles()`, `wildfire_antivirus_profiles()`.
- **Identity (`strata::identity` — 6 services):** `authentication_profiles()`, `kerberos_server_profiles()`, `ldap_server_profiles()`, `radius_server_profiles()`, `saml_server_profiles()`, `tacacs_server_profiles()`.
- **Network (`strata::network` — 30 services):**
  - VPN & tunnels: `ike_crypto_profiles()`, `ike_gateways()`, `ipsec_crypto_profiles()`, `ipsec_tunnels()`.
  - Zones, QoS, DNS, NAT & PBF: `security_zones()`, `zone_protection_profiles()`, `qos_profiles()`, `qos_rules()` (supports `move_rule` via `POST /{id}:move`), `dns_proxies()`, `nat_rules()` (`?position=pre|post` on create/update/list/fetch; `DELETE /{id}` without position), `pbf_rules()`.
  - Interfaces (9): `aggregate_interfaces()`, `ethernet_interfaces()`, `layer2_subinterfaces()`, `layer3_subinterfaces()`, `loopback_interfaces()`, `tunnel_interfaces()`, `vlan_interfaces()`, `dhcp_interfaces()`, `interface_management_profiles()`.
  - Logical routers & routing profiles (10): `logical_routers()`, `bgp_address_family_profiles()`, `bgp_auth_profiles()`, `bgp_filtering_profiles()`, `bgp_redistribution_profiles()`, `bgp_route_maps()`, `bgp_route_map_redistributions()`, `ospf_auth_profiles()`, `route_access_lists()`, `route_prefix_lists()`.
- **Incidents (`strata::incidents`):** `incidents()` (`search`, `search_raw`, `get_details` with `X-PANW-Region` and `prisma-tenant` headers).

## Examples & qualification

- Offline runnable example: [examples/strata_config.rs](https://github.com/cdot65/scm-sdk-rs/blob/v0.10.0/crates/scm-sdk/examples/strata_config.rs)
- See [Prisma Access (SASE)](/products/sase) for the sibling 18-service Prisma Access namespace and [API Reference](/reference/api/strata) for module details.
- Verified with offline synthetic HTTP contract suites and ad-hoc developer live smoke probes (read-only domain sweep + disposable no-commit CRUD lifecycles for `Tag`, `Address`, `IkeCryptoProfile`, `SecurityRule` with `:move`, and `NatRule`); formal multi-tenant live acceptance remains separate (see [Live Qualification](/developer/live-qualification)).
