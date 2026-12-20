---
title: Prisma Access Browser
---

# Prisma Access Browser (`scm_sdk::prisma_browser`)

**Available since `scm-sdk` 0.9.0 (current: 0.10.0)** — native async Rust clients covering **100%
(79 paths / 126 operations)** of Palo Alto Networks' pinned
`PaloAltoNetworks/pan.dev` (`fdd6556`) `PrismaAccess-Browser-Management-latest.yaml`
Management Console OpenAPI specification on
`https://api.sase.paloaltonetworks.com` (`/seb-api/v1/*`).

## Cargo features

```toml
[dependencies]
scm = { package = "scm-sdk", version = "=0.10.0", default-features = false, features = ["reqwest-transport", "prisma-browser"] }
tokio = { version = "1", features = ["macros", "rt"] }
```

| Feature | Enables | Model-Only Feature |
| --- | --- | --- |
| `prisma-browser` | `scm::prisma_browser` (`PrismaBrowserClient` + all 13 subclients, 126 operations) | `models-prisma-browser` |

`PrismaAccessClient` also exposes `pa.browser()?` and `pa.browser_at(ep)?` when
both `prisma-access` and `prisma-browser` are enabled (preserving explicit SASE
endpoint opt-in).

## Authentication & quick start

Construct `PrismaBrowserClient::new(client)` against an explicitly admitted
`DEFAULT_PRISMA_BROWSER_ENDPOINT` (`https://api.sase.paloaltonetworks.com`)
using either SCM OAuth2 client-credentials (`AuthContext` with `tsg_id`) or a
caller-managed stateless bearer token (`ClientBuilder::bearer_token`):

```rust
use scm::{
    Client, Endpoint, OriginPolicy, Secret,
    prisma_browser::{
        DEFAULT_PRISMA_BROWSER_ENDPOINT, PendingChangesOptions, PrismaBrowserClient,
        TerraformExportOptions, UsersListOptions,
    },
};
use std::sync::Arc;

let ep = Endpoint::parse(DEFAULT_PRISMA_BROWSER_ENDPOINT)?;
let client = Client::builder(ep.clone())
    .bearer_token(Secret::new(token)?)
    .destination_policy(Arc::new(OriginPolicy::new(vec![ep])))
    .build()?;

let browser = PrismaBrowserClient::new(client)?;
let users = browser.users().list(&UsersListOptions::new().with_limit(20), None).await?;
let pending = browser.configuration().pending_changes(&PendingChangesOptions::new(), None).await?;
let hcl = browser.configuration().export_to_terraform(&TerraformExportOptions::new(), None).await?;
```

## Subclients (126 / 126 operations)

| Subclient | Accessor on `PrismaBrowserClient` | Operations |
| --- | --- | --- |
| `UsersClient` | `browser.users()` | `list`, `get`, `force_reauth`, `resume`, `suspend` (5) |
| `UserGroupsClient` | `browser.user_groups()` | `list`, `create`, `get`, `update`, `delete`, `list_members` (6; `x-prisma-browser-preview: user-group-members` auto-attached) |
| `DevicesClient` | `browser.devices()` | `list`, `get`, `archive`, `delete`, `force_reauth`, `restore`, `resume`, `suspend` (8) |
| `DeviceGroupsClient` | `browser.device_groups()` | `list`, `create`, `get`, `update`, `patch`, `delete` (6) |
| `ApplicationsClient` | `browser.applications()` | `list`, `get`, `delete`, `list_by_type`, `create`, `get_by_type`, `patch_by_type`, `delete_by_type`, `bulk_create`, `bulk_delete`, `categories`, `list_plugins`, `get_app_plugins`, `create_app_plugins`, `update_app_plugins`, `delete_app_plugins` (16) |
| `ApplicationGroupsClient` | `browser.application_groups()` | `list`, `create`, `get`, `patch`, `delete` (5) |
| `ApplicationTagsClient` | `browser.application_tags()` | `list`, `create`, `bulk_update`, `get`, `update`, `delete` (6; `x-prisma-browser-preview: application-tags` auto-attached) |
| `AssetsClient` | `browser.assets()` | Bounded multipart `BinaryFile` uploads: `upload_background_image`, `upload_browser_icon`, `upload_company_logo`, `upload_eula` (`eula-upload`), `upload_pac_file`, `upload_web_app_icon` (6) |
| `PolicyClient` (`PolicyPlaneClient` × 4) | `browser.policy().{access_and_data,customization,security,sign_in}()` | Per plane: `overview`, `replace_positions`, `patch_positions`, `create_rule`, `get_rule`, `patch_rule`, `delete_rule`, `create_section`, `get_section`, `update_section`, `patch_section`, `delete_section` (48) |
| `UserRequestsClient` | `browser.user_requests()` | `list`, `get`, `action`, `revoke` (4) |
| `EvidencesClient` | `browser.evidences()` | `list_recordings`, `download_recording`, `list_screenshots`, `download_screenshot` (4; `x-prisma-browser-preview: evidences` auto-attached) |
| `IntegrationsClient` | `browser.integrations()` | Cloud Storage (`list`, `create`, `get`, `update`, `delete`) + IDP Application Sync (`list`, `get`) (7) |
| `ConfigurationClient` | `browser.configuration()` | `pending_changes`, `publish`, `partial_publish` (`partial-publish`), `discard` (`discard-draft`), `export_to_terraform` (`text/plain` HCL) (5) |

## Safety, preview headers, and scope

- Required `x-prisma-browser-preview` headers (`user-group-members`,
  `application-tags`, `eula-upload`, `evidences`, `partial-publish`,
  `discard-draft`) are injected automatically on their respective operations.
- Since **0.9.1**, `BrowserAssetUpload` exposes typed optional fields for all 6
  endpoint-specific asset ID keys (`pacFileId`, `companyLogoId`,
  `backgroundImageId`, `browserIconId`, `eulaId`, `webAppIconId`) plus
  `BrowserAssetUpload::asset_id()`, and `BulkDeleteApplicationsRequest`
  serializes `{"appIds": [...]}` per the live `/seb-api/v1/applications/bulk-delete`
  wire contract.
- All models, query options, and payloads redact ordinary `Debug` output,
  preserve omitted/explicit-null/unknown fields losslessly, validate path
  segments and required inputs locally before dispatch, and keep all mutating
  calls non-replayable (`RemoteOutcome::Unknown` on ambiguous post-send failures).
- `Prisma-Browser-for-MSP.yaml` (separate `authKey` MSP plane) is intentionally
  deferred until its authentication wire contract and base URL are documented.
- See [API Reference](/reference/api/prisma-browser) and
  [Live Qualification](/developer/live-qualification).
