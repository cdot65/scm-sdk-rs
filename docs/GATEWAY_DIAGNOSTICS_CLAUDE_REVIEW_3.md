# Claude Code source review, iteration 3

Score: **8.5/10**. Historical snapshot; later changes need another review.

Actual model: `claude-sonnet-5-5`; read-only Read/Grep/Glob, no MCP.
No native build/tests, services or credential stores were accessed.
All scoped hashes were verified unchanged after review.

## Structured result

```json
{
  "repository": "/Users/cdot/development/goshawks.io/scm-sdk-rs",
  "score": 8.5,
  "assessment": "Source-review-only; nothing was compiled or run. I found no compile, type, feature, redaction, acceptance, budget or ownership defect in the scoped diff. The diagnostic is attached once, at the deepest committing walk failure. Path segments are prepended on unwind and only when a diagnostic exists, so Limit errors and non-diagnostic errors are untouched. Union, discriminated-union and one-of alternatives go through `probe`, which turns collection off and restores the flag afterwards, so discarded branches neither allocate metadata nor use the one-diagnostic allowance. I found no other `walk` caller that discards an error: pipeline, intersection, discriminated-union selection, array, record, object, catchall and top-level callers all propagate. Acceptance logic is unchanged apart from `walk` becoming a wrapper around `walk_inner`. `diagnostic()` does no extra validation walk and never reads scalar contents or input keys. It copies only a node id that exists in the trusted graph, and the schema-evidence nodes I read support the expected kinds and paths the tests assert. Redaction holds: `Error` Debug and Display never print the diagnostic, `ValidationDiagnostic` Debug is fixed text, field names come only from schema properties, and dynamic keys become `MapMember`. The engine helper builds a fresh error, copies only the diagnostic and stage, and drops everything else the validator attached. `annotate` then applies status, request id, operation and `RemoteOutcome::Unknown`. `with_status`, `with_metadata` and `with_outcome` mutate in place, so the diagnostic survives. `Error` stays `Arc`-backed, so the 128-byte size assertion is unaffected. Both engine callers (`send_contract_one_of` and `decode_contract`) are changed consistently. `models/support.rs` keeps the `Validation` kind and only adds a stage. The unchanged generated `GatewayDeploymentUpdateRequest::parse` delegates to `support::parse`, which carries the diagnostic. The gateway-gated test module, the `airs::gateway::models` path, the `Registry`/`Graph` literal fields, the `ValidationLimits` fields and `validate()` ranges, and the `Client::builder().validation_limits` method are all consistent with the source I read. I hand-traced the 70-deep truncation test (path length 64, root prefix kept) and the speculative-allowance test (union s006477 of literals 0/1, ZodAny s000010) and both hold. What remains is minor: a misleading test comment, and path-less diagnostics on multipart validation. Native acceptance has not been done and is still required.",
  "findings": [
    {
      "severity": "low",
      "title": "Test comment mis-describes the union under test",
      "path": "crates/scm-sdk/src/validation/tests/diagnostics.rs",
      "line": 216,
      "evidence": "The comment says s006477 is 'a union of boolean and 0/1 number schemas'. schema-evidence.json shows s006477 is a ZodUnion of two ZodLiteral nodes (0 and 1, s006478 and s006479) with no boolean variant. The test assertions are still correct for a string input.",
      "impact": "Documentation inaccuracy only. A future maintainer could misread what the allowance test exercises.",
      "recommendation": "Correct the comment to say the union is two numeric literals."
    },
    {
      "severity": "low",
      "title": "Multipart request validation yields a path-less diagnostic",
      "path": "crates/scm-sdk/src/validation.rs",
      "line": 306,
      "evidence": "`parse_multipart_with_limits` calls `context.walk(child_schema, values.get(key), 1)?` with no `at_diagnostic_field(key)` mapping, unlike `object()` at validation.rs:974-976. A failing multipart field therefore gets a diagnostic from the inner walk with an empty path.",
      "impact": "The diagnostic is still value-free and correct in kind, but it does not name the failing multipart field. This is a coverage gap in a gateway-only path, not a leak or regression, and the docs do not promise a path there.",
      "recommendation": "Either document that multipart diagnostics carry no field path, or prepend the schema property name there in a later change."
    }
  ],
  "verification": {
    "executed": [
      "Read scm-sdk-rs-scope.md in full",
      "Read the full scm-sdk-rs-diff.patch: engine.rs, engine/tests.rs, error.rs, models/support.rs, validation.rs, validation/tests.rs, docs/ERRORS.md and docs/VALIDATION.md hunks",
      "Read schema-evidence.json in full: roots, s006508/s006509 deployment request, s006470 auth_settings, s006477 literal union, s000041/s000042, s006300 service-key request with required type, s000637 organisation info, s009458 PolicyLatencySchema",
      "Read generated-parser-evidence.md: GatewayDeploymentUpdateRequest::parse delegating to support::parse, and the Cargo feature declarations",
      "Read the full current error/diagnostic.rs, including its two unit tests",
      "Read the full validation/tests/diagnostics.rs (all tests, including the synthetic 70-level truncation graph and the probe/allowance test)",
      "Read validation.rs: ValidationLimits and validate(), Registry and Graph, sid, parse and parse_one_of_with_limits, the multipart path, Context::new, probe, walk, diagnostic, walk_inner (wrappers, pipeline, array, record, union, discriminated union, intersection, enum, literal, string, number, boolean, null, effects) and object()",
      "Grepped every walk and probe call site in validation.rs to check for error-recovering committing walks",
      "Read error.rs: Error, ErrorDetails, the new diagnostic accessors and builders, details_mut, with_metadata, with_status, with_outcome, Debug and Display",
      "Read engine.rs: BufferedResponse::annotate, send_contract, send_contract_one_of, decode_contract, send_optional_contract, contract_response_failure and normalize_contract",
      "Read the engine/tests.rs header, harness (Scripted, Reply, client, endpoint) and the scoped diff additions: the decode-stage test and the four tests at the end of the file",
      "Checked lib.rs exports (pub mod error), the airs::gateway::models path, the workspace lints (unsafe_code forbid, clippy all warn), the feature cfgs, and for leftover Context struct literals in other tests (none found)"
    ],
    "not_executed": [
      "No cargo build, check, clippy, test or fmt runs",
      "No network, services or real credentials",
      "No native acceptance or release gates",
      "AI-Red-Teaming-bulk-scan.csv and brief/ were excluded as instructed"
    ],
    "limitations": [
      "Compile and type conclusions come from reading the source only. They have not been confirmed by rustc or clippy",
      "I did not build `--no-default-features` or other feature subsets. A dead-code warning for `with_diagnostic_stage` is possible when `models` is off, but I could not verify it and it would be a warning only",
      "Only the supplied schema-evidence excerpt and targeted greps were used for the frozen graph. The full graph was not read",
      "The generated parser is covered by the supplied excerpt only",
      "Whether the engine tests' expectations hold at runtime, such as the `{}` / `bool` model-stage trick and `max_work: 1` timing, was traced by hand, not run"
    ]
  },
  "deferred_work": [
    "Native build, test and clippy acceptance, including a feature-matrix compile check",
    "Adoption of the SDK getter in the CLI, deliberately deferred and still pinned to scm-sdk 0.2.4",
    "Optional multipart field-path diagnostics"
  ],
  "verdict": "Source-review-only score of 8.5/10. No critical, high or medium defect found in the scoped implementation, and the two low items are cosmetic or coverage notes. This is not a release or acceptance decision: the code has not been compiled or tested, and native validation is still required."
}
```

## Snapshot bindings

```json
{
  "repository": "/Users/cdot/development/goshawks.io/scm-sdk-rs",
  "head": "c81b263c3214d4f5bd26099ffd6e318c2bcda346",
  "files": {
    "crates/scm-sdk/src/engine.rs": "c8a15485c490a5b394f7d9c64856690e81b74e102419fcbf832d4b7e01a15899",
    "crates/scm-sdk/src/engine/tests.rs": "24ddb869cf3d8f55b1c832a0815d568d0992f70140fad3fa35f3c0cd0ca9f8e4",
    "crates/scm-sdk/src/error.rs": "354e991fa931c764e6f3832b45e73b60e9b45f3c06fc6cdc9a0cb3c2d16c4a12",
    "crates/scm-sdk/src/error/diagnostic.rs": "771f122f9f9b0f4024ac10201e8891d69c03f847375b8bc5ec6b28a2c3410b0d",
    "crates/scm-sdk/src/models/support.rs": "c57d415f1220298bcaffe19a4b973fc98f68e8f870edaa22b5c4f14e62f84227",
    "crates/scm-sdk/src/validation.rs": "c72610ea2060cc7570495c832e912d771f774733c6f0d156b79145cf3d22b43e",
    "crates/scm-sdk/src/validation/tests.rs": "e612dc52501cb527896a143eaaa3c7ca20925767ae2669afa7525cd69e30fb37",
    "crates/scm-sdk/src/validation/tests/diagnostics.rs": "18eaca24e38506707d34b85d5d5a2635eb556e3ec0f6f19c8d123f1f483adfbf",
    "docs/ERRORS.md": "e14c9ed42abe45427919f24827f8d76a1efd62bd2b3551b01f4ee00ade2f8d16",
    "docs/VALIDATION.md": "b4341c821983fabf01fa7584bd40335cfdd1c740f3776dfa5733a3f3a514cea1"
  }
}
```
