---
title: Prisma Access Browser
sidebar_position: 10
slug: /reference/api/prisma-browser
---

# Prisma Access Browser

**Module:** `scm_sdk::prisma_browser` · **Features:** `prisma-browser` (or model-only `models-prisma-browser`)

`PrismaBrowserClient::new(client)` wraps a configured SCM client targeting
`DEFAULT_PRISMA_BROWSER_ENDPOINT` (`https://api.sase.paloaltonetworks.com`)
authenticated via either SCM OAuth2 client-credentials (`AuthContext`) or a
caller-managed bearer token (`ClientBuilder::bearer_token`).

When both `prisma-access` and `prisma-browser` are enabled,
`PrismaAccessClient` also provides `browser()?` (requiring explicit
`.with_sase_endpoint(...)` / `.with_sase_client(...)` opt-in) and
`browser_at(endpoint)?`.

| Subclient | Accessor | Operations |
| --- | --- | --- |
| `UsersClient` | `users()` | `list`, `get`, `force_reauth`, `resume`, `suspend` (5) |
| `UserGroupsClient` | `user_groups()` | `list`, `create`, `get`, `update`, `delete`, `list_members` (6) |
| `DevicesClient` | `devices()` | `list`, `get`, `archive`, `delete`, `force_reauth`, `restore`, `resume`, `suspend` (8) |
| `DeviceGroupsClient` | `device_groups()` | `list`, `create`, `get`, `update`, `patch`, `delete` (6) |
| `ApplicationsClient` | `applications()` | `list`, `get`, `delete`, `list_by_type`, `create`, `get_by_type`, `patch_by_type`, `delete_by_type`, `bulk_create`, `bulk_delete`, `categories`, `list_plugins`, `get_app_plugins`, `create_app_plugins`, `update_app_plugins`, `delete_app_plugins` (16) |
| `ApplicationGroupsClient` | `application_groups()` | `list`, `create`, `get`, `patch`, `delete` (5) |
| `ApplicationTagsClient` | `application_tags()` | `list`, `create`, `bulk_update`, `get`, `update`, `delete` (6) |
| `AssetsClient` | `assets()` | `upload_background_image`, `upload_browser_icon`, `upload_company_logo`, `upload_eula`, `upload_pac_file`, `upload_web_app_icon` (6) |
| `PolicyClient` | `policy().{access_and_data,customization,security,sign_in}()` | 12 rule/section/overview/position operations per plane (48) |
| `UserRequestsClient` | `user_requests()` | `list`, `get`, `action`, `revoke` (4) |
| `EvidencesClient` | `evidences()` | `list_recordings`, `download_recording`, `list_screenshots`, `download_screenshot` (4) |
| `IntegrationsClient` | `integrations()` | Cloud Storage CRUD (5) + IDP Application Sync read (2) (7) |
| `ConfigurationClient` | `configuration()` | `pending_changes`, `publish`, `partial_publish`, `discard`, `export_to_terraform` (5) |

## Models and signatures

When only `models` or `models-prisma-browser` is enabled without client code,
typed contracts remain available under `scm_sdk::prisma_browser::models`
(including `BinaryFile` for multipart asset uploads and
`BrowserAssetUpload::asset_id()` for reading endpoint-specific asset IDs).

See the [Prisma Access Browser guide](/products/browser) and
[Prisma Browser module](https://docs.rs/scm-sdk/0.10.0/scm_sdk/prisma_browser/index.html).
Hosted 0.10.0 rustdoc is built with default features; generate `--all-features`
(or `--features prisma-browser`) documentation locally using the
[API reference instructions](./index.md).
