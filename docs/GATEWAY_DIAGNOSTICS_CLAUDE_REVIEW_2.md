# Claude Code source review, iteration 2

Score: **7.5/10**. Historical snapshot; later changes require another review.

Actual Claude Code model: `claude-sonnet-5-5`. Read/Grep/Glob only;
no edit, build, test, service, credential or MCP access was permitted.
All scoped hashes were verified unchanged after review. This review is partial
where Claude explicitly reports unread evidence; it is not native acceptance.

## Structured result

```json
{
  "repository": "scm-sdk-rs",
  "score": 7.5,
  "assessment": "Source-review score only. Nothing was compiled, executed or tested, so this is not native validation. The iteration-1 findings are substantively resolved. (1) Discarded union and ordered-alternative failures now go through `Context::probe`, which sets `diagnostics_enabled=false`. The metadata cost, and the single final diagnostic allowance, are no longer spent on speculative branches (validation.rs:505-516, 800, 833, 220). The allowance is a fixed 1 per context, not a charge against the acceptance work budget. (2) Truncation now keeps the root prefix: `prepend` pops the leaf-side tail (diagnostic.rs:174-179), and a real-walk test covers it. (3) Coverage was extended to `parse_array` indices, control characters, depth and size limits, `Limit` metadata through the engine, and a typed parser. I found no definite compile error, borrow problem or redaction leak. Diagnostics hold only trusted schema ids, schema-owned field names (capped at 128 bytes), indices and JSON kinds. `Debug` is redacted at both the diagnostic and the error level. Acceptance logic is untouched: the diagnostic is attached in a wrapper around `walk_inner`, and the two `with_diagnostic` calls are on branches that already return `Err`. Remote outcome, status and request id are preserved on the engine remap. `annotate` overrides the outcome to `Unknown`. `with_kind` keeps all other fields, and `Error::new` derives nothing from `kind`. Score is held back by these points. The first-failure allowance is consumed by the innermost failing `walk`. Any non-probe walk whose error is later swallowed would silently suppress the real diagnostic, and no test guards that invariant. Several test expectations depend on frozen graph node kinds that I could not read. Nothing has been compiled or run. Sizeable new public API surface (`DiagnosticStage`, `JsonKind`, `DiagnosticReason`, `DiagnosticPathSegment` and `ValidationDiagnostic`, all re-exported) ships in an SDK that also pins an MSRV of 1.89.",
  "findings": [
    {
      "severity": "low",
      "title": "Single diagnostic allowance is consumed by the innermost failing walk, so any future swallowed non-probe walk would silently lose the real diagnostic",
      "path": "crates/scm-sdk/src/validation.rs",
      "line": 546,
      "evidence": "`walk` attaches a diagnostic to the first Validation error that reaches it and decrements `diagnostics_left` from 1 to 0 (lines 546-556). Alternatives are protected only because `probe` (505-516) is used at 220, 800 and 833. The two `Err(_) => {}` arms (805, 839) are the only swallowing sites today, and both use `probe`. The remaining direct `self.walk` calls (707-708, 739, 755, 863, 866-867, 999) all propagate with `?`. The invariant that every swallowing site must use `probe` is enforced only by convention. There is no test where a non-probe branch fails and is then recovered from.",
      "impact": "No present defect. A later edit that adds a recover-from-error path using `walk` would exhaust the allowance on a discarded error. The eventual real failure would then carry no field diagnostic, with no test or compile error to flag it.",
      "recommendation": "Document the invariant at `walk`, or make `walk` always disable diagnostics when its caller intends to discard the error. Add a test with a recovered `walk` failure followed by a real failure."
    },
    {
      "severity": "low",
      "title": "Diagnostic-expectation tests depend on frozen schema node kinds that were not verified from source",
      "path": "crates/scm-sdk/src/validation/tests/diagnostics.rs",
      "line": 166,
      "evidence": "Exact `reason`, `expected` and path assertions rely on the node kind and the fallback in `Context::diagnostic` (validation.rs:541-595). Examples: `is_dataservice_hosted` yielding `Constraint` with a string received (lines 166-182); `{}` against DEPLOYMENT yielding `Constraint` with an empty path (183-188); `type` having expected `String` (35-68); the unexpected-field test at `auth_settings` (72-93); PolicyLatencySchema accepting `{}` and rejecting `[]` (engine/tests.rs:147-183). The expectations are plausible given the interpreter, but the frozen `schema_graph.json` (a single minified line) was not inspected.",
      "impact": "These tests may fail on first native run because of a wrong expectation rather than a code defect. That would be a test defect, not a validator defect. They are not evidence of correctness until executed.",
      "recommendation": "Run `validation::tests::diagnostics`, `error::diagnostic::tests` and the engine diagnostic tests under the approved feature profile. Pin expectations against graph node kinds."
    },
    {
      "severity": "low",
      "title": "Engine Limit remap now retains the original validator error rather than a fresh one; the Limit path is covered, but retained-detail behavior is only partly documented",
      "path": "crates/scm-sdk/src/engine.rs",
      "line": 649,
      "evidence": "Both decode paths use `error.with_kind(kind).with_diagnostic_stage(ResponseValidation)` where they previously used `Error::new(kind)`. For `Limit` errors this adds a stage-only diagnostic. For ordinary failures it keeps the field diagnostic. The new test `contract_limit_diagnostics_preserve_sent_response_metadata` asserts kind, stage, empty path, no reason, status, request id, operation, outcome and one transport call. docs/ERRORS.md describes the behavior. It does not state that any other detail the validator error carries (`details`, such as a `failure_kind` or message) is now retained on remapped errors.",
      "impact": "Behavior change is small and intended. A future validator error that carried a message or problem details would now surface through the remapped decode error, which could cause a leak if it were ever populated with response content. Today the validator's errors are built from `Error::new` and diagnostics only.",
      "recommendation": "State in the docs that only the diagnostic is carried across the remap, or clear other details explicitly in the engine."
    }
  ],
  "verification": {
    "executed": [
      "Read the scope file, the diffs and both new source files, plus the scoped test additions.",
      "Read surrounding validation.rs (the Context struct, `walk`/`walk_inner`, `probe`, `object`, union and discriminated-union code), error.rs (`Error`, `ErrorDetails`, `with_kind`, `details_mut`), and `Client::annotate` in engine.rs.",
      "Grepped for swallowed walk results and for the typed `parse` associated functions."
    ],
    "not_executed": [
      "cargo build, check, clippy or test, including no-default-features and feature matrices.",
      "The new tests: `validation::tests::diagnostics`, `error::diagnostic::tests` and the three engine diagnostic tests.",
      "The existing acceptance, normalization and limit corpus.",
      "MSRV 1.89.0 validation.",
      "Any live endpoint."
    ],
    "limitations": [
      "Only rustfmt and `git diff --check` were run by the submitter. Type, borrow and lifetime correctness is judged by reading only. `Context<'a>::new` and the closure capture of `&mut self` inside `walk`'s `map_err` look sound.",
      "I did not open `schema_graph.json` or schema-evidence.json, so test expectations on node kinds are unverified.",
      "I could not confirm that the typed `GatewayDeploymentUpdateRequest::parse` method (used at diagnostics.rs:193) exists. I found `pub fn parse` on other models but not on this one in the files I searched, so this is a possible compile risk for the `gateway`-feature test. It is likely generated further down in `generated.rs`.",
      "Feature-gating of `mod diagnostics` on `gateway`, and of the engine tests on `management`, was not checked against other feature combinations.",
      "The CLI repo is still locked to scm-sdk 0.2.4 and was not reviewed here."
    ]
  },
  "deferred_work": [
    "G3.1: CLI and runtime-core adoption of the SDK diagnostic getter, which needs an immutable SDK candidate. The CLI stays on scm-sdk 0.2.4.",
    "Final exact-pin dependency adoption across the CLI consumers, and SDK version publication.",
    "G3.3/G3.4 service contract corrections that depend on G0.3 evidence.",
    "Native execution of the SDK tests and the feature-impact review.",
    "Optional static allowed-field hint."
  ],
  "verdict": "Source-review score 7.5/10, not an acceptance result and not native validation. The iteration-1 findings on the discarded-branch diagnostic cost, root-side truncation and thin coverage are resolved in source. I found no confirmed compile error, redaction leak, acceptance change or metadata loss. The remaining risk is that nothing has been built or run, several test expectations rest on unverified graph node kinds, and the single-allowance design depends on an unenforced convention. Run the SDK tests and the existing corpus under the approved feature profile before relying on this work."
}
```

## Snapshot bindings

```json
{
  "repository": "/Users/cdot/development/goshawks.io/scm-sdk-rs",
  "head": "c81b263c3214d4f5bd26099ffd6e318c2bcda346",
  "files": {
    "crates/scm-sdk/src/engine.rs": "682eb4656e3affd104c3e7dd3227952dddd7040bba93e673e44119945484b6f6",
    "crates/scm-sdk/src/engine/tests.rs": "d1554345c4be63068a74217f00f3c58057ed7b3d68a60aac291f9f79881e53e7",
    "crates/scm-sdk/src/error.rs": "5848076cfba6787e42bfa132d271be7e0d77b9743b751b9f2ab4557cb174dd26",
    "crates/scm-sdk/src/error/diagnostic.rs": "d178f054bc9d9ce29cb18225a9e47149825d0eaa06e58789bed094e4e966f2a7",
    "crates/scm-sdk/src/models/support.rs": "c57d415f1220298bcaffe19a4b973fc98f68e8f870edaa22b5c4f14e62f84227",
    "crates/scm-sdk/src/validation.rs": "140dc80c1fcafadf374157681933fcb505bf59c24624a511ceb40113ac5ad7d5",
    "crates/scm-sdk/src/validation/tests.rs": "e612dc52501cb527896a143eaaa3c7ca20925767ae2669afa7525cd69e30fb37",
    "crates/scm-sdk/src/validation/tests/diagnostics.rs": "4ddebbdd7833350fbb84f2eedbf324a4507afbdde1f93fa83ee07af3ffbcf375",
    "docs/ERRORS.md": "2e5eed073052e7fae80e2c4cd901576780041806c1639b7eb6878229673015cd",
    "docs/VALIDATION.md": "b4341c821983fabf01fa7584bd40335cfdd1c740f3776dfa5733a3f3a514cea1"
  }
}
```
