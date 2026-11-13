# Claude Code source review, iteration 4

Score: **8.7/10**. Historical snapshot; later changes need another review.

Actual model: `claude-sonnet-5-5`; read-only Read/Grep/Glob, no MCP.
No native build/tests, services or credential stores were accessed.
All scoped hashes were verified unchanged after review.

## Structured result

```json
{
  "repository": "/Users/cdot/development/goshawks.io/scm-sdk-rs",
  "score": 8.7,
  "assessment": "Source-review-only. Nothing was compiled or run. I found no compile, type, feature, redaction, acceptance, budget, dry-run or ownership defect in the scoped implementation. I verified both iteration-3 low findings are fixed.\n\n(1) The multipart metadata walk now maps errors through `.map_err(|error| error.at_diagnostic_field(key))` (validation.rs:306-309). The synthetic regression is at diagnostics.rs:337-354. I traced s004771 in the frozen graph: a ZodLazy leading to a strict ZodObject. `file` is in `binaries` and is skipped. `model` (s004776) is a union of ZodString and the literal \"whisper-1\", and `false` fails both. The union's committing walk attaches the single diagnostic, so the expected path is `[Field(\"model\")]` with stage `RequestValidation` and `NotSent`. The other optional multipart properties accept absence. `BinaryPart` is an alias of `BinaryFile`, whose `new` returns `Result` (support.rs:319), so the test's `.unwrap()` type-checks. The `bytes` crate is a direct dependency, and the test module is gated on `gateway`, which implies `models`.\n(2) The union-test comment at diagnostics.rs:216 now correctly says numeric literals 0 and 1, matching s006478 and s006479 in schema-evidence.json.\n\nThe committing-walk invariant holds. `walk` wraps `walk_inner`. It attaches one diagnostic, only when collection is enabled, the allowance is non-zero, the error kind is `Validation`, and no diagnostic is already present. Path segments are prepended on unwind only when a diagnostic exists, so Limit errors and plain errors are untouched. Every `walk` call site I grepped (pipeline 713-714, array 745, record 761/766, discriminated-union selected 869, intersection 872-873, object, catchall, multipart, array and optional entry points) propagates its error. Every recovering call site (union 806, discriminated-union optional-tag selection 839, `parse_one_of` 220) uses `probe`, which disables collection and restores it, so the final-issue allowance is never consumed. The probe test at diagnostics.rs:209-246 checks this: `diagnostics_left` stays 1 across 64 failing probes and a successful probe, and drops to 0 only on a committing walk. Acceptance logic in `walk_inner` is unchanged apart from the `object` signature gaining `schema`. The work and copy budgets are unchanged. `diagnostic()` does no second validation pass, reads only node kinds from the trusted graph, and uses a bounded loop of 64 wrapper hops.\n\nRedaction: `Error` Debug and Display (error.rs:296-319) never print `ErrorDetails.diagnostic`. `ValidationDiagnostic` Debug is the fixed string `ValidationDiagnostic([REDACTED])`. Field names come only from schema `properties` keys, dynamic keys become `MapMember`, and path length is capped at 64 segments and field names at 128 bytes. `Error` remains `Arc`-backed, so `size_of::<Error>() <= 128` is unaffected.\n\nEngine trace: the JSON-decode failure gets stage `ResponseJson` (no field issue). `contract_response_failure` (engine.rs:1361-1372) builds a fresh `Error` of kind Limit or Decode. It copies only the diagnostic and forces stage `ResponseValidation`. Status, operation, outcome and failure kind from the validator error are discarded, which the unit test at engine/tests.rs:2641-2661 checks. `from_value` failure gets stage `ResponseModel`. `BufferedResponse::annotate` (engine.rs:207-214) then applies status, request id and `RemoteOutcome::Unknown` through in-place setters that do not touch `details`, so the diagnostic survives. In `send_contract_one_of` the operation name is added after `annotate`; in `decode_contract` it is applied by the caller. `error_type()` mapping is unchanged, because Decode still maps to ResponseValidation and a 2xx Limit still maps to ResponseValidation. I traced the three decode-stage cases in the initial engine test: raw text gives ResponseJson, `[]` against the PolicyLatency object gives ResponseValidation, and `{}` into `bool` gives ResponseModel. The limit test (`max_work: 1`) gives a Limit with a stage-only diagnostic and no path or reason, because `walk` attaches only for `Validation`-kind errors and `contract_response_failure` then adds the stage. `Client::builder().validation_limits` and `ValidationLimits.max_work` were exercised by the previous review.\n\n`models/support.rs` keeps the `Validation` kind and only adds stages. The unchanged generated `GatewayDeploymentUpdateRequest::parse` (generated-parser-evidence.md lines 49599-49601) delegates to `support::parse`, so it carries the diagnostic, and the typed-parser test at diagnostics.rs:191-207 is consistent. Feature gating: `contract_response_failure` is gated on the same feature list as `normalize_contract` and `decode_contract`. `send_contract_one_of` is gated on `gateway`, which is covered by that list. Test modules are gated on `gateway` or `management`, and `management` implies `models`. The workspace denies only `unsafe_code`, so a possible dead-code warning in a no-`models` build would not be an error.\n\nOne small residual gap remains, listed below. Native compilation and tests are still required.",
  "findings": [
    {
      "severity": "low",
      "title": "Multipart unknown-field and catchall failures carry no diagnostic, unlike the ordinary object path",
      "path": "crates/scm-sdk/src/validation.rs",
      "line": 330,
      "evidence": "In `parse_multipart_with_limits`, the strict unknown-field branch returns a bare `invalid()` (line 330). The non-never catchall walk at lines 324-326 propagates with no `MapMember` prefix. By contrast, `object()` attaches an `UnexpectedField` diagnostic identifying the containing schema (validation.rs:1010-1022) and prefixes `MapMember` for catchall failures (1005-1006). docs/ERRORS.md says 'unexpected fields identify their known containing object' without carving out multipart. Frozen multipart roots are strict with a ZodNever catchall (s004772 in schema-evidence.json), so this applies to a stray metadata key passed to a multipart request.",
      "impact": "A multipart request with an unexpected metadata key yields a `Validation` error with `diagnostic()` returning `None`. Kind, `NotSent` outcome and acceptance are unchanged, so this is a coverage inconsistency rather than a leak or regression. The new multipart field-name fix covers only known properties.",
      "recommendation": "Either document that multipart unknown-field failures have no diagnostic, or add one in a later change."
    }
  ],
  "verification": {
    "executed": [
      "Read scm-sdk-rs-scope.md in full",
      "Read the full scm-sdk-rs-diff.patch (engine.rs, engine/tests.rs, error.rs, models/support.rs, validation.rs, validation/tests.rs, docs/ERRORS.md, docs/VALIDATION.md)",
      "Read schema-evidence.json in full, including the roots, s006508/s006509, s006470 and s006477 (literal union of 0 and 1), s006300, s000637, s009458 and the multipart nodes s004771/s004772 and s004774-s004796",
      "Read generated-parser-evidence.md: GatewayDeploymentUpdateRequest::parse delegating to support::parse, and the feature declarations",
      "Read the full current error/diagnostic.rs, including its two unit tests",
      "Read the full validation/tests/diagnostics.rs, including the multipart regression, the truncation test, the probe and allowance test, and the corrected union comment",
      "Read the scm-sdk-rs-previous-review.json to verify the two iteration-3 low findings",
      "Read validation.rs: parse_one_of_with_limits, parse_multipart_with_limits, parse_array_with_limits, parse_optional_with_limits, Context::new, probe, tick, walk, diagnostic, walk_inner (wrappers, pipeline, array, record, union, discriminated union, intersection, enum, literal, string, number, boolean, null, effects), object() including the strict unknown-field branch, the BinaryPart alias and boundary()",
      "Grepped every `self.walk(`, `.probe(` and `fn object` call site in validation.rs, and every use of with_diagnostic_stage and contract_response_failure across src",
      "Read error.rs: Error, ErrorDetails, the new diagnostic accessors and builders, details_mut, with_status, with_outcome, with_metadata, Debug, Display and its test module",
      "Read engine.rs: BufferedResponse::annotate, contract_response_failure and normalize_contract, plus the decode paths in send_contract_one_of and decode_contract as shown in the diff and grep context",
      "Read the scoped engine/tests.rs additions via the diff: the decode-stage test, the limit-metadata test, the field-path test and the remap unit test",
      "Checked the Cargo.toml feature declarations and lints, bytes and serde_json dependencies, and support.rs BinaryFile::new"
    ],
    "not_executed": [
      "No cargo build, check, clippy, fmt or test runs",
      "No network, services, real credentials or configuration stores",
      "No native acceptance or release gates",
      "AI-Red-Teaming-bulk-scan.csv and brief/ were excluded as instructed"
    ],
    "limitations": [
      "Compile, type and runtime conclusions come from reading and hand-tracing only; rustc and clippy have not confirmed them",
      "I did not read the unchanged gateway call sites that wire multipart requests, or the non-scoped parts of engine.rs beyond the decode and annotate paths",
      "The frozen graph was read only through the supplied schema-evidence excerpt",
      "No feature-subset build was performed, so a dead-code warning for `with_diagnostic_stage` without `models` is unverified; it would be a warning only"
    ]
  },
  "deferred_work": [
    "Native build, test, clippy and feature-matrix acceptance",
    "SDK getter adoption in the CLI, which stays on scm-sdk 0.2.4",
    "Optional multipart unknown-field and catchall diagnostics"
  ],
  "verdict": "Source-review-only score of 8.7/10. No critical, high or medium defect found; one low coverage inconsistency in multipart unknown-field diagnostics. Both iteration-3 lows are verified fixed with regression coverage. This is not a release or acceptance decision: nothing was compiled or tested, and native validation is still required."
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
    "crates/scm-sdk/src/validation.rs": "85fd4cc73ffd75f01acd52d8cdcc1f077cbc696ae6bc21ce4505dd46b513deda",
    "crates/scm-sdk/src/validation/tests.rs": "e612dc52501cb527896a143eaaa3c7ca20925767ae2669afa7525cd69e30fb37",
    "crates/scm-sdk/src/validation/tests/diagnostics.rs": "d02417af37d75e8e5757112034d501667e34191cec1f8c7492d3c4f38583f382",
    "docs/ERRORS.md": "e14c9ed42abe45427919f24827f8d76a1efd62bd2b3551b01f4ee00ade2f8d16",
    "docs/VALIDATION.md": "b4341c821983fabf01fa7584bd40335cfdd1c740f3776dfa5733a3f3a514cea1"
  }
}
```
