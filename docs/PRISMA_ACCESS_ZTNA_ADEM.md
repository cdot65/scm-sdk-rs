# Prisma Access ZTNA Connector v2.0 and ADEM Telemetry v2

`scm_sdk::prisma_access::ztna` (feature `prisma-access-ztna` /
`models-prisma-access-ztna`) and `scm_sdk::prisma_access::adem` (feature
`prisma-access-adem` / `models-prisma-access-adem`) extend
`PrismaAccessClient` with official `PaloAltoNetworks/pan.dev` (`fdd6556`)
OpenAPI contracts for ZTNA Connector management and ADEM telemetry. Both are
also included in the umbrella `prisma-access` and `models-prisma-access`
features.

Both planes target `DEFAULT_SASE_ENDPOINT` (`https://api.sase.paloaltonetworks.com`)
and require explicit SASE host opt-in on `PrismaAccessClient`
(`.with_sase_endpoint(...)` / `.with_sase_client(...)`, or `.ztna_at(ep)` /
`.adem_at(ep)`) so caller `DestinationPolicy` is never bypassed implicitly.

## ZTNA Connector v2.0 (`scm_sdk::prisma_access::ztna`)

Covers all 37 paths in `latest_ztna_connector-v1.1.yaml` under
`/sse/connector/v2.0/api`:

- `ztna.tenant()` — `license`, `status`, `start_onboarding`, `start_offboarding`
- `ztna.connector_groups()` — CRUD, `filters`, `list_connectors`,
  `list_applications`, `list_subnets`, `list_wildcards`, scheduled upgrade CRUD
  + `scheduled_upgrade_status`
- `ztna.connectors()` — CRUD, `filters`, `get_quiesce` / `set_quiesce`,
  scheduled upgrade CRUD + `scheduled_upgrade_status`, packet captures (`list`,
  `create`, `stop`, bounded `download_pcap`), and tech-support bundles (`list`,
  `create`, `stop`, bounded `download_tech_support_file`)
- `ztna.connector_images()` — `list`
- `ztna.applications()`, `ztna.subnets()`, `ztna.wildcards()` — full CRUD + `filters`
- `ztna.discovered_applications()` — `list` + `filters`

All types redact `Debug` output (including `token_secret` inside connector and
group status payloads), validate IDs and required fields locally before
dispatch, and keep all mutating calls non-replayable (`RemoteOutcome::Unknown`
on ambiguous post-send failures).

## ADEM Telemetry v2 (`scm_sdk::prisma_access::adem`)

Covers all 13 read-only telemetry endpoints in `New-ADEM-Spec.yaml` under
`/adem/telemetry/v2`:

- `agent_properties`, `agent_metric`, `agent_score`
- `application_metric`, `application_score`, `internet_metric`
- `nav_traffic`, `route_hops`
- `rum_metric`, `rum_score`
- `zoom_participant`, `zoom_participant_score`, `zoom_qos`

Sends required `Prisma-Tenant` (auto-derived from OAuth2 context or supplied via
`with_tenant_id`), optional `Prisma-SubTenant` (`with_sub_tenant_id`), and
optional `Prisma-Client-RequestId` headers, with typed `AdemEndpointType`,
`AdemResponseType`, `AdemQueryOptions`, and redacted lossless `AdemResponse`.

Offline synthetic contract tests live in
`crates/scm-sdk/tests/prisma_access_ztna_adem_contracts.rs`. Note that tenants
without ZTNA Connector onboarding or ADEM licensing enabled will receive
service-level rejections (`HTTP 424` / `401`) on live calls; offline contract
coverage does not establish tenant enablement.
