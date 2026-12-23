# AgentGuard read-only client

Enable `agentguard` and construct `airs::agentguard::AgentGuardClient::new(client, data_endpoint, management_endpoint)`. The client must have OAuth authentication. Both endpoints must be admitted by the same destination policy. The constructor shares transport, provider, session, limiter and bounds while deriving `x-tsg-id` exclusively from the provider's immutable tenant. It performs no implicit environment or tenant-file reads. `data_client` and `management_client` expose the scoped clients explicitly.

The frozen experimental browser-derived contracts provide four methods:

| Native method | Plane | Route and query |
| --- | --- | --- |
| `list_scans` | Data | `GET /v1/scans`; optional ordered `skip`, `limit`, `isBackgroundRefresh`, `start_time`, `end_time` |
| `get_scan_stats` | Data | `GET /v1/stats/scans`; `time_period=30_DAYS` by default, the sole supported period |
| `list_scan_vulnerabilities` | Data | `GET /v1/scans/{scan_uuid}/vulnerabilities`; required UUID, no invented filters |
| `list_rules` | Management | `GET /v1/rules`; optional ordered `skip`, `limit` |

Typical PANW bases are `https://api.apps.paloaltonetworks.com/aiag/data` and `https://api.apps.paloaltonetworks.com/aiag/mgmt`; callers select them explicitly. Every method takes `Option<&RequestOptions>` last. Query validation and bounded serialization precede authentication. Pagination counts are safe nonnegative integers, limits are positive, explicit zero and false remain present, timestamps accept explicit offsets, and a start after the end fails locally. Missing pagination fields stay absent. Requests carry exactly OAuth bearer, tenant, service-name and SDK User-Agent headers; GET bodies are empty.

## Result semantics

Typed response models validate required shape, nullable fields and numeric bounds while retaining unknown fields and future vocabulary. A null percentage change means unavailable. Batch scan rows and their children are both returned; aggregating them as independent scans can double count. Findings may contain source code, file paths and other sensitive data. Explicit serialization preserves those fields; ordinary formatting is redacted.

`list_rules` returns one observed catalog page. Its `pagination.total_items` is the current page count, not a catalog total. A catalog default is not proof of effective tenant policy. These four source methods have no exported all-page helper; the SDK does not claim collection completeness from this envelope. Applications may walk explicit bounded offsets until a short/empty page with duplicate protection.

### Nulls, missing fields and totals

The AgentGuard routes have no published specification. The field types come from the frozen TypeScript contract, which was derived from browser traffic. Two fields of a scan differ from it, in responses only:

| Field of `AgentGuardScan` | Type | Evidence that it can be null |
| --- | --- | --- |
| `fingerprint` | `Nullable<String>` | prisma-airs-cli recorded a null from the live `GET /v1/scans` on 2026-10-20. The published Model Security data plane specification says of the skill scans on its own route, `/v1/artifact-scans`: "null until the archive is analyzed". |
| `artifact_type` | `Nullable<String>` | The same published schema: "null until then", that is, until the artifact is classified. Not seen on the AgentGuard route. |

Handle `Nullable::Null` as "not known yet"; do not print or compare it as an empty text. The key itself must be present, as for every `Nullable` field.

A null in any other required field still fails the whole answer with `ErrorKind::Decode`. For `uuid`, `tsg_id`, `created_at`, `updated_at`, `name` and `status` of a scan, the published schema of the sibling route requires a value too. For `is_batch` and `child_scan_uuids`, for the required fields inside `summary`, `eval_summary` and `eval_details`, and for those of vulnerabilities, rules and statistics, no null has been recorded on the AgentGuard routes. That is not proof that none occurs: the live check of the scan list stopped at the first null, which was `fingerprint`. The sibling API also has findings and custom rules, some with nullable fields (`file`, `remediation`), but their shapes differ too much to serve as evidence here. If the service sends one, `Error::diagnostic()` names the field without its value; please report it.

`pagination.total_items` is required in all three lists. A missing or null total fails with `ErrorKind::Decode`, and so does a page without `scans`, `vulnerabilities` or `rules`; neither is read as zero or as an empty page. The sibling API publishes its `total_items` as optional and nullable. The SDK still requires it here, because no AgentGuard answer without a total has been recorded and a lost total should not go unnoticed.

The route for vulnerabilities takes no paging query, and the SDK does not compare its total with the rows. A total above the number of rows means that the list is incomplete. An equal total does not prove that the list is complete: it is not verified that this total counts more than the returned rows.

`RequestOptions::without_response_defaults()` changes nothing here. No AgentGuard response contract has a default value, so the SDK never adds a field that the service did not send, under either policy.

## Qualification and evidence

This surface is implemented and independently tested offline. Browser-derived source evidence is separate from live acceptance; Phase 8 qualification is still required. No AgentGuard mutation or unsupported query filter is invented.

`tests/agentguard_contracts.rs` independently specifies every route, plane, exact ordered query/header set, empty body and typed response. It also exercises nulls field by field, pages without a total or rows under both response policies, omission/default behavior, unknown-field retention, required/null structure, negative counts, source-code formatting redaction, pre-auth validation and resource bounds, destination admission, session cancellation and total deadlines. `contracts/native-operation-mappings/agentguard-oauth.json` records the four exact public owning paths and concrete test bindings.
