# Claude Code source review, iteration 5

Score: **9.0/10**. Historical snapshot, before native execution results.

Actual model: `claude-sonnet-5-5`; read-only Read/Grep/Glob, no MCP.
The reviewer did not build or run code. Native execution began separately after
the owner supplied a tenant environment. The SDK synthetic deep-path fixture
changed afterward to use an explicit worker stack; a fresh review is required.

## Structured result

```json
{
  "repository": "/Users/cdot/development/goshawks.io/scm-sdk-rs",
  "score": 9.0,
  "assessment": "Source-review-only. Nothing was compiled or run. I found no compile, type, feature, redaction, acceptance, budget, dry-run, metadata-loss or ownership defect in the scoped implementation.\n\nIteration-4 low finding (multipart unknown-field and catchall diagnostics). This is fixed.\n- In parse_multipart_with_limits, the `schema` at the strict branch is the shadowed, lazy-resolved target. The code resolves s004771 through ZodLazy to s004772 at validation.rs:267-275. `context.unexpected_field(schema, value)` at validation.rs:331 therefore carries s004772, which is what the new test asserts.\n- The non-never catchall walk now prepends MapMember (validation.rs:323-327).\n- In object(), `unexpected_field(schema, value)` at validation.rs:1029 sits outside the property loop. The loop-local `let schema = child(property, \"schema\")` is out of scope there, so it correctly refers to the object's own schema parameter.\n- unexpected_field (validation.rs:551-564) checks `diagnostics_enabled` and `diagnostics_left != 0`, then decrements. It stores only a trusted schema id, the reason, and JsonKind::of(value). It never stores the key or any scalar content.\n- The multipart regression (diagnostics.rs:356-381) uses a control-character key. I traced it against schema-evidence.json:\n  - `model` accepts \"whisper-1\" via the s004776 union.\n  - `file` is skipped as a native binary.\n  - The remaining properties are optional and absent, so they pass.\n  - The stray key hits the strict branch because the catchall s004773 is ZodNever.\n  - Result: Validation kind, NotSent, RequestValidation stage, UnexpectedField, schema s004772, empty path, received String, with no needle in the Debug, Display or path formatting.\n\nCommitting-walk and probe invariant. This holds.\n- `walk` wraps `walk_inner` and attaches one diagnostic. It does so only when collection is enabled, the allowance is non-zero, the error kind is Validation, and no diagnostic is already present.\n- Path segments are prepended on unwind only when a diagnostic already exists. Limit errors and plain errors are untouched.\n- Every recovering caller uses `probe`: parse_one_of (220), union variants (824) and discriminated-union optional-tag selection (857). `probe` disables collection and restores it.\n- Every other `walk` caller propagates its error: pipeline (731-732), array (763), record (779/784), discriminated mapping (887), intersection (890-891), object (996/1023), multipart (307/325), array entry (369) and optional entry (400).\n- Recovered probes leave the allowance at 1, as the diagnostics.rs:209-246 test checks. s000010 is ZodAny, confirmed in schema_graph.json, so the successful probe check is valid.\n\nOther checks:\n- Truncation unwinds leaf to root. Each prepend inserts at index 0 and pops the back, so the root prefix is kept and the leaf suffix is dropped. The synthetic 70-level graph test is consistent with that, and the Registry/Graph literals match the struct definitions at validation.rs:129-142.\n- `diagnostic()` does no second validation pass, reads only node kinds, and loops at most 64 hops. Acceptance logic in walk_inner is unchanged except for the `object` signature, and the work and copy budgets are unchanged.\n- Redaction holds. Error Debug and Display never print `details.diagnostic`, and ValidationDiagnostic Debug is a fixed redacted string. Field names come only from schema properties keys. Dynamic keys become MapMember. Field names are capped at 128 bytes and paths at 64 segments. Error stays Arc-backed, so the size assertion is unaffected.\n- Engine remap. `contract_response_failure` (engine.rs:1361-1372) builds a fresh Error of kind Limit or Decode, copies only the cloned diagnostic, and forces the ResponseValidation stage. Status, operation, outcome and failure_kind are discarded, which the unit test at engine/tests.rs:2646-2661 checks. FailureKind::Network exists. `BufferedResponse::annotate` (engine.rs:207-214) then sets status, request id and RemoteOutcome::Unknown through setters that do not touch `details`, so the diagnostic survives. Both callers (648 and 725) use the helper, and the operation name is added afterward by the caller. error_type() mapping is unchanged.\n- Engine test traces. Raw text gives ResponseJson. `[]` against s009458, a ZodObject, gives ResponseValidation. `{}` into `bool` gives ResponseModel. `max_work: 1` gives a Limit with a stage-only diagnostic (no path, no reason). `{\"max-inline-latency\":false}` gives Field(\"max-inline-latency\"), because s009462 resolves to ZodNumber and rejects a bool.\n- The helper's cfg list matches normalize_contract and decode_contract. The test modules are gated on `management` or `gateway`, and both imply `models`.\n- models/support.rs keeps the Validation kind and only adds stages. The unchanged generated GatewayDeploymentUpdateRequest::parse (generated-parser-evidence.md:49599-49601) delegates to support::parse, so the typed-parser test is consistent.\n- Spot-traced the validation tests: wrong boolean, missing vs null vs wrong type on `type`, union constraint at the field, empty-object refinement failure at the root, and array Index(1) and MapMember paths all match the walk logic.\n\nNo new defect found. The score is held below 9.5 only because nothing has been compiled, clippy-checked or run, and the diagnostics machinery has many hand-traced paths.",
  "findings": [],
  "verification": {
    "executed": [
      "Read scm-sdk-rs-scope.md in full",
      "Read the full scm-sdk-rs-diff.patch (engine.rs, engine/tests.rs, error.rs, models/support.rs, validation.rs, validation/tests.rs, docs/ERRORS.md, docs/VALIDATION.md)",
      "Read schema-evidence.json in full (roots; s006508/s006509; s006470; s006477 literal union 0/1; s006300; s000637; s009458/s009462/s009463; multipart nodes s004771/s004772/s004773 and s004774-s004796)",
      "Read generated-parser-evidence.md: GatewayDeploymentUpdateRequest::parse delegating to support::parse, plus the feature declarations",
      "Read the previous review JSON for historical context",
      "Read the full current error/diagnostic.rs including its unit tests",
      "Read the full validation/tests/diagnostics.rs including the multipart field and unexpected-key regressions, the truncation test, and the probe/allowance test",
      "Read validation.rs: parse_one_of_with_limits, parse_multipart_with_limits, parse_array_with_limits, parse_optional_with_limits, Registry/Graph/sid/child/invalid, Context struct/new/probe/tick/copy_text/clone_value/check_finite_json/unexpected_field/walk/diagnostic/walk_inner (all kinds)/object, and the BinaryPart alias",
      "Grepped every walk, probe, object and unexpected_field call site in validation.rs and Context/diagnostic-state uses outside validation.rs",
      "Read error.rs in full (ErrorDetails, diagnostic accessors and builders, Debug/Display, size test)",
      "Read engine.rs BufferedResponse::annotate, contract_response_failure and normalize_contract, and grepped both remap callers",
      "Read the engine/tests.rs additions via the diff: the decode-stage test, limit metadata, field path and remap tests. Grepped imports and helpers",
      "Checked FailureKind variants in error/problem.rs and s000010 (ZodAny) in schema_graph.json"
    ],
    "not_executed": [
      "No cargo build, check, clippy, fmt or test runs",
      "No network, services, real credentials or configuration stores",
      "No native acceptance, release or feature-matrix builds",
      "AI-Red-Teaming-bulk-scan.csv and brief/ were excluded as instructed"
    ],
    "limitations": [
      "Compile, type and runtime conclusions come from reading and hand-tracing only",
      "The frozen graph was read only through the supplied excerpt plus targeted greps",
      "I did not read unchanged gateway call sites that wire multipart requests or unrelated parts of engine.rs",
      "The engine test additions were read via the diff rather than from the file"
    ]
  },
  "deferred_work": [
    "Native build, test, clippy and feature-matrix acceptance",
    "SDK getter adoption in the CLI, which stays on scm-sdk 0.2.4"
  ],
  "verdict": "Source-review-only score of 9.0/10. No findings. The iteration-4 multipart unknown-field and catchall low is verified fixed with a regression test, and the committing-walk, probe, redaction and engine-remap invariants hold. This is not a release or acceptance decision: nothing was compiled or tested, and native validation is still required."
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
    "crates/scm-sdk/src/validation.rs": "af0a14a0fe45b99d7373c88c9fbf20e642c2a0a055e55bc2054c60e6b98d87a6",
    "crates/scm-sdk/src/validation/tests.rs": "e612dc52501cb527896a143eaaa3c7ca20925767ae2669afa7525cd69e30fb37",
    "crates/scm-sdk/src/validation/tests/diagnostics.rs": "6b38d464b5605647b92d9cc8199f104e03f1317541a1eae05b16883b93e84264",
    "docs/ERRORS.md": "e14c9ed42abe45427919f24827f8d76a1efd62bd2b3551b01f4ee00ade2f8d16",
    "docs/VALIDATION.md": "b4341c821983fabf01fa7584bd40335cfdd1c740f3776dfa5733a3f3a514cea1"
  }
}
```
