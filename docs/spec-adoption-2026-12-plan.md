# Specification adoption, December 2026

Status: implemented on branch `spec-adoption-2026-12`. Nothing here has been
exercised against a live tenant, published or released.

## Authorization

The owner asked on 2026-12-12 for a review of the upstream OpenAPI
specifications of the SCM products this SDK covers, and signed off the
resulting change list the same day with four decisions:

1. **Official AI Gateway specification.** The SDK uses
   `PaloAltoNetworks/openapi` `openapi.yaml`. That repository publishes no
   license; the owner, who represents the product at Palo Alto Networks,
   authorized its use. This supersedes the earlier "excluded pending license"
   disposition for new work. The frozen manifest entry for commit `2931d49`
   is unchanged and remains the TypeScript baseline's historical record.
2. **Model Security rule responses.** Keep the public field types and waive
   presence on responses.
3. **DLP.** Adopt every family the SDK lacked, including the incident routes
   upstream marks as deprecated.
4. **Delivery.** One pull request.

## Pinned sources

| Source | Commit | Local path |
| --- | --- | --- |
| `PaloAltoNetworks/pan.dev` | `5c22b415694b1375880dff5d25b33be15ace5265` (2026-12-11) | `contracts/vendor/pan-dev/5c22b41` |
| `PaloAltoNetworks/openapi` | `22c32c31246fc6c6e92d4b467f65e4450af73f62` (2026-12-12) | `contracts/vendor/panw-ai-gateway/22c32c3` |

Each directory has a `source.json` with the path, SHA-256, Git blob identity
and byte count of every file. The pan.dev snapshot carries the repository's MIT
license. The gateway snapshot records the owner authorization instead.

The official `airs_drift.py` receipt for pan.dev `5c22b41` is
`docs/evidence/spec-adoption-2026-12/airs-drift-5c22b415694b1375880dff5d25b33be15ace5265.json`:
297 classified changes. The AIRS runtime management and scan specifications are
byte-identical to the previous pin and need no change.

## Design

`tools/vendor_openapi.py` lowers OpenAPI 3.0 and 3.1 schemas to the existing
native validation graph. It generalizes the Red Team dataplane compiler and
fails on any keyword, format or shape it does not implement. `tools/spec_adoption.py`
configures the sources and is called by `tools/generate_models.py`.

- **Frozen contracts are untouched.** No 0.34.0 graph node, root or fixture
  changes. `spec_adoption.py --check` rebuilds the historical graph from the
  current one and compares.
- **New operations** validate against `vendor:<source>:<pin>:<operationId>:query|body|response`
  roots and return generated models in one module per source.
- **Existing models** gain optional typed views of new response fields. A value
  that does not fit a view stays in `extensions`.
- **Frozen contracts that must change** are cloned under `adopted:2026-12:` roots
  with their complete ancestor closure, as the Portkey MCP tags overlay does.
- **Scan results (added later, issue #16).** The scan specification is unchanged,
  but its `ExampleAsyncScanResults` omits `timeout`, `error` and `errors`, which its
  schema requires. The response clone makes them optional and visible as
  `Optional<T>`. `ScanIdResult.result` also accepts `null` and `{}`, both as
  `Patch::Null`; no published example shows that form.
- **AgentGuard scans (added later, issue #12).** AgentGuard has no published
  specification. `ArtifactScanDetailResponseSchema`, the skill scan of the sibling
  route `/v1/artifact-scans`, publishes `fingerprint` and `artifact_type` as
  nullable, and a null `fingerprint` was recorded live on the AgentGuard route. The
  response clone accepts null in these two fields only, visible as `Nullable<T>`.
- **Integration workspaces (added later, issue #22).** The frozen
  `GatewayIntegrationWorkspacesResponseSchema` requires `global_workspace_access`.
  The specification does not declare that field on `IntegrationWorkspacesResponse`,
  and publishes the same setting as nullable on `IntegrationDetailResponse` and on
  both MCP integration answers. `null` was observed live; a missing field
  was not. The response clone accepts both, visible as `Patch<T>`.
- **Guardrail detail (added later, issue #30).** The frozen
  `GatewayGuardrailDetailSchema` requires `async`, `sequential` and `deny` in
  `actions` and `is_enabled` in each check. The specification uses one schema for
  requests and answers: it requires `async` and `deny`, does not declare
  `sequential`, and leaves `is_enabled` optional. An answer without `async`,
  `sequential` and `is_enabled` was observed live; one without `deny` was not. The
  response clone lets the four be missing, visible as `Optional<T>`; `null` still
  fails, because nothing published or observed shows it.
- **Responses stream events (added later, issue #23).** The frozen
  `GatewayInferenceResponseStreamEventSchema` is a closed union of 32 events, the same
  that `ResponseStreamEvent` publishes. Its clone selects the variant by the literal
  `type` and keeps an event of any other type. The variants are unchanged, so an event
  of a published type is accepted or refused as before.
- **Requests stay strict; responses stay tolerant.** Length and numeric bounds
  bind requests only. Unknown response fields and vocabulary are preserved.
- **Reviewed lowerings are explicit.** A `oneOf` without a discriminator is
  accepted only when the compiler can prove its branches exclusive or the
  pointer is listed. A replacement schema is pinned to the SHA-256 of the
  upstream text it replaces. Every constraint that is recorded but not enforced
  locally is listed in the ledger.

Independent evidence: `tools/spec-adoption-fixtures.mjs` samples a full and a
minimal request and response for each adopted operation from the pinned
documents, validates them with AJV against those documents, and writes
`contracts/spec-adoption/2026-12/wire-fixtures.json`. Rust tests drive the real
client methods with that corpus and require the typed response to serialize
back to exactly the fixture.

## What was adopted

| Product | Operations added | Other changes |
| --- | --- | --- |
| AIRS runtime | 0 | None; upstream unchanged |
| Model Security | 21 | Rule response decode fix; typed views; `artifact_type` on custom-rule create; three list filters |
| Red Teaming | 0 | Workspace selection (`x-workspace-id`) on 88 of 94 operations; `WorkspaceScopeError` |
| DLP | 37 | Detection-rule tolerance on data profile responses |
| AI Gateway | 12 | Workspace selection on 43 control-plane routes; integration tags and list filters; OAuth secret redaction helper |

Details are in the product guides: [Model Security](MODEL_SECURITY.md),
[Red Teaming](RED_TEAM.md), [DLP](DLP.md), [Gateway control](GATEWAY_CONTROL.md)
and [Gateway runtime](GATEWAY_RUNTIME.md).

### Reviewed upstream constructs

- **Model Security management:** six condition `oneOf` unions have no
  discriminator and include a recursive group; they are tried in order.
- **DLP peripherals:** each request branch is declared as `allOf` of the union
  that contains it. The branches are flattened and tagged by the literal their
  descriptions document.
- **DLP merge-patch requests:** the generator publishes members as
  `{present, undefined}` wrappers. Each member takes the type of the matching
  full-request member.
- **Gateway egress update:** `anyOf` of `required` lists ("at least one of") is
  recorded and enforced by the client.

This adoption was released as scm-sdk 0.3.0 on 2026-12-13; see
[release qualification](releases/0.3.0/README.md).

## Not adopted

- Gateway `/analytics/*`, assistants and threads, and the official API-key
  route shapes. The SDK's existing routes differ and predate this adoption.
- Streaming for `/messages`: the official specification documents no streaming
  response.
- Moving the `airs_drift.py` baseline. See [drift monitoring](DRIFT.md).

## Verification

Local only, on Linux x86-64:

- `tools/spec_adoption.py --check --require-complete`: all 70 adopted
  operations have a native method that names its pinned roots.
- `tools/test_spec_adoption.py`: compiler, pin, overlay and ledger tests.
- Rust contract tests: `model_security_supply_chain_contracts`,
  `red_team_workspace_contracts`, `dlp_adoption_contracts`,
  `gateway_official_contracts`, and one added test in `red_team_contracts`.
- The project Rust check set (`scripts/check-rust.py`); results are summarized
  in `docs/evidence/spec-adoption-2026-12/local-verification.json`.

The static source check now compares the checkout with
`docs/current-source-readset.json`. Because Rust inputs changed, the 48
original Linux Rust results are no longer reusable evidence for this source;
the check reports that explicitly. See [CI](CI.md).

Open before release: live acceptance for every new operation, fleet
qualification of the changed source, and the release process itself.
