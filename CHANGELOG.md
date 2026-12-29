# Changelog

## 0.14.0 — Strata Models That Follow the Real Service

Corrects the models of thirteen Strata resources that name or type fields unlike the
service. It dropped such a field without an error, refused it, or sent an answer that the
model could not decode or did not type. Contains breaking changes. See
[0.14.0 release qualification](docs/releases/0.14.0/README.md).

What the service does was tried on one real tenant on 2026-12-28/29 with raw requests, as
the comments of #35, #36 and #40 say. The corrected models were then tried there on
2026-12-29: test items were made, read and sent back unchanged, and nothing was lost but
what is documented. The limits of that trial:

- HIP objects, HTTP server profiles, regions and services were made and read, but not
  updated. Of devices, only reading was tried, never a change.
- The requests went through the models, but with the raw request client and not with the
  resource clients such as `applications()` and `dns_proxies()`. Through those, the
  corrected models were tried only with invented answers.
- All 5,630 applications of the vendor were read through the final model. The other lists
  were short.
- It does not show that every field was in a test item. What is only from the vendor's
  specification is still marked as such.

Every correction, with its reason, its source and whether it was tried, is in
[`contracts/pan-scm-sdk-corrections.json`](contracts/pan-scm-sdk-corrections.json).

### Changed (Breaking in `0.x`)

An answer that still has a field which is gone from a model keeps it in `extensions`.

- **`strata::network::models::dns_proxy`** and **`interface_management_profile`** (#35): All
  names are sent and read with underscores, such as `domain_servers`, `cache_edns` and
  `http_ocsp`. The Rust names did not change, but the JSON did. `permitted_ip` is a
  `Vec<InterfaceManagementProfilePermittedIp>`, whose items have a `name`. `snmp` stays,
  because the service keeps it.
- **`strata::network::models::route_prefix_list`** (#35): `ipv4` is now below `r#type`, a
  `RoutePrefixListType`.
- **`strata::network::models::bgp_route_map`** (#35): `address`, `next_hop` and
  `route_source` of `match.ipv4` are a `BgpRouteMapMatchList` with `prefix_list` or
  `access_list` (the latter only from the specification). `aspath_prepend` and
  `aspath_exclude` are lists of `BgpRouteMapAsPathNumber`, which is `Integer` or `String`.
- **`strata::network::models::bgp_route_map_redistribution`** (#35): The same, with
  `BgpRouteMapRedistMatchList` and `BgpRouteMapRedistAsPathNumber`. The service takes
  `aspath_prepend` as whole numbers and gives it back as texts. In `ospf`, `match` is a
  `BgpRouteMapRedistOspfMatch`, which has `address` and `next_hop` itself. For `rib`, `set`
  has `source_address` itself, and its `ipv4` is gone, with `next_hop` in it. The list form
  of `aspath_exclude` was not tried here, and the specification does not have the field.
- **`strata::network::models::logical_router`** (#35): `hold_time` and
  `keep_alive_interval` of a BGP peer and `name` of an `OspfMd5Key`, its key ID, are `i64`.
- **`strata::objects::models::application`** (#36): `evasive`, `excessive_bandwidth_use`,
  `transfers_files`, `has_known_vulnerabilities`, `tunnels_other_apps` and `pervasive` are
  now `evasive_behavior`, `consume_big_bandwidth`, `able_to_transfer_file`,
  `has_known_vulnerability`, `tunnel_other_application` and `pervasive_use`. `ports` is now
  `port` of `default`, an `ApplicationDefault`. `no_certifications` is gone, and so is `tag`
  from what is sent. `ApplicationResponseModel` has the new names and keeps all old ones,
  because the vendor's own applications come back with the old names, and those that
  somebody made with the new ones. Read both: the names of the other form are unset. All of
  these and the added fields are an `OpenValue` there, also the old names, which were plain
  values before: match `OpenValue::Known(value)`. A value of another type is
  `OpenValue::Unknown`, so that one application cannot make a whole list fail.
- **`strata::objects::models::application_filters`** (#36): `sub_category` is now
  `subcategory`, and `tag` is now `tag` of `tagging`, an `ApplicationFiltersTagging`.
  `tagging` of an answer was an open map and is now this type too.
- **`strata::objects::models::hip_object`** (#36): `severity` of `MissingPatchesModel` is a
  `MissingPatchesSeverityModel` with a comparison such as `greater_equal`, and `has_malware`
  of `MobileApplicationsModel` a `HasMalwareModel` with `no` or `yes`. `encryption_state` of
  an encrypted location is a `Patch` and no longer required.
- **`strata::objects::models::regions`** and **`http_server_profiles`** (#36): `description`
  is gone, because the service drops it. `tag` of a region is gone too, which is only from
  the specification. `username` and `password` of an HTTP server stay.
- **`strata::setup::models::device`** (#40): The names of the service, such as
  `display_name`, `serial_number` and `is_connected`. `available_licenses` is now
  `available_licensess`, as the service spells it. `expires`, `feature` and `issued` of a
  licence are a `Patch`, from the specification: a licence without one of them no longer
  makes the list fail. A change of a device was not tried.

### Added

- **`strata::objects::models::application`** (#36): `default` also with an IP protocol or an
  ICMP type, five timeouts, `parent_app`, `signature`, `alg_disable_capability`,
  `tunnel_applications`, `file_type_ident`, `virus_ident`, `data_ident` and
  `no_appid_caching`, from the specification. The operator of a signature is an open map.
  `ApplicationResponseModel` also has `ident_by_ip_protocol` itself, as some applications of
  the vendor do.
- **`strata::objects::models::service`** (#36): `source_port` for TCP and UDP.
- **`data::OpenValue`**: A value of the known type, or any other one as it came.

### Unchanged

- `applications()` and `application_filters()` still refuse `Container::Device` before
  sending. The specification allows it, but nobody has tried it.

## 0.13.1 — Refusals in the `_errors` Form of SCM

Reads the code, the request ID and the documented message of an error answer in the
`_errors` form. Nothing breaks for callers: no signature changed, and the other error
forms are read as before. Nobody has seen the body of a real refusal, so it is not proven
that refusals have this form, and nothing was tried against the real service. Published on
2026-12-25; see [0.13.1 release qualification](docs/releases/0.13.1/README.md) and
[registry verification](docs/releases/0.13.1/registry.json).

### Fixed

- **`Error::service_code`, `Error::request_id` and `Error::problem`** (#46): The `_errors`
  form, which the frozen specifications document for refusals of the SCM configuration and
  operations services, is now read. Before, its code, its message and an ID given only in
  the body were lost. The code is that of the first entry, and `_request_id` counts if no
  header gave an ID. `problem()` has the message as its detail only if the frozen
  specifications document exactly that message; any other is withheld and marked as
  redacted. `details` and `help` are never retained.
  `ProblemDetails::from_value` and `parse` recognize the form too. The presence flags in
  `Debug` of `Error`, and `has_correlation` of the `tracing` events, follow the new values. See
  [The `_errors` form of SCM](docs/ERRORS.md#the-_errors-form-of-scm).

## 0.13.0 — Guardrails With Unset Fields and Unknown Events of a Responses Stream

Decodes a gateway guardrail that lacks fields which nobody set, and keeps a
responses stream going at an event type that the SDK does not know. Contains
breaking changes. The fixed calls were not tried against the real service as part
of the qualification. Published on 2026-12-24; see
[0.13.0 release qualification](docs/releases/0.13.0/README.md) and
[registry verification](docs/releases/0.13.0/registry.json).

### Changed (Breaking in `0.x`)

- **`airs::gateway::models::GatewayGuardrailDetail`** (#30): `async`, `sequential` and
  `deny` of `GatewayGuardrailDetailActions` and `is_enabled` of
  `GatewayGuardrailDetailChecksItem` are now `Optional<bool>` instead of `bool`, and the
  builder setters take that type. Match `Optional::Value(flag)`; `Optional::Unset` means
  that the service did not send the field, which says neither `false` nor `true`.
  `build()` no longer fails when one of them was not set, and an unset field is left out
  when the response is serialized. `SCHEMA` of the three types has a new value and names
  the more tolerant response contract, which `parse` uses too. The tolerance applies to
  response modes only, and the frozen `GatewayGuardrailDetailSchema` keeps its acceptance.

- **`RuntimeClient::create_response_stream`** (#23): The stream now yields
  `GatewayInferenceResponseStreamEvent::Unknown` for an event type that the SDK does not
  know, where it ended with `ErrorKind::Decode` before. The enum did not change. A caller
  that treats `Unknown` as impossible must handle it; it is never the end of the answer.

### Fixed

- **`RuntimeClient::create_response_stream`** (#23): An event of an unknown type no longer
  breaks off the stream. An event of a known type that does not fit its schema and an event
  without a usable `type` still end it with an error, and so does a stream without a known
  final event. For all typed Gateway streams, `Error::diagnostic` now gives the same
  value-free metadata as for a buffered response: the field that did not fit, where the
  schema can tell it. A prompt-completion chunk that fits neither of its two forms gives
  only a reason. `validation::parse` with the frozen
  `GatewayInferenceResponseStreamEventSchema` keeps its acceptance. See
  [Unknown events of a responses stream](docs/GATEWAY_RUNTIME.md#unknown-events-of-a-responses-stream).
- **`streaming::SseEvent::json` and `streaming::SseStream`** (#23): The errors for malformed
  JSON in `json`, and for an event without a usable `type` under
  `TerminalPolicy::Responses`, now carry a value-free `Error::diagnostic` too. The error
  kinds did not change.
- **`AIGatewayGuardrailsClient::get`** (#30): A guardrail whose actions lack `async`,
  `sequential` or `deny`, or whose checks lack `is_enabled`, no longer fails with
  `ErrorKind::Decode`. The service leaves out fields that nobody set. `actions` and
  `checks` stay required, and `null` in one of the four fields still fails. See
  [Guardrail fields that nobody set](docs/GATEWAY_CONTROL.md#guardrail-fields-that-nobody-set).

## 0.12.0 — Integration Workspaces Without a Global Workspace Access

Decodes the workspaces of a gateway integration whose global workspace access is
`null` or missing. Contains a breaking change. The fixed call was not tried
against the real service as part of the qualification. Published on 2026-12-24;
see [0.12.0 release qualification](docs/releases/0.12.0/README.md) and
[registry verification](docs/releases/0.12.0/registry.json).

### Changed (Breaking in `0.x`)

- **`airs::gateway::models::GatewayIntegrationWorkspacesResponse`** (#22):
  `global_workspace_access` is now `Patch<GatewayGlobalWorkspaceAccess>`, and the
  builder setter takes that type. Match `Patch::Value(access)`; `Patch::Null` means
  that the service sent `null`, and `Patch::Unset` that it did not send the field.
  Neither means `enabled: false`. `build()` no longer fails when the field was not
  set, and an unset field is left out when the response is serialized. `SCHEMA` has a
  new value and names the more tolerant response contract, which `parse` uses too.
  The tolerance applies to response modes only, and the frozen
  `GatewayIntegrationWorkspacesResponseSchema` keeps its acceptance.

### Fixed

- **`AIGatewayIntegrationsClient::get_workspaces`** (#22): An integration whose global
  workspace access the service reports as `null`, as seen for a newly created one, no
  longer fails with `ErrorKind::Decode`. A `null` and a missing `global_workspace_access` both
  decode. `workspaces` and `object` stay required. To leave the global access alone in
  `set_workspaces`, keep its `global_workspace_access` as `Optional::Unset`; that type
  did not change. See
  [Workspaces of an integration](docs/GATEWAY_CONTROL.md#workspaces-of-an-integration).

## 0.11.0 — Incomplete and Unfinished Scan Results, Null AgentGuard Fields, Duplicate Scan Fields, and Latest Topics by ID

Decodes AIRS scan and AgentGuard answers that failed before, rejects a scan
answer that sends a field twice, and lists the latest custom topics by ID.
Contains breaking changes. Nothing in this release is verified against the real
service. Published on 2026-12-23; see
[0.11.0 release qualification](docs/releases/0.11.0/README.md) and
[registry verification](docs/releases/0.11.0/registry.json).

### Added

- **`airs::management::TopicsClient::list_latest_by_id`** (#18): Lists the
  highest revision of each custom topic, grouped by `topic_id`. A renamed topic
  is returned once and topics that share a name stay apart.
  `TopicListOptions::latest_only` still groups by name, for parity with the
  TypeScript SDK, and now documents that.

### Changed (Breaking in `0.x`)

- **`airs::agentguard::models::AgentGuardScan`** (#12): `fingerprint` and
  `artifact_type` are now `Nullable<String>`, and the builder setters take that
  type. Match `Nullable::Value(text)`; `Nullable::Null` means that the service
  sent `null`. A scan without the key still fails.
- **`airs::scan::models::ScanResponse`** (#16): `timeout`, `error`, and `errors`
  are now `Optional<bool>`, `Optional<bool>`, and `Optional<Vec<ContentError>>`,
  and the builder setters take those types. `Optional::Unset` means that the
  service did not send the field; it is not `false` or an empty list. `build()`
  no longer fails when one of them was not set, and an unset field is left out
  when the response is serialized.
- **`airs::scan::models::ScanIdResult`** (#16): `result` is now
  `Patch<ScanResponse>` instead of `Optional<ScanResponse>`, and the builder
  setter takes that type. Match
  `Patch::Value(result)` for a result with a verdict; `Patch::Null` and
  `Patch::Unset` mean that there is none yet. An empty `result` object becomes
  `Patch::Null` and serializes again as `null`.
- **`SCHEMA` of four response models** (#12, #16): `AgentGuardScan::SCHEMA`,
  `AgentGuardScanList::SCHEMA`, `ScanResponse::SCHEMA`, and
  `ScanIdResult::SCHEMA` have new values and name the more tolerant response
  contracts, which their `parse` methods use too. The tolerance applies to
  response modes only. The frozen schema names, such as `ScanResponseSchema`,
  keep their acceptance.
- **Scan answers with a field sent twice** (#17): If a successful answer to a
  client with scan authentication has the same field twice in one JSON object, at any depth,
  `Scanner`, `Client::send_json` and `Client::send_optional_json` now return
  `ErrorKind::Decode` with `RemoteOutcome::Unknown`. Before, the last field won
  without an error, so a `block` followed by an `allow` was read as `allow`.
  Names are compared after JSON unescaping. Other services are unchanged. See
  [Typed AIRS scanning](docs/SCANNING.md#a-field-sent-twice).

### Fixed

- **`AgentGuardClient::list_scans`** (#12): A scan with a null `fingerprint` or
  `artifact_type` no longer fails the whole list. A null in a field whose
  type is not `Nullable` or `Patch`, and a page without its total or its rows,
  still fail with `ErrorKind::Decode`. See [AgentGuard](docs/AGENTGUARD.md) for the evidence of
  each field.
- **Incomplete scan results** (#16): `Scanner::query_by_scan_ids`, `sync_scan`,
  and `scan_request` decode a result without `timeout`, `error`, or `errors`, as
  in the published `ExampleAsyncScanResults`. `query_by_scan_ids` also accepts a
  `null` or empty `result`, so one unfinished scan no longer fails the whole
  answer. `action`, `category`, `report_id`, and `scan_id` stay required in a
  result with content. See [scanning](docs/SCANNING.md).
- **`airs::management::TopicsClient` walks** (#18): With
  `RequestOptions::without_response_defaults()`, a page that lacks
  `custom_topics` now fails with `ErrorKind::Decode` in `pages`, `list_all`,
  `get`, `get_by_name`, `list` with `latest_only`, and `list_latest_by_id`. It
  was taken for an empty page, so an incomplete list could look complete. The
  default response policy is unchanged.

## 0.10.0 — Prisma Access Shared Infrastructure, Mobile Users Locations & Enablement, Name-Addressed Auth Settings, and `cdot.io/scm-sdk-rs` Consolidation

Consolidates canonical development into `https://git.cdot.io/cdot.io/scm-sdk-rs`
(updating Cargo `repository`, `homepage`, and `documentation` metadata), moves
CI and crates.io publication into dedicated Forgejo Actions workflows
(`.forgejo/workflows/ci.yml` and `.forgejo/workflows/publish.yml`), adds three
new Prisma Access clients, and fixes `AuthSettingsClient` to address resources
by `name` matching the live GlobalProtect Authentication Settings API. Published
on 2026-12-20; see [0.10.0 release qualification](docs/releases/0.10.0/README.md)
and [registry verification](docs/releases/0.10.0/registry.json).

### Added

- **`prisma_access::deployment::SharedInfrastructureSettingsClient`** (#3):
  Singleton `GET`/`PUT /config/deployment/v1/shared-infrastructure-settings`
  client with `PrismaAccessClient::shared_infrastructure_settings()`, OpenAPI-
  derived `SharedInfrastructureSettingsResponseModel` and
  `SharedInfrastructureSettingsUpdateModel` (including hyphenated
  `connector-connector-blocks` and `connector-application-blocks`), local
  validation rejecting empty updates and >100/blank CIDR blocks, redacted
  `Debug`, unknown-field preservation, and non-replayable `PUT`.
- **`prisma_access::mobile_agent::MobileUsersLocationsClient`** (#4):
  `GET`/`PUT /sse/config/v1/mobile-agent/locations?folder=Mobile+Users` on
  caller-admitted SASE endpoints via
  `PrismaAccessClient::mobile_users_locations()` /
  `mobile_users_locations_at()`, with `MobileUsersLocationsModel` and
  `MobileUsersLocationRegion` supporting paginated envelope, array, and
  singleton `GET` responses and empty `200 OK` or JSON `PUT` responses.
- **`prisma_access::mobile_agent::MobileUsersEnableClient`** (#5):
  `GET`/`POST /sse/config/v1/mobile-agent/enable` on caller-admitted SASE
  endpoints via `PrismaAccessClient::mobile_users_enable()` /
  `mobile_users_enable_at()`, with `MobileUsersEnableStatus` and non-replayable
  `POST` accepting empty `201 Created` or JSON status responses.
- **Repository metadata & CI/CD:** Updated `Cargo.toml` `repository` to
  `https://git.cdot.io/cdot.io/scm-sdk-rs`, `homepage` to
  `https://cdot65.github.io/scm-sdk-rs/`, and `documentation` to
  `https://docs.rs/scm-sdk`; added dedicated-runner Forgejo CI and automated
  `v*`-tag crates.io publishing.

### Changed (Breaking in `0.x`)

- **`prisma_access::mobile_agent::AuthSettingsClient`** (#6): Switched from
  non-existent `/{id}` routes to name-addressed routes matching the live
  `/config/mobile-agent/v1/authentication-settings` contract (which returns no
  `id`):
  - `get(&self, name: &str, options) -> Result<Option<AuthSettingsResponseModel>>`
    (`GET ?folder=Mobile+Users&name=...`, alias for `fetch`)
  - `update(&self, request: &AuthSettingsUpdateModel, options) -> Result<Option<AuthSettingsResponseModel>>`
    (`PUT ?folder=Mobile+Users`, validating non-empty `request.name` locally,
    omitting `folder` from JSON body, accepting empty `200 OK` or JSON)
  - `delete(&self, name: &str, options) -> Result<()>`
    (`DELETE ?name=...&folder=Mobile+Users`)

## 0.9.1 — Live-verified Prisma Access Browser wire fixes and asset/draft/action ergonomics

SemVer-compatible patch release incorporating wire-contract fixes surfaced by
live end-to-end disposable CRUD verification across `shared::iam` and
`prisma_browser` (58/58 operations passed with verified cleanup). Published on
2026-12-19. The [registry verification](docs/releases/0.9.1/registry.json)
binds the published archive to the merged source and the annotated Goshawks tag
`v0.9.1`. [Release qualification](docs/releases/0.9.1/README.md) records the
candidate and publication checks.

### Fixed

- **`prisma_browser::BulkDeleteApplicationsRequest`:** Serialize `ids` as
  `"appIds"` (`#[serde(rename = "appIds", alias = "ids")]`) to match the live
  `POST /seb-api/v1/applications/bulk-delete` contract (previously sent `"ids"`
  and was rejected with `HTTP 400`).

### Added

- **`prisma_browser::BrowserAssetUpload`:** Added typed optional fields for all
  6 endpoint-specific asset ID response keys (`background_image_id`,
  `browser_icon_id`, `company_logo_id`, `eula_id`, `pac_file_id`,
  `web_app_icon_id`) and `BrowserAssetUpload::asset_id(&self) -> Option<&str>`.
- **`prisma_browser::UserRequestActionRequest`:** Added `admin_comment`
  (`adminComment`) and `admin_bypass_timeframe` (`adminBypassTimeframe`) fields
  with `with_admin_comment` and `with_admin_bypass_timeframe` builders
  (retaining `reason`).
- **`prisma_browser::PublishDraftRequest`:** Added `draft_update_time`
  (`draftUpdateTime`) field and `with_draft_update_time` builder.
- **Documentation (`docs/IAM.md`, `docs/PRISMA_BROWSER.md`):** Documented
  live-verified IAM custom-role `name` path key & 20-character server limit,
  `/iam/v1/sso_users` 404 observation, `BrowserAssetUpload::asset_id()`, and
  `appIds` bulk delete.

## 0.9.0 — Complete SCM IAM, Tenancy & Subscription, Prisma Access ZTNA/ADEM, and Prisma Access Browser

Completes the full shared SCM IAM plane, adds shared SCM Tenancy and
Subscription/Licensing clients, extends `scm_sdk::prisma_access` with ZTNA
Connector v2.0 and ADEM Telemetry v2, and adds top-level
`scm_sdk::prisma_browser` covering 100% (79 paths / 126 operations) of Palo
Alto Networks' pinned `pan.dev` (`fdd6556`)
`PrismaAccess-Browser-Management-latest.yaml` specification. Published on
2026-12-19. The [registry verification](docs/releases/0.9.0/registry.json)
binds the published archive to the merged source and the annotated Goshawks tag
`v0.9.0`. [Release qualification](docs/releases/0.9.0/README.md) records the
candidate and publication checks.

### Added

- **Complete Shared SCM IAM (`scm_sdk::shared::iam`, feature `iam` / `models-iam`):**
  - Pinned `pan.dev` (`fdd6556`) `scm/iam/*` and `scm/auth/AuthService.yaml` OpenAPI contracts.
  - Added unified `IamClient` facade (and `AIGatewayClient::iam()`), `IamServiceAccountsClient` (CRUD + secret rotation with `Secret` return type), `IamUsersClient`, `IamRolesClient`, `IamCustomRolesClient`, `IamPermissionsClient`, `IamPermissionSetsClient`, and `OAuthUserInfoClient` (`GET /oauth2/userinfo`).
  - Extended `IamAccessPolicy` / `IamAccessPoliciesClient` with typed `inherited_from`, `custom_role_id`, `assign_scope_for_tenant`, and Bearer + OAuth auth compatibility.
- **Shared SCM Tenancy & Subscription (`shared::tenancy`, `shared::subscription`):**
  - Pinned `scm/tenancy/*` and `scm/subscription/*` OpenAPI specs.
  - Added `TenantServiceGroupsClient` (feature `tenancy` / `models-tenancy`: list, create, get, update, delete, list ancestors, list children).
  - Added `InstancesClient` and `LicensesClient` (feature `subscription` / `models-subscription`: list, onboard, get, update, deboard instances; list/get licenses) plus `docs/TENANCY_AND_SUBSCRIPTION.md`.
- **Prisma Access ZTNA Connector v2.0 & ADEM Telemetry v2 (`prisma_access::ztna`, `prisma_access::adem`):**
  - Pinned `access/ztna/*` and `access/adem/*` OpenAPI specs.
  - Added `ZtnaClient` (feature `prisma-access-ztna`, enabled by `prisma-access`, accessible via `PrismaAccessClient::ztna()` / `ztna_at(ep)` with explicit SASE opt-in) covering all 37 ZTNA Connector v2.0 endpoints across Tenant, Connectors, Connector Groups, Applications, Application Groups, Pools, and Site Services.
  - Added `AdemClient` (feature `prisma-access-adem`, enabled by `prisma-access`, accessible via `PrismaAccessClient::adem()` / `adem_at(ep)` with explicit SASE opt-in) covering all 13 ADEM Telemetry v2 endpoints across Users, Endpoints, Applications, Insights, Tests, and Experience Scores.
- **Prisma Access Browser Management Console (`scm_sdk::prisma_browser`, feature `prisma-browser` / `models-prisma-browser`):**
  - Pinned `prisma-browser/PrismaAccess-Browser-Management-latest.yaml` OpenAPI contract (79 paths / 126 operations on `https://api.sase.paloaltonetworks.com/seb-api/v1/*`).
  - Added `PrismaBrowserClient` (and convenience `PrismaAccessClient::browser()` / `browser_at(ep)` with explicit SASE opt-in) with all 13 subclients: `UsersClient` (5), `UserGroupsClient` (6), `DevicesClient` (8), `DeviceGroupsClient` (6), `ApplicationsClient` (16), `ApplicationGroupsClient` (5), `ApplicationTagsClient` (6), `AssetsClient` (6 bounded multipart `BinaryFile` uploads), `PolicyClient` across all 4 planes (`access_and_data`, `customization`, `security`, `sign_in` — 48 ops), `UserRequestsClient` (4), `EvidencesClient` (4), `IntegrationsClient` (7), and `ConfigurationClient` (5, including `text/plain` `export_to_terraform`).
  - Automatically injects all 6 required `x-prisma-browser-preview` headers (`user-group-members`, `application-tags`, `eula-upload`, `evidences`, `partial-publish`, `discard-draft`).
  - Added `docs/PRISMA_BROWSER.md` and full 126-operation offline contract suite `crates/scm-sdk/tests/prisma_browser_contracts.rs`.

## 0.8.0 — Prisma Access and Strata Cloud Manager parity (`pan-scm-sdk 0.15.1`)

Adds top-level `scm_sdk::prisma_access` and `scm_sdk::strata` parent namespaces
delivering 100% 1:1 service parity (93/93 services + Commit/Jobs) with pinned
PyPI `pan-scm-sdk 0.15.1` (Apache-2.0), cross-checked against pinned official
`PaloAltoNetworks/pan.dev` OpenAPI contracts (`contracts/vendor/pan-dev/fdd6556/`).
Published on 2026-12-19. The [registry verification](docs/releases/0.8.0/registry.json)
binds the published archive to the merged source and the annotated Goshawks tag
`v0.8.0`. [Release qualification](docs/releases/0.8.0/README.md) records the
candidate and publication checks.

### Added

- **Authentication & SCM config foundation:**
  - `auth::Authentication::Bearer`, `ClientBuilder::bearer_token(Secret)`, and
    `AuthKind::Strata` supporting both OAuth2 client-credentials and
    caller-managed bearer tokens with redacted `Debug` formatting.
  - Shared `scm_config` primitives (`Container`, `ListOptions`, `ListPage`,
    `Rulebase`, `MoveDestination`, `RuleMoveRequest`, `JobPollOptions`,
    `DEFAULT_STRATA_ENDPOINT`, `DEFAULT_SASE_ENDPOINT`,
    `DEFAULT_STRATA_TOKEN_ENDPOINT`, `DEFAULT_STRATA_INSIGHTS_ENDPOINT`,
    `DEFAULT_STRATA_REGION`, `HEADER_PANW_REGION`, `HEADER_PRISMA_TENANT`).
  - Granular Cargo features: `prisma-access` (`prisma-access-deployment`,
    `prisma-access-mobile-agent`, `prisma-access-insights`), `strata`
    (`strata-operations`, `strata-setup`, `strata-objects`, `strata-security`,
    `strata-identity`, `strata-network`, `strata-incidents`), and matching
    `models-prisma-access*` / `models-strata*` model-only features.
- **Prisma Access (`scm_sdk::prisma_access`, 18 services):**
  - `PrismaAccessClient` facade with explicit SASE host opt-in
    (`with_sase_endpoint` / `with_sase_client`) preserving caller
    `DestinationPolicy`.
  - `deployment` (6 services): `RemoteNetworksClient`, `ServiceConnectionsClient`,
    `BandwidthAllocationsClient`, `BgpRoutingClient`, `InternalDnsServersClient`,
    `NetworkLocationsClient`.
  - `mobile_agent` (11 services): `AgentProfilesClient`, `AgentVersionsClient`,
    `AuthSettingsClient` (with literal `/{name}:move`), all 5
    `ForwardingProfile*Client` services, `GlobalSettingsClient`,
    `InfrastructureSettingsClient`, `TunnelProfilesClient`.
  - `insights` (1 service + generic query): `AlertsClient` (`list`, `get`,
    `get_statistics`, `get_timeline`, `query`, and generic `query_resource`).
- **Strata Cloud Manager (`scm_sdk::strata`, 75 services + Commit/Jobs):**
  - `StrataClient` facade with top-level `commit`, `commit_and_wait`,
    `list_jobs`, `get_job_status`, and `wait_for_job` helpers.
  - `operations`: `OperationsClient`, `LocalConfigClient` (bounded XML download),
    and `DeviceOperationsClient` (all 7 async job dispatch + `_and_wait` helpers).
  - `setup` (5 services): `DeviceClient`, `FolderClient`, `LabelClient`,
    `SnippetClient`, `VariableClient`.
  - `incidents` (1 service): `IncidentsClient` (`search`, `search_raw`,
    `get_details`).
  - `objects` (19 services): all shared SCM objects including `FolderSnippet`-only
    `ApplicationClient`/`ApplicationFiltersClient`, query-extracted `PUT` on
    `HipObjectClient`, and direct-array/query-delete `QuarantinedDevicesClient`.
  - `security` (12 services): all 4 rulebase clients (`?position=pre|post` +
    `POST /{id}:move`) and all 8 security profile clients.
  - `identity` (6 services): Authentication, Kerberos, LDAP, RADIUS, SAML, and
    TACACS+ server profile clients.
  - `network` (30 services): IKE/IPsec VPN (4), zones & protection (2), QoS
    profiles & movable QoS rules (2), DNS proxy, NAT rules (`?position=pre|post`,
    delete without position), PBF rules, all 9 interface clients, logical
    routers, and all 9 BGP/OSPF/route-filter clients.
- **Deterministic model generator, parity tooling, docs & offline examples:**
  - Pinned contracts under `contracts/vendor/pan-scm-sdk/0.15.1/` and
    `contracts/vendor/pan-dev/fdd6556/` with retained licenses and `NOTICE`.
  - Stdlib-only `tools/generate_scm_models.py` (generating all 10 typed model
    namespaces with redacted `Debug`, `Optional<T>`/`Patch<T>`, and
    `Extensions<JsonValue>`) and `tools/verify_pan_scm_sdk_parity.py` asserting
    93/93 (100%) service + Commit/Jobs parity.
  - Offline runnable examples `crates/scm-sdk/examples/prisma_access.rs` and
    `crates/scm-sdk/examples/strata_config.rs`, plus guides `docs/PRISMA_ACCESS.md`
    and `docs/STRATA.md`.
- **Live wire-compatibility refinements:**
  - `strata::objects::models::application::ApplicationResponseModel.risk` accepts
    both JSON integers and base-10 numeric strings (as returned by live SCM for
    predefined applications) while preserving `pub risk: i64`.
  - `prisma_access::insights::models::common::InsightsResponseHeader.query_input`
    is modeled as `Patch<TypedMap<JsonValue>>` to handle live Insights v3.0
    responses that omit `header.queryInput` when no filter is supplied.

## 0.7.0 — IAM `airs_workspace` binding and 4-step Workspace Service provisioning

Fixes IAM scope-to-workspace binding to match the verified live SCM
`PUT /iam/v1/scopes/{name}` contract (`resource_type: "airs_workspace"` +
workspace UUID, omitting unset `metadata`), adds typed resource bind/unbind
helpers, and adds a first-class 4-step `WorkspaceServiceClient::provision`
workflow with stage-level recovery and safe rollback.

Published on 2026-12-16. The [registry verification](docs/releases/0.7.0/registry.json)
binds the published archive to the merged source and the annotated Goshawks tag
`v0.7.0`. [Release qualification](docs/releases/0.7.0/README.md) records the
candidate and publication checks.

### Changed (breaking)

- `shared::iam::IamScopesClient::bind_workspace(name, workspace_id, options)` now
  binds `resource_type: "airs_workspace"` and validates `workspace_id` as a UUID
  locally before authentication or dispatch (`ErrorKind::Validation`,
  `RemoteOutcome::NotSent`). Legacy `"workspace"` bindings and Gateway slugs
  (`ws-...`) are rejected by live SCM (`HTTP 400`).
- `IamScopesClient::create` and `IamScopesClient::update` now preserve unset
  resource `metadata` as omitted on the wire instead of injecting `"metadata": []`,
  while preserving explicitly supplied `metadata` arrays verbatim.
- `airs::gateway::AIGatewayWorkspacesClient::provision` now passes
  `workspace.id` (UUID) instead of `workspace.slug` to
  `IamScopesClient::bind_workspace` and verifies the returned binding receipt.

### Added

- `shared::iam::IamScopeResourceType` (`AirsWorkspace`, `Custom(String)`)
  exported under both `shared::iam` (`iam`) and `shared::iam::models`
  (`models-iam` / `models`), with `AIRS_WORKSPACE`, `from_wire`, `as_str`,
  `AsRef<str>`, `From`, and redacted `Debug`.
- `IamScopesClient::bind_resource`, `unbind_workspace`, and `unbind_resource`.
- `airs::gateway::DEFAULT_WORKSPACE_SERVICE_ENDPOINT`
  (`https://api.sase.paloaltonetworks.com/airs/workspace/v1`).
- `WorkspaceServiceClient::with_iam_endpoint(endpoint)` and automatic IAM scope
  + access-policy wiring inside `AIGatewayClient::workspace_service(endpoint)`.
- `WorkspaceServiceClient::provision`, `WorkspaceProvisionRequest`,
  `WorkspaceScopeRoleAssignment`, `WorkspaceProvisionOptions`,
  `WorkspaceProvisionResult`, `WorkspaceProvisionRecovery`,
  `WorkspaceProvisionError`, and `ProvisionStage::AssignAccessPolicies` covering
  Steps 1–4 (`POST /iam/v1/scopes` -> `POST /airs/workspace/v1/workspaces` ->
  `PUT /iam/v1/scopes/{name}` + receipt verification -> optional
  `POST /iam/v1/access_policies`).

## 0.6.0 — Shared IAM access policies and scope assignment

Adds `shared::iam::IamAccessPoliciesClient` (`/iam/v1/access_policies`), scope
and tenant PRN helpers, typed redacted access-policy models, and
`AIGatewayClient::iam_access_policies()`.

Published on 2026-12-15. The [registry verification](docs/releases/0.6.0/registry.json)
binds the published archive to the merged source and the annotated Goshawks tag
`v0.6.0`. [Release qualification](docs/releases/0.6.0/README.md) records the
candidate and publication checks.

### Added

- `shared::iam::IamAccessPoliciesClient` implementing `list`
  (`GET /access_policies` with optional `role` and `principal` filters), `get`
  (`GET /access_policies/{id}`), `create` (`POST /access_policies`),
  `assign_scope` (formats `prn:<tsg_id>::::<scope_name>` from OAuth
  `AuthContext` and calls `create`), and `delete` (`DELETE /access_policies/{id}`).
- `shared::iam::scope_resource_prn`, `shared::iam::tenant_resource_prn`, and
  `shared::iam::validate_access_policy_id`.
- Typed redacted models `IamAccessPolicyCreateRequest` (with `new`,
  `for_scope`, `for_tenant`, `with_extension`), `IamAccessPolicyListOptions`,
  `IamAccessPolicy`, and `IamAccessPolicyListResponse`, exported under both
  `shared::iam` (`iam`) and `shared::iam::models` (`models-iam` / `models`).
- `airs::gateway::AIGatewayClient::iam_access_policies()` reusing the facade's
  admitted IAM endpoint and OAuth context.

### Changed

- Tidied `README.md`, `AGENTS.md`, and `CLAUDE.md` with clearer installation,
  usage, and repository workflow instructions.

## 0.5.0 — AIRS management workspace header and exception patterns

Adds `x-workspace-id` workspace selection with a `"workspace_default"` fallback
for workspace-scoped AIRS management resource clients, and adds
`ExceptionPatternsClient` (`POST /v1/mgmt/exceptionpattern`).

Published on 2026-12-14. The [registry verification](docs/releases/0.5.0/registry.json)
binds the published archive to the merged source and the annotated Goshawks tag
`v0.5.0`. [Release qualification](docs/releases/0.5.0/README.md) records the
checks, including native runs on Linux x86-64, macOS ARM64 and Windows x86-64.

### Changed

- Workspace-scoped AIRS management resource clients (`ProfilesClient`,
  `TopicsClient`, `ApiKeysClient`, `CustomerAppsClient`, `ScanLogsClient`, and
  `ExceptionPatternsClient`) now send `x-workspace-id` on every request,
  defaulting to `DEFAULT_WORKSPACE_ID` (`"workspace_default"`) when no explicit
  workspace is selected.
- Unscoped management clients (`DashboardClient`, `DeploymentProfilesClient`,
  legacy `DlpProfilesClient`, `OAuthManagementClient`, and canonical
  `DlpClient`) remain free of `x-workspace-id`.

### Added

- `airs::management::DEFAULT_WORKSPACE_ID` (`"workspace_default"`).
- `with_workspace(&str) -> Result<Self>`, `with_default_workspace() -> Self`,
  and `workspace_id() -> &str` on `ManagementClient`, `ProfilesClient`,
  `TopicsClient`, `ApiKeysClient`, `CustomerAppsClient`, `ScanLogsClient`, and
  `ExceptionPatternsClient`. Workspace identifiers are validated locally
  (non-empty visible ASCII up to 256 bytes), marked sensitive on the wire, and
  omitted from `Debug` formatting.
- `airs::management::ExceptionPatternsClient` (and
  `ManagementClient::exception_patterns()`) implementing
  `POST /v1/mgmt/exceptionpattern`, plus typed redacted models
  `CreateExceptionPatternRequest` and `ExceptionPattern` (also exported under
  `airs::management::models` when `models-management` is enabled).

## 0.4.0 — Generated models split by product family

The generated models were one 6.8 MB file that every build compiled in full.
They are now one part per product family under `src/models/generated/`, and a
part compiles only when that family's models are enabled. No model, field or
public path changes.

Measured on one 32-core Linux host, rebuilding only this crate in the debug
profile: `scan` 10.0 s to 0.7 s, `dlp` 10.1 s to 0.9 s, `red-team` 10.1 s to
2.4 s, `gateway` 10.3 s to 5.9 s, all features 15.0 s to 11.2 s. The largest
generated file is now 0.66 MB.

Published on 2026-12-13. The [registry verification](docs/releases/0.4.0/registry.json)
binds the published archive to the merged source and the annotated Goshawks tag
`v0.4.0`. [Release qualification](docs/releases/0.4.0/README.md) records the
checks, including native runs on Linux x86-64, macOS ARM64 and Windows x86-64.

### Changed (breaking)

- A product feature now enables only its own typed model namespace. Before
  0.4.0 every product feature enabled all of them. With the default features,
  for example, `scm_sdk::airs::gateway::models` now needs `gateway`,
  `models-gateway` or `models`.
- To keep every model namespace, add the `models` feature. Its meaning is
  unchanged.

### Added

- `models-scan`, `models-management`, `models-model-security`,
  `models-red-team`, `models-gateway`, `models-agentguard`, `models-dlp` and
  `models-iam`: one family's typed models without its client. `models-core`
  holds the shared containers and is implied by all of them.
- `shared::models::Page` and `shared::models::PageableObject`, so
  `helpers::page_schema` stays available under every product feature. They are
  the same types as `dlp::models::Page` and `dlp::models::PageableObject`.
- `scripts/check-rust-matrix.py` runs several check contexts in parallel.

### Unchanged

- Wire behaviour, validation, schema roots and every public path under the
  features that enable it. With `models` or all features enabled the public
  surface is identical to 0.3.0 plus the two additions above.

## 0.3.0 — December 2026 specification adoption

Adopts pan.dev `5c22b41` and the official AI Gateway specification
`PaloAltoNetworks/openapi` `22c32c3`. See `docs/spec-adoption-2026-12-plan.md`.
No new operation has been exercised against a live tenant.

Published on 2026-12-13. The [registry verification](docs/releases/0.3.0/registry.json)
binds the published archive to the merged source and the annotated Goshawks tag
`v0.3.0`; [release qualification](docs/releases/0.3.0/README.md) records the
package checks.

### Compatibility

- No public item is removed and no existing method signature changes.
- The associated `SCHEMA` identifier changes on six generated models, which
  now validate against adopted schema roots: `ModelSecurityRuleResponse`,
  `CustomRuleCreateRequest`, `DataProfileResponse`, `PageDataProfileResponse`,
  `GatewayIntegrationCreateRequest` and `GatewayIntegrationUpdateRequest`.
- Model Security rule responses accept three absent fields as empty; callers
  can no longer tell an absent field from an empty one on those models.

### Security

- The crate now requires `serde_json` 1.0.157 or later (RUSTSEC-2026-0649,
  RUSTSEC-2026-0650, RUSTSEC-2026-0659) and `url` 2.5.9 or later
  (RUSTSEC-2026-0592). The lockfiles also leave the yanked `serde` 1.0.229
  and `pin-project-lite` 0.2.17. See `docs/DEPENDENCIES.md`.

### Fixed

- Model Security: a security rule, rule list or rule instance no longer fails
  to decode when `editable_fields`, `constant_values` or `default_values` is
  absent. The field types are unchanged and an absent field decodes as empty.
- DLP: a data profile response no longer fails when a detection rule has an
  unfamiliar `rule_type`.
- Responses are no longer rejected for a number outside a bound that the
  pinned vendor specification declares for requests.

### Added

- Model Security: `ModelSecurityArtifactScansClient`,
  `ModelSecurityArtifactsClient`, `ModelSecuritySupplyChainGroupsClient` and
  `ModelSecurityArtifactOverridesClient` (21 operations), with models under
  `models::data_plane` and `models::management`.
- Model Security: typed `channel`, `model_uuid`, supply chain security group,
  `analysis_type` and `artifact_type` fields on existing models;
  `CustomRuleCreateRequest.artifact_type`; `model_uuid`,
  `supply_chain_security_group_uuid` and `artifact_type` list filters.
- Red Teaming: `with_workspace`, `without_workspace` and `workspace_id` on
  `RedTeamClient` and seven resource clients, sending `x-workspace-id` on the
  88 operations that declare it; `WorkspaceScopeError`.
- DLP: `PeripheralsClient`, `OcrEnablementClient`, `EndpointPoliciesClient`,
  `DocumentTypesClient`, `EdmDatasetsClient`, `ReportsClient`,
  `IncidentsClient` and `LegacyIncidentsClient` (37 operations), with models
  under `models::api_v2` and `models::api_v1`.
- AI Gateway: `AIGatewayEgressAllowlistClient`, `WorkspaceServiceClient`,
  `RuntimeClient::create_message`, `count_message_tokens` and
  `create_decisions` (12 operations), with models under `models::official`.
- AI Gateway: `AIGatewayClient::with_workspace`, which adds the required
  `workspace_id` query to the 43 bound control-plane routes that declare it.
- AI Gateway: `tags` on integration create and update requests,
  `AIGatewayIntegrationsClient::list_with_options`, and
  `redact_ai_gateway_official_secrets` with `AI_GATEWAY_OFFICIAL_SECRET_FIELDS`.

- The offline `spec_adoption` example, which calls one adopted operation of
  each product family through a synthetic transport.

### Unchanged

- Default wire behaviour. Without a workspace selection, Red Team and Gateway
  requests are byte-identical to 0.2.6.
- Frozen 0.34.0 schema roots, fixtures, constants and helper outputs.
## 0.2.6 — Structured validation diagnostics

- Add optional, value-free validation diagnostics through
  `scm_sdk::error::Error::diagnostic()`: failure stage, bounded schema-owned
  paths, reason, expected/received JSON kinds and truncation metadata. Dynamic
  map keys and input values are never retained in this metadata.
- Distinguish request validation, response JSON parsing, response contract
  validation and typed response decoding where those seams expose diagnostics.
  Preserve HTTP status, request/operation identifiers and remote outcome when
  remapping buffered response failures.
- Keep ordinary error formatting redacted. Diagnostic collection is bounded,
  suppressed during discarded speculative branches, and does not change schema
  acceptance, defaults or validation resource limits.
- Add interpreter, engine and external-consumer regressions. See
  [native checks](docs/GATEWAY_DIAGNOSTICS_NATIVE_CHECKS.md) for the executed
  synthetic macOS ARM64 scope and remaining platform/service limitations.

The [registry verification](docs/releases/0.2.6/registry.json) binds the published
archive to the merged source and annotated Goshawks tag. Historical publication
and phase receipts retain their original scope.

## 0.2.5 — Portkey MCP tags (8e5da0e)

Publication and remote delivery require verified 0.2.5 registry, annotated-tag and
CI receipts (`docs/checks/release-registry-0.2.5.json`, `docs/checks/release-tag-v0.2.5.json`).


- Add `tags: Patch<TypedMap<String>>` to MCP integration and server create and
  update requests. Omitted, `null` and value stay distinct: on update `null`
  clears and a value replaces. Keys are validated against `^[a-zA-Z0-9_-]+$` and
  values must be strings, before authentication.
- Add typed `tags` to `McpIntegrationDetail`, `McpIntegration`,
  `GatewayMcpServer` and `GatewayMcpServerListItem`; non-conforming response
  values stay in `extensions`.
- Add a `tags` filter to `GatewayMcpServersClientListOptions`, the new
  `AIGatewayMcpIntegrationsClient::list_with_options` with
  `GatewayMcpIntegrationsClientListOptions`, and `airs::gateway::mcp_tags_filter`.
- Name `scm_sdk::data::TypedMap` and `Extensions` publicly, with `FromIterator`
  and `From<BTreeMap>` constructors.
- MCP request validation selects versioned `portkey:8e5da0e:` roots. Frozen
  standalone schema names are unchanged.
- Add the explicit `mcp_tags_live` acceptance example.

## 0.2.4 — TypeScript 0.35.0 directional profile models

Publication and remote delivery require
verified 0.2.4 registry, annotated-tag, and CI receipts.
Publication is established only by the verified
`docs/checks/release-registry-0.2.4.json` receipt; the delivery guard also requires
the annotated tag and successful CI evidence.

- Add `ContentTypeConfiguration` and `ContentTypeConfigurations`, their builders,
  and named validators `ContentTypeConfigurationSchema` and
  `ContentTypeConfigurationsSchema`: four added TypeScript exports. Independently
  optional prompt, response, tool-call and tool-response settings reuse existing
  protection types and preserve unknown direction keys.
- Add exactly five field occurrences: `AiSecurityProfile.content_type_mode`
  (`content-type-mode`), `AiSecurityProfile.content_type_configurations`
  (`content-type-configurations`),
  `ModelConfiguration.enable_full_conversation_inspection`
  (`enable-full-conversation-inspection`), and `dlp_tenant_id` on both
  `SecurityProfile` and `CreateSecurityProfileRequest`. All use `Optional<T>`;
  omitted settings stay absent and explicit false stays false.
- Create and update validate the current versioned request root before
  authentication or I/O. Newly modeled null/wrong-type values that previously
  passed as unknown extensions now fail request validation, matching upstream
  TypeScript 0.35.0. Existing standalone schema names remain frozen; select
  `typescript:0.35.0:<SchemaName>` for current validation of the six updated roots.
- Upstream 0.35.0 response schemas also reject invalid newly known values. Rust
  deliberately keeps its frozen tolerant profile response validation in both
  `Mode::Response` and `Mode::ResponseWithoutDefaults`, preserving unsupported
  values and explicit null in extensions. Representable values populate typed
  projections; explicit typed values take precedence over colliding extensions.
  The existing list default remains `[]`; disabling response defaults preserves
  omission without changing acceptance.
- Retain all existing endpoints, operation names, shared/legacy protections,
  capabilities, Rust 1.89, features and production dependency declarations. The 3,820
  capability / 448 method baseline remains scoped to TypeScript 0.34.0; this delta
  has its own additive ledger. The twelve vendor-unsupported Red Team query
  bindings retain their documented status.
- Refresh both the root and native-probe lockfiles to `rustls-webpki` 0.103.16 and `webpki-root-certs`
  1.0.10 for RUSTSEC-2026-0382 and RUSTSEC-2026-0383. Downstream applications
  retain their own lockfiles: update these transitive packages and audit the
  resolved graph; installing this crate does not replace an application lockfile.
- See the [directional profile guide](docs/DIRECTIONAL_PROFILES.md) and
  [offline example](crates/scm-sdk/examples/directional_profiles.rs). Directional
  live acceptance remains unverified. This entry does not establish a new
  published release or remote delivery.

## 0.2.3 — AIRS management 0.86.0 compatibility

Publication is established only by the verified
`docs/checks/release-registry-0.2.3.json` and
`docs/checks/release-tag-v0.2.3.json`. Until those exist and verify,
this entry describes the release candidate.

### Added and changed

- Reconciled all seven pinned Prisma AIRS specifications and 160 operations.
  Management 0.86.0 updates 42 existing operations; no existing route or SDK-only
  capability is removed. The other six audited specifications are unchanged.
- Schema-bound `TargetCreateRequestConnectionType` names `VERTEX_AI` and `N8N`;
  `TargetCreateRequestResponseMode` names `REALTIME`. Frozen TypeScript parity
  enums `TargetConnectionType` and `ResponseMode` retain `Unknown(String)` for
  these values. Existing names and wire values are unchanged.
- Added `VertexAIConnectionParams`, `VertexAIConnectionRedactParams`, and
  `MultiTurnClientSessionConfig`. The appended connection and multi-turn union
  branches may decode previously `Unknown(JsonValue)` shapes into
  `Variant5(VertexAIConnectionParams)` and `Variant3(MultiTurnClientSessionConfig)`.
  Legacy branch order and precedence remain unchanged; see the precise
  [union transition inventory](contracts/red-team-management-model-overlay.json).
- Added optional typed `basic_username`/`basic_password` projections to
  `BasicAuthAuthConfig` and `AuthConfigRequestVariant3`, and
  `audio_request_json`/`audio_curl` to `RestConnectionParams`,
  `StreamingConnectionParams`, `WebSocketConnectionParams`, and
  `ConnectionParamsRequestVariant2`. Representable values now live in typed
  fields instead of `extensions`; incompatible values remain losslessly in
  extensions. Missing, null and value remain distinct, and serialization preserves
  the wire document. An explicitly supplied typed field takes precedence over a
  colliding extension value.
- Added `TargetListOptions::profiling_status`, propagated through list, pages,
  items and list_all. Accepted filters are `NOT_STARTED`, `IN_PROGRESS`,
  `COMPLETED`, and `FAILED`; undeclared values fail before authentication or I/O.

### Migration and deliberately retained behavior

- The new vendor `status` domain is `DRAFT`/`ACTIVE`. The SDK continues to send
  caller-provided legacy `status` values unchanged rather than silently dropping
  or translating them. Migrate `FAILED`, `IN_PROGRESS`, and `COMPLETED` to
  `profiling_status` explicitly. `QUEUED` and `PARTIALLY_COMPLETE` have no declared
  replacement filter and may be rejected by the service. Response values such as
  `INIT`, `QUEUED`, and `PARTIALLY_COMPLETE` remain preserved.
- All 23 G10 default bindings remain unchanged. Default insertion is enabled
  unless `without_response_defaults()` is selected; that option preserves absent
  keys and explicit nulls without changing accepted documents.
- G25 response format tolerance, unknown response enum strings and object keys
  remain. Existing request formats, required fields/types, supported query options,
  path UUID validation, security limits and operation names remain enforced.
  Target error-log queries still accept only `limit`; `skip`/`search` are refused.
- Existing `api.apps` endpoint defaults remain. No automatic `api.sase` migration,
  dependency upgrade, MSRV change (Rust 1.89), default-feature change, or
  `serde_json/preserve_order` enablement is introduced.
- Offline fixtures and packaged consumers qualify implementation compatibility.
  Fresh read-only tenant probes authenticated successfully; all four target-list
  filter probes returned HTTP 403 and remain permission-blocked. These results
  establish neither target-list acceptance nor filtering effectiveness. The probed
  profile was `https://api.sase.paloaltonetworks.com/ai-red-teaming/mgmt`; the SDK
  default `https://api.apps.paloaltonetworks.com/ai-red-teaming/mgmt-plane` was not
  exercised by this receipt. Vertex AI,
  N8N, client-session, audio and realtime provider workflows remain experimental
  and live-unverified where credentials or compatible provider fixtures are absent.
  Historical 0.2.2 live results are not attributed to changed source.

## 0.2.2 — G25 response compatibility

This patch corrects G25 response compatibility. Publication is established only by the verified
[crates.io registry receipt](https://git.cdot.io/cdot.io/scm-sdk-rs/src/commit/f52675003208edcbb7fad5564405ebe3cf0903ea/docs/checks/release-registry-0.2.2.json) and
[remote tag receipt](https://git.cdot.io/cdot.io/scm-sdk-rs/src/commit/f52675003208edcbb7fad5564405ebe3cf0903ea/docs/checks/release-tag-v0.2.2.json); missing receipts mean
publication has not yet been verified. The receipts carry the exact published
source, archive checksum and publication date.

### Changed

- Both response modes now preserve strings without enforcing `uuid`, `rfc3339`,
  `datetime`, `date`, `duration`, `email`, `url`, or `regex` format checks across
  every SDK schema. String type checks remain. Request format checks are unchanged.
- Existing Red Team operations select their actual frozen TypeScript response
  schemas, retaining that baseline's presence, nullability, types and string
  bounds. Vendor-only string min/max bounds are request-only. New operations
  without a TypeScript counterpart retain vendor structure and types with the
  shared relaxed response formats and string bounds.
- Vendor-added optional typed projections preserve values they cannot represent
  in extension storage, including explicit null and unknown nested data. Omitted
  fields remain omitted. An explicit typed projection takes precedence over a raw
  extension with the same key, including every request-reachable projection model
  derived from the projection inventory in the
  [compatibility report](docs/G25_COMPATIBILITY.md). This includes `TargetMetadata`,
  `LanguageOption` and all three `JobCreateRequestJobMetadataVariant` models;
  standalone schema projections are documented separately.

### Deliberately retained

- Unknown response enum strings and object keys were already accepted; they stay
  accepted. This correction addresses formats and structural compatibility, not
  a closed response enum bug.
- The TypeScript baseline still rejects missing `category_display_name`, numeric
  `tsg_id`, and null `sub_category`. Its schema is selected exclusively rather
  than unioned with the vendor schema; vendor-permitted but TypeScript-invalid
  documents can still fail. The generated report quantifies these cases.
- Default insertion remains enabled unless callers opt into
  `RequestOptions::without_response_defaults()`. Both response modes accept the
  same documents. Required baseline fields/types/bounds, finite JSON and resource
  limits, request validation, authentication, destination admission and safe path
  encoding remain enforced. Vendor-only operations retain vendor requiredness,
  nullability, numeric/integer checks and array bounds. Frozen individual literals,
  discriminator dispatch, refinements and transforms remain as defined by the
  selected contract; only the listed string formats and vendor-only string bounds
  are relaxed. For operations without a TypeScript counterpart, no baseline
  establishes broader accepted structures or numeric domains. Structural
  cardinality and numeric domain constraints therefore remain as specified in
  the accepted plan; only the scoped string compatibility policy is relaxed.
  An unexpected out-of-domain response can still be rejected.
- All [76 caller-supplied UUID checks](docs/G25_COMPATIBILITY.md#retained-caller-uuid-checks)
  remain strict. The report lists every method and argument; accepting opaque IDs
  in responses does not make opaque request path IDs valid.
- `get_target_profile_error_logs` continues to allow only `limit`. Supplied `skip`
  and `search` are rejected, never silently dropped. CLI consumers must treat
  `--offset` and `--search` as usage errors for that call. No populated live error
  logs establish service support for these options. Other rejected query options
  are unchanged and listed in the report.
- Public API names/types, dependencies, feature defaults, Rust 1.89 minimum and
  G10 behavior remain. `serde_json/preserve_order` is not enabled. Generic model
  decode errors remain redacted to avoid exposing response data.

See [the operation and field comparison](docs/G25_COMPATIBILITY.md),
[qualification status](https://git.cdot.io/cdot.io/scm-sdk-rs/src/commit/f52675003208edcbb7fad5564405ebe3cf0903ea/docs/phase-status.json), and [live evidence](contracts/historical/0.2.2-live-evidence.json).
The reported airs-cli-rs loopback suite on worf has not been run here, and consumer
adoption is not claimed. Offline compatibility coverage does not imply additional
live privileges or service acceptance.

## 0.2.1 — 2026-10-18

Published 2026-10-18 from `80baf80f0f6d90f9b382e8895083ca30fa5e8997`.
Verified crates.io archive SHA256: `624f97bbc3fba604e0317d68c04a8ef88b35c104d504b44e1a235f38bd01d0d4`.

Additive Portkey access-policy update at `a27feb9efaac3653d2d94eca5d7d210944b6e160`.
The [crates.io release](https://crates.io/crates/scm-sdk/0.2.1) is verified only by
the [registry receipt](https://git.cdot.io/cdot.io/scm-sdk-rs/src/commit/f52675003208edcbb7fad5564405ebe3cf0903ea/docs/checks/release-registry-0.2.1.json); a missing receipt
means publication is not yet verified.

- Add create/list/get/update/delete with typed inputs and faithful open responses.
- Keep the explicit key-authenticated control plane separate from SCM OAuth.
- Preserve omission/null, optimistic concurrency and non-replayable writes.
- Add an executed offline example, independent schema fixtures and wire/security tests.
- Retain all existing SDK interfaces, G10 defaults, Red Team coverage, dependencies
  and Rust 1.89 minimum. No existing method contract changes.
- New calls remain experimental/live-unverified; no live policy writes were made.

See [access-policy documentation](docs/ACCESS_POLICIES.md) for scope and usage.

## 0.2.0 — 2026-10-18

Release of the pinned Prisma AIRS Red Team dataplane OpenAPI 0.93.0 at
`afef9d08030a56e18a04ea078f589313f1fa2b0c`. The
[registry receipt](https://git.cdot.io/cdot.io/scm-sdk-rs/src/commit/f52675003208edcbb7fad5564405ebe3cf0903ea/docs/checks/release-registry-0.2.0.json) identifies the verified
publication artifact and source. The G10 patch remains available as
[scm-sdk 0.1.1](https://crates.io/crates/scm-sdk/0.1.1).

### Added

- All 47 current dataplane operations now have native methods and independent
  executable wire fixtures. Eleven additions cover runtime profile association,
  static/dynamic ASR, report regeneration/status, four verdict override routes,
  raw CSV error-log download and typed V2 report download locations.
- Generate 152 vendor component DTOs under `airs::red_team::models::data_plane`,
  with unique new names also available from `models`. Add 55 optional typed
  fields to existing models, including audio, progress, verdict provenance and
  rich dynamic remediation categories. Existing field types and union identities remain.
- Required nullable override verdicts distinguish true, false and explicit null
  clearing. All six new writes preserve uncertain outcomes and never auto-replay.
- The packaged `red_team_dataplane` example validates an override offline and
  demonstrates application-owned async report calls without automatically
  following signed locations or polling a regeneration job.

### Changed — migration from 0.1.x

Current dataplane calls validate against the pinned vendor contract, while legacy
standalone schema names retain their frozen meaning. The following twelve option
bindings are absent from the current vendor specification. Supplying any now
returns a validation error **before authentication or transport**; they are never
silently discarded. Leave these fields unset and explicitly adapt any application
filtering or presentation pagination to the results the service actually returns.

| Native method | Option rejected when supplied |
| --- | --- |
| `reports().list_attacks` | `search` |
| `reports().list_goal_streams` | `skip` |
| `reports().list_goal_streams` | `limit` |
| `reports().list_goal_streams` | `search` |
| `custom_attack_reports().get_prompt_sets` | `search` |
| `custom_attack_reports().get_prompts_by_set` | `search` |
| `custom_attack_reports().list_custom_attacks` | `search` |
| `get_error_logs` | `search` |
| `get_target_profile_error_logs` | `skip` |
| `get_target_profile_error_logs` | `search` |
| `get_scan_statistics` | `date_range` |
| `get_scan_statistics` | `target_id` |

Other declared filters, including deprecated `threat`, remain supported; false
and zero stay on wire when supplied. Existing V1 `download_report` still returns
JSON. Typed `get_download_url` is a separate V2 call, requires a known `FileFormat`,
and never fetches its returned URL. `download_error_logs` returns `Bytes`, without
UTF-8 replacement or file writes. Regeneration returns its HTTP 202 background
job directly and preserves HTTP 409 conflicts without polling.

Strict vendor response roots are retained. Exactly four response-only presence
waivers permit older deployments to omit `audio_technique` on attack/multi-turn
attack details and `judge_reasoning` on attack/multi-turn outputs. No new endpoint
gets a requiredness waiver. Unknown response states/fields remain explicit.

### Fixed and retained

- Gate the Gateway-only buffered-alternative unit test on `gateway`; the published
  0.1.1 source's isolated Red Team unit-test compile issue does not affect ordinary
  Red Team consumer library builds.
- Rust MSRV remains 1.89; production dependencies and Cargo features are unchanged.
- The G10 default response policy, opt-in omission policy, operation names and
  complete [23-binding default inventory](docs/RESPONSE_DEFAULTS.md) are retained.
- Vendor contract coverage is separate from the frozen 448-method/3,820-capability
  TypeScript denominator and from live acceptance. New Red Team calls remain
  live-unverified; the selected tenant's read probes return permission failures.

## 0.1.1 — 2026-10-18

Published on [crates.io](https://crates.io/crates/scm-sdk/0.1.1) from reviewed source
`7efd1372806bd1969663993de3083d393b20cc62`; archive SHA-256:
`8339891e9a43582e26573355e65d95605f6865ea434365a649b215c69b01d154`.
The [registry receipt](https://git.cdot.io/cdot.io/scm-sdk-rs/src/commit/f52675003208edcbb7fad5564405ebe3cf0903ea/docs/checks/release-registry-0.1.1.json) records the downloaded
artifact and both clean compiler qualifications. Post-publication documentation
and development guardrails preserve the source tag and published crate contents.

### Added

- Packaged offline example `examples/response_defaults.rs`, exercising both
  response policies and the new public methods without credentials or network IO.
- `RequestOptions::without_response_defaults()` and
  `RequestOptions::response_defaults()`: per-operation opt-in that validates typed
  JSON responses (buffered contracts and Gateway SSE contract events) without
  inserting frozen schema defaults, so consumers can distinguish a server value
  from a default such as a Red Team target's `ws_response_timeout: 110` or
  `basic_auth_location: "HEADER"`. Acceptance is identical to the default policy;
  operation names, retries and pagination are unchanged.
- `validation::Mode::ResponseWithoutDefaults` (on the non-exhaustive `Mode`) for
  direct validation and generated `parse`/`build_validated` calls.

### Fixed

- Bind live-qualification receipt versions to the crate manifest so new patch
  versions are verified without accepting stale SDK receipts.
- Preserve identical validator copy-budget accounting when omitted response
  defaults are suppressed, including rejection at the same resource limits.
- Accept EOF or a connection reset as transport closure in the cancellation
  regression test; unexpected bytes, other errors and timeouts still fail.

### Documentation

- Update the packaged README from the published 0.1.0 snapshot and document the
  23 schema-default bindings, response policy, current release and provenance.
  Production dependencies, feature defaults and Rust 1.89 support are unchanged.

Default behaviour is unchanged: responses still receive the source SDK defaults.
See [VALIDATION.md](docs/VALIDATION.md#responses-without-inserted-defaults).

## 0.1.0 — 2026-10-17

Initial native Rust implementation of the frozen Prisma AIRS TypeScript SDK
0.34.0 (`4a80dbdb3dc14365e1c25d838ac0bd139485d48c`), covering all **448 concrete
methods** and **3,820 exported capabilities** through explicit native interfaces
and documented language adaptations. Published on
[crates.io](https://crates.io/crates/scm-sdk/0.1.0) from source commit
`4f65dc48686a3b701ed0585812fcca46859f7e5a`; archive SHA-256:
`6d555d955c3734dd5ee78f7173569bdecd4426095b2ffedc4b77d8f0f2c2e8d9`.
The [publication receipt](https://git.cdot.io/cdot.io/scm-sdk-rs/src/commit/f52675003208edcbb7fad5564405ebe3cf0903ea/docs/checks/release-registry-0.1.0.json) records provenance.

### Added

- Async scanning, management, canonical DLP/IAM, Model Security, Red Team, Gateway
  control/telemetry/runtime, experimental AgentGuard and realtime, and structured
  provisioning/recovery workflows.
- Native typed models, bounded validation/normalization, unknown response data
  preservation, omission/null/value types, finite numbers, binary inputs,
  multipart, SSE and bounded pagination with partial/resumable collections.
- Isolated explicit configuration/environment loading, immutable OAuth identity,
  deduplicated cancellable token refresh, configurable buffers and bounded
  metadata subscriptions, exact-byte scan HMAC and distinct runtime credentials.
- Injected transports and destination policy, TLS/redirect checks, bounded
  resources/deadlines, safe read retries, and explicit uncertain mutation outcomes.
- Sanitized native errors/problem metadata and optional metadata-only tracing.
  Consumers own runtimes and subscribers; the packaged crate needs no Node.
- Complete source-bound operation/export ledgers, independent frozen Zod/wire
  oracles, compiled external public probes, extracted-archive verification and
  enforced dependency advisory/license/source checks.

### Qualification and compatibility

Rust minimum: **1.89**. Current pinned verification also uses **1.99.0**.
[Phase records](https://git.cdot.io/cdot.io/scm-sdk-rs/src/commit/f52675003208edcbb7fad5564405ebe3cf0903ea/docs/phase-status.json) retain actual Claude Code scores, accepted
source fingerprints, and passing checks. [Release evidence](docs/RELEASE.md)
separately identifies the clean-commit archive proof.
Historical 0.2.2 live acceptance uses its archived [receipt](contracts/historical/0.2.2-live-evidence.json) and
[per-method matrix](contracts/native-operations.json); full implementation is
separate from actual service qualification.

Linux x86_64 musl and `x86_64-unknown-linux-gnu` have retained native execution
evidence; GNU scope follows the recorded compiler/feature reports. The remaining
three declared targets have compile-only boundaries. Current remote CI outcomes are recorded in
[phase status](https://git.cdot.io/cdot.io/scm-sdk-rs/src/commit/f52675003208edcbb7fad5564405ebe3cf0903ea/docs/phase-status.json).
AgentGuard and realtime remain experimental. See [stability](docs/STABILITY.md),
[platforms](docs/PLATFORMS.md), [security](docs/SECURITY.md),
[release](docs/RELEASE.md), and [live acceptance](docs/LIVE_ACCEPTANCE.md).

### JSON boundary hardening

- Preserve exact wide numbers in typed model, HTTP, SSE and realtime decoding under arbitrary-precision dependency feature unification.
- Reserved Serde protocol object keys fail with sanitized errors before coercion or outgoing writes; the exact Rust security restriction is documented in [MODELS.md](docs/MODELS.md#reserved-json-protocol-keys).
