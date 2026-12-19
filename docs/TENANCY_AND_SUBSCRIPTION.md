# Shared SCM Tenancy and Subscription

`scm_sdk::shared::tenancy` (feature `tenancy` / `models-tenancy`) and
`scm_sdk::shared::subscription` (feature `subscription` / `models-subscription`)
provide canonical async clients for Strata Cloud Manager's Tenant Service Group
and Subscription management planes, backed by pinned `PaloAltoNetworks/pan.dev`
(`fdd6556`) OpenAPI specs (`TenantServiceGroup.yaml`, `Instance.yaml`,
`Licenses.yaml`).

Configure the underlying `Client` with an explicitly admitted origin such as
`DEFAULT_TENANCY_ENDPOINT` / `DEFAULT_SUBSCRIPTION_ENDPOINT`
(`https://api.sase.paloaltonetworks.com`) using either SCM OAuth2 or a
caller-managed bearer token (`ClientBuilder::bearer_token`).

## Tenancy (`scm_sdk::shared::tenancy`)

`TenantServiceGroupsClient` targets `/tenancy/v1/tenant_service_groups`:

| Method | Route | Notes |
| --- | --- | --- |
| `list(hierarchy, options)` | `GET /tenancy/v1/tenant_service_groups` | Optional `?hierarchy=true` returns recursive `children` trees |
| `get(tsg_id, options)` | `GET /tenancy/v1/tenant_service_groups/{tsg_id}` | Validates numeric TSG ID locally before dispatch |
| `create(req, options)` | `POST /tenancy/v1/tenant_service_groups` | Non-replayable mutation |
| `update(tsg_id, req, options)` | `PUT /tenancy/v1/tenant_service_groups/{tsg_id}` | Non-replayable mutation |
| `delete(tsg_id, options)` | `DELETE /tenancy/v1/tenant_service_groups/{tsg_id}` | Non-replayable mutation |
| `list_ancestors(tsg_id, opts, options)` | `POST /tenancy/v1/tenant_service_groups/{tsg_id}/operations/list_ancestors` | Supports `sort` (`Asc`/`Desc`), `include_self`, and `fields` |
| `list_children(tsg_id, opts, options)` | `POST /tenancy/v1/tenant_service_groups/{tsg_id}/operations/list_children` | Supports `hierarchy` and `include_self` |

`TenantServiceGroupListResponse` accepts both live integer `count` and
string-encoded `count` from spec examples; `TenantServiceGroup` preserves live
TSG fields (`idp_enabled`, `inactivity_timeout`, `local_enabled`,
`role_optimized_nav_experience`, `scim_enabled`), recursive `children`, and
unknown fields losslessly with redacted `Debug` formatting.

## Subscription (`scm_sdk::shared::subscription`)

- **`InstancesClient`** (`/subscription/v1/instances`):
  - `list(with_children, options)` — returns `Vec<SubscriptionInstance>` with
    product discovery metadata (`app_id`, `region`, `platform_region`, `status`,
    `provisioning_status`, `associations`, `extra`, `runtime_attributes`); all
    fields (including `auth_code` and `extra.wildfire_api_key`) are redacted in
    `Debug` output.
  - `create_free_instance(req, options)` and `onboard_instances(items, options)`
    — asynchronous non-replayable `POST /subscription/v1/instances` mutations.
- **`LicensesClient`** (`/subscription/v1/licenses`):
  - `list(license_id, options)` — returns `Vec<ClaimedLicense>`, reconciling
    `Licenses.yaml` schema drifts (`app_id: String`, both `license_expiration`
    and `license_expiry`, and integer-or-string `purchased_size`/`remaining_size`).

Offline synthetic contract tests live in
`crates/scm-sdk/tests/tenancy_subscription_contracts.rs`.
