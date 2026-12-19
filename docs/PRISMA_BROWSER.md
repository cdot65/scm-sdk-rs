# Prisma Access Browser (`scm_sdk::prisma_browser`)

`scm_sdk::prisma_browser` (feature `prisma-browser` / `models-prisma-browser`,
also accessible from `PrismaAccessClient::browser()` / `browser_at(ep)`) provides
native async Rust clients for all **79 paths / 126 operations** in Palo Alto
Networks' pinned `PaloAltoNetworks/pan.dev` (`fdd6556`)
`PrismaAccess-Browser-Management-latest.yaml` OpenAPI specification on
`https://api.sase.paloaltonetworks.com` (`/seb-api/v1/*`).

## Authentication & endpoint

Construct `PrismaBrowserClient::new(client)` with an explicitly admitted
`DEFAULT_PRISMA_BROWSER_ENDPOINT` (`https://api.sase.paloaltonetworks.com`)
using either SCM OAuth2 (`AuthContext` + `OAuthProvider` / `oauth_credentials`)
or a caller-managed bearer token (`ClientBuilder::bearer_token`).

## Subclients (126 / 126 operations)

| Subclient | Accessor | Operations |
| --- | --- | --- |
| `UsersClient` | `browser.users()` | `list`, `get`, `force_reauth`, `resume`, `suspend` (5) |
| `UserGroupsClient` | `browser.user_groups()` | `list`, `create`, `get`, `update`, `delete`, `list_members` (6; preview header auto-attached) |
| `DevicesClient` | `browser.devices()` | `list`, `get`, `archive`, `delete`, `force_reauth`, `restore`, `resume`, `suspend` (8) |
| `DeviceGroupsClient` | `browser.device_groups()` | `list`, `create`, `get`, `update`, `patch`, `delete` (6) |
| `ApplicationsClient` | `browser.applications()` | `list`, `get`, `delete`, `list_by_type`, `create`, `get_by_type`, `patch_by_type`, `delete_by_type`, `bulk_create`, `bulk_delete`, `categories`, `list_plugins`, `get_app_plugins`, `create_app_plugins`, `update_app_plugins`, `delete_app_plugins` (16) |
| `ApplicationGroupsClient` | `browser.application_groups()` | `list`, `create`, `get`, `patch`, `delete` (5) |
| `ApplicationTagsClient` | `browser.application_tags()` | `list`, `create`, `bulk_update`, `get`, `update`, `delete` (6; `x-prisma-browser-preview: application-tags` auto-attached) |
| `AssetsClient` | `browser.assets()` | Bounded multipart `BinaryFile` uploads: `upload_background_image`, `upload_browser_icon`, `upload_company_logo`, `upload_eula` (preview `eula-upload`), `upload_pac_file`, `upload_web_app_icon` (6) |
| `PolicyClient` (`PolicyPlaneClient` × 4) | `browser.policy().{access_and_data,customization,security,sign_in}()` | Each plane exposes `overview`, `replace_positions`, `patch_positions`, `create_rule`, `get_rule`, `patch_rule`, `delete_rule`, `create_section`, `get_section`, `update_section`, `patch_section`, `delete_section` (48) |
| `UserRequestsClient` | `browser.user_requests()` | `list`, `get`, `action`, `revoke` (4) |
| `EvidencesClient` | `browser.evidences()` | `list_recordings`, `download_recording`, `list_screenshots`, `download_screenshot` (4; `x-prisma-browser-preview: evidences` auto-attached) |
| `IntegrationsClient` | `browser.integrations()` | Cloud Storage (`list`, `create`, `get`, `update`, `delete`) + IDP Application Sync (`list`, `get`) (7) |
| `ConfigurationClient` | `browser.configuration()` | `pending_changes`, `publish`, `partial_publish` (preview `partial-publish`), `discard` (preview `discard-draft`), `export_to_terraform` (`text/plain` HCL) (5) |

## Safety, preview headers, and testing

- Required `x-prisma-browser-preview` headers (`user-group-members`,
  `application-tags`, `eula-upload`, `evidences`, `partial-publish`,
  `discard-draft`) are injected automatically by the corresponding methods.
- `AssetsClient` endpoints return endpoint-specific ID keys (`pacFileId`,
  `companyLogoId`, `backgroundImageId`, `browserIconId`, `eulaId`,
  `webAppIconId`); use `BrowserAssetUpload::asset_id()` (or the matching typed
  field) to read the created asset ID.
- `BulkDeleteApplicationsRequest` serializes `{"appIds": [...]}` per the live
  `/seb-api/v1/applications/bulk-delete` contract.
- All models, options, and payloads redact ordinary `Debug` output, preserve
  omission/null/unknown fields losslessly, validate path segments and required
  inputs locally before dispatch, and keep all mutating calls non-replayable
  (`RemoteOutcome::Unknown` on ambiguous post-send failures).
- Offline synthetic contract tests covering all 126 operations live in
  `crates/scm-sdk/tests/prisma_browser_contracts.rs`.
- `Prisma-Browser-for-MSP.yaml` (separate `authKey` MSP plane) is intentionally
  deferred until its auth wire format and base origin are documented.
