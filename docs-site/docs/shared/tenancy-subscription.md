---
title: Tenancy & Subscription
---

# Shared Tenancy & Subscription (`shared::tenancy`, `shared::subscription`)

**Available in `scm-sdk` 0.9.0** — native async Rust clients for shared Strata
Cloud Manager Tenancy Service Group (TSG) hierarchy management and Subscription
/ Licensing inventory on `https://api.sase.paloaltonetworks.com`.

## Cargo features

```toml
[dependencies]
scm = { package = "scm-sdk", version = "=0.10.0", default-features = false, features = ["reqwest-transport", "tenancy", "subscription"] }
tokio = { version = "1", features = ["macros", "rt"] }
```

| Feature | Rust Module | Model-Only Feature | Entry Points |
| --- | --- | --- | --- |
| `tenancy` | `scm::shared::tenancy` | `models-tenancy` | `TenantServiceGroupsClient` |
| `subscription` | `scm::shared::subscription` | `models-subscription` | `InstancesClient`, `LicensesClient` |

Both namespaces accept either SCM OAuth2 client-credentials (`AuthContext`) or a
caller-managed bearer token (`ClientBuilder::bearer_token`) against an
explicitly admitted SASE endpoint (`DEFAULT_TENANCY_ENDPOINT` /
`DEFAULT_SUBSCRIPTION_ENDPOINT`, both `https://api.sase.paloaltonetworks.com`).

## Tenancy Service Groups (`shared::tenancy`)

Backed by pinned `pan.dev` (`fdd6556`) `scm/tenancy/*` OpenAPI specs
(`/tenancy/v1/tenant_service_groups`):

- `list(hierarchy: Option<bool>, options)` — list tenant service groups (`GET /tenancy/v1/tenant_service_groups`)
- `create(&TsgCreateRequest, options)` — create a child TSG (`POST /tenancy/v1/tenant_service_groups`)
- `get(tsg_id, options)` — fetch TSG details (`GET /tenancy/v1/tenant_service_groups/{tsg_id}`)
- `update(tsg_id, &TsgUpdateRequest, options)` — update TSG settings (`PUT /tenancy/v1/tenant_service_groups/{tsg_id}`)
- `delete(tsg_id, options)` — delete a TSG (`DELETE /tenancy/v1/tenant_service_groups/{tsg_id}`)
- `list_ancestors(tsg_id, &TsgAncestorsOptions, options)` — traverse parent hierarchy (`GET .../ancestors`)
- `list_children(tsg_id, &TsgChildrenOptions, options)` — traverse child hierarchy (`GET .../children`)

## Subscription & Licensing (`shared::subscription`)

Backed by pinned `pan.dev` (`fdd6556`) `scm/subscription/*` OpenAPI specs
(`/subscription/v1/*`):

- **`InstancesClient`** (`/subscription/v1/instances`):
  - `list(include_parent_tsg_instances: Option<bool>, options)`
  - `onboard(&[OnboardInstanceItem], options)`
  - `get(instance_id, options)`
  - `update(instance_id, &UpdateInstanceRequest, options)`
  - `deboard(instance_id, options)`
- **`LicensesClient`** (`/subscription/v1/licenses`):
  - `list(query: Option<&LicenseListOptions>, options)`
  - `get(license_id, options)`

All models redact ordinary `Debug` formatting, preserve unknown fields via
`Extensions<JsonValue>`, validate identifiers locally before dispatch, and keep
mutating writes non-replayable (`RemoteOutcome::Unknown`).
