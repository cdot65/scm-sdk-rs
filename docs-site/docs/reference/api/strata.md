---
title: Strata Config & NGFW
sidebar_position: 9
slug: /reference/api/strata
---

# Strata Config & NGFW

**Module:** `scm_sdk::strata` · **Features:** `strata` (or plane features `strata-operations`, `strata-setup`, `strata-objects`, `strata-security`, `strata-identity`, `strata-network`, `strata-incidents`)

`StrataClient::new(client)` wraps a configured SCM client authenticated via
either OAuth2 client-credentials (`AuthContext` against
`DEFAULT_STRATA_TOKEN_ENDPOINT`) or a caller-managed bearer token
(`ClientBuilder::bearer_token`), targeting `DEFAULT_STRATA_ENDPOINT`
(`https://api.strata.paloaltonetworks.com`).

| Plane | Feature | Selected entry points on `StrataClient` |
| --- | --- | --- |
| `operations` (Commit/Jobs + 2 services) | `strata-operations` | `commit`, `commit_and_wait`, `list_jobs`, `get_job_status`, `wait_for_job`, `local_config()`, `device_operations()` |
| `setup` (5 services) | `strata-setup` | `devices()`, `folders()`, `labels()`, `snippets()`, `variables()` |
| `objects` (19 services) | `strata-objects` | `addresses()`, `address_groups()`, `applications()`, `application_filters()`, `application_groups()`, `auto_tag_actions()`, `dynamic_user_groups()`, `external_dynamic_lists()`, `hip_objects()`, `hip_profiles()`, `http_server_profiles()`, `log_forwarding_profiles()`, `quarantined_devices()`, `regions()`, `schedules()`, `services()`, `service_groups()`, `syslog_server_profiles()`, `tags()` |
| `security` (12 services) | `strata-security` | Rulebase clients (`security_rules()`, `decryption_rules()`, `app_override_rules()`, `authentication_rules()` with `Rulebase::Pre`/`Post` and `move_rule`), plus all 8 security profile clients |
| `identity` (6 services) | `strata-identity` | `authentication_profiles()`, `kerberos_server_profiles()`, `ldap_server_profiles()`, `radius_server_profiles()`, `saml_server_profiles()`, `tacacs_server_profiles()` |
| `network` (30 services) | `strata-network` | VPN/tunnels (4), zones/QoS/DNS/NAT/PBF (7, including `qos_rules().move_rule` and `nat_rules()` with `Rulebase`), interfaces (9), logical routers & BGP/OSPF/route profiles (10) |
| `incidents` (1 service) | `strata-incidents` | `incidents()` (`search`, `search_raw`, `get_details` with `with_region` / `with_tenant_id`) |

## Containers, rulebases, and live wire compatibility

- Scoped services use `Container::folder(...)`, `Container::snippet(...)`, or
  `Container::device(...)` with `ListOptions` for bounded pagination (`list`,
  `list_all`, `fetch`).
- Policy rule clients (`security_rules`, `decryption_rules`, `app_override_rules`,
  `authentication_rules`, `nat_rules`) pass explicit `Rulebase::Pre` or
  `Rulebase::Post` (`?position=pre|post`) on create/update/list/fetch; rule
  ordering uses `RuleMoveRequest` (`POST /{id}:move`).
- `ApplicationResponseModel.risk` accepts both JSON integers and base-10 numeric
  strings returned by live SCM predefined applications while exposing typed
  `pub risk: i64`.
- All mutating calls (`POST`, `PUT`, `DELETE`, `commit`, `:move`) are
  non-replayable and return `RemoteOutcome::Unknown` on ambiguous transport
  failures.

See the [Strata Config & NGFW product guide](/products/ngfw) for full setup and
usage examples.

## Models and signatures

When only model features (`models`, `models-strata`, or `models-strata-<plane>`)
are enabled without client features, typed models remain available under
`scm_sdk::strata::<plane>::models`.

See the [Strata module](https://docs.rs/scm-sdk/0.10.0/scm_sdk/strata/index.html).
Hosted 0.10.0 rustdoc is built with default features; generate `--all-features`
(or `--features strata`) documentation locally using the
[API reference instructions](./index.md).
