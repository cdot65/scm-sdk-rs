# Claude Code scoped review: scm-sdk-rs

Score: **7/10**. Source review only; no compilation or native tests were run.

Reviewer: Claude Code, model `claude-sonnet-5-5`. Independent session; read-only Read/Grep/Glob tools, no project commands, edits, external MCPs or subagents. Completed 2026-11-13T10:11:32.109405+00:00.

Reviewed base HEAD: `c81b263c3214d4f5bd26099ffd6e318c2bcda346` plus the scoped working-tree changes below. All scoped SHA-256 values were verified unchanged after review. This report is a new artifact and was not part of the reviewed implementation.

## Claude assessment

Source-review score only. Nothing was compiled, executed or tested. The SDK diagnostics are a sound, additive design. Diagnostics are attached in the existing `walk` wrapper, so the schema walk stays single-pass and acceptance logic is untouched. Kinds and schema-owned field names are carried, never scalar values or input keys. `Debug` is redacted. The engine remaps response errors while keeping the status, request id and operation (assigned by `response.annotate`) and the `RemoteOutcome::Unknown` outcome. I found no definite compile error, redaction leak, or acceptance or normalization change. `with_diagnostic` is only called on the `unexpected field` branch, which already returned `Err(invalid())`. Union and discriminated-union failures build a fresh `invalid()` at the union level, so discarded branch paths do not leak. The score is held back by three things:
- Diagnostic construction is not charged to the validator's work budget.
- Path truncation drops the root end of the path.
- Regression coverage is thinner than the plan's G1.3 list (no `parse_array` index, control-character, size-bound, record-key or typed-client coverage), and several test expectations depend on schema node kinds I could not verify.
The untested expectations are a verification gap, not a confirmed defect.

## Findings

### 1. MEDIUM: Diagnostic construction on discarded failures is outside the validator work budget

Location: `crates/scm-sdk/src/validation.rs:535`.

The `walk` wrapper calls `self.diagnostic(schema, input)` for every Validation error that lacks a diagnostic. `ZodUnion` (line 784-790) and the optional-variant loop of `ZodDiscriminatedUnion` (line 817-824) discard failing alternatives with `Err(_) => {}`. Each discarded failure still allocates a `String` for the schema id and an `Arc` of error details, and walks up to 64 graph nodes. None of this calls `tick` or is charged to `max_work`. `Mode::diagnostic_stage` and `diagnostic()` are not accounted for in `ValidationLimits`.

Impact: Unions with many alternatives, or wide arrays of failing union elements, pay a constant-factor CPU and allocation overhead on failures that are then thrown away. It is linear in walk count, not unbounded, but it conflicts with the plan's requirement that diagnostic work stay within established limits. No test measures it. The only limit test checks that a `Limit` error is not reclassified.

Recommendation: Build the diagnostic lazily or only at the outermost failure, or skip it inside alternative probing. Alternatively, document the bound and add a test over a large union or array of failures.

### 2. LOW: Response-validation Limit errors are now the original error, not a fresh `Error::new(Limit)`

Location: `crates/scm-sdk/src/engine.rs:649`.

Both `send_contract` and the second decode path now use `error.with_kind(kind).with_diagnostic_stage(ResponseValidation)` instead of `Error::new(kind)`. For `Limit` errors the original validator error, including any details it carries, is now kept. It also gains a stage-only diagnostic. The Limit path is not covered by any engine test, and the validator test asserts only that a `Limit` error has no diagnostic before the engine remaps it.

Impact: This is a small behavior change on resource-limit responses. The kind is preserved, but the metadata and diagnostic presence differ from before. It is not proven harmful, and it is undocumented beyond the 'may have no field diagnostic' note.

Recommendation: Add an engine test for an oversized or over-limit response asserting kind, outcome, metadata and diagnostic presence. State the intended behavior in docs/ERRORS.md.

### 3. LOW: Path truncation keeps the innermost 64 segments and drops the root side

Location: `crates/scm-sdk/src/error/diagnostic.rs:174`.

`prepend` returns early when `path.len() == 64`, setting `truncated`. Because paths are built leaf-to-root, the retained path is the leaf-side suffix. A consumer that renders it as an absolute path would show a misleading root. The unit test (line 214-218) checks only the length and the flag. `prepend_field` also marks `truncated` and substitutes `MapMember` for schema names over 128 bytes, which is unlikely in practice.

Impact: The path is misleading only for extremely deep schemas, and `truncated()` signals it. A consumer that ignores the flag could render a wrong path.

Recommendation: Document that a truncated path is a suffix. Alternatively, represent the dropped prefix with an explicit marker segment.

### 4. LOW: Regression coverage is narrower than the plan's G1.3 list

Location: `crates/scm-sdk/src/validation/tests/diagnostics.rs:148`.

The tests cover a wrong boolean, missing, null and wrong type, an unknown field, array index, record key, response stage, the work limit, a union and refinement, and the typed parser. These are missing:
- `parse_array`/`parse_array_with_limits` index paths (changed in validation.rs:371-378).
- Control characters.
- Depth and size bounds.
- A response-mode field path through the typed client.
- `ZodRecord` key-validation failures, versus value failures.
- The `Mode::Response` unknown-field passthrough staying accepted.
- Preflight (`ensure_supported`) failures in `models::support::parse`.
- Truncation exercised through a real walk.

Impact: A change that regressed these paths would not be caught. Several tests assert exact `reason` and `expected` values, for example `Constraint` at line 174 and `expected == String` at line 67. Those values depend on schema node kinds and the fallback in `Context::diagnostic`, which I could not confirm. The graph is a single minified JSON line that tooling would not display.

Recommendation: Execute these tests. Add the missing seams from the plan, and add a corpus check that accepted and rejected outcomes are unchanged.

## Verification and limitations

Reviewed:

- Read the scope manifest, the diffs and the new files.

- Read the surrounding `validation.rs` union and object code and searched for schema usages.


Not executed:

- cargo build, check, clippy or test, including no-default-features and feature matrices.

- The new tests: `validation::tests::diagnostics`, `error::diagnostic::tests`, and the engine decode-stage test.

- The existing acceptance, normalization and limit corpus.

- MSRV (1.89.0) validation.

- Any live endpoint.

- No code or test was run and nothing was edited.


Limitations:

- The submitted evidence says only rustfmt and `git diff --check` were run. Type correctness, borrowing, and the `object()` parameter shadowing (the new `schema` parameter is shadowed inside the first loop, and the later use at line 991 relies on that shadow having ended) are judged by reading only.

- The test expectations were not checked against `schema_graph.json`. For example, I did not confirm that `is_dataservice_hosted` yields `Constraint`, that `type` has an expected String kind, or that `PolicyLatencySchema` rejects `[]` and accepts `{}`.

- I did not verify how `Error::details_mut` and `Clone` interact (Arc `make_mut` semantics).

- No assertion about the CLI adoption of the SDK getter: the CLI is still locked to scm-sdk 0.2.4.


## Deferred work

- G3.1: the CLI and runtime-core adopt the SDK diagnostic getter, which needs an immutable SDK candidate. The CLI stays pinned to scm-sdk 0.2.4.

- Final dependency adoption across the four CLI consumers, and publication of an SDK version.

- G3.3 and G3.4 contract corrections, which depend on G0.3 evidence.

- A static allowed-field hint (optional in the plan).

- Native execution of the SDK tests and the feature-impact review.


## Claude verdict

This is a source-review score of 7/10, not an acceptance result. The design and implementation look coherent and safe. There are no confirmed correctness, redaction or acceptance regressions in the scoped SDK changes. Unexecuted compilation, unexecuted tests and the unbudgeted diagnostic cost are the main risks. Run the SDK tests and the existing corpus before relying on this work.

## Scope binding

| Path | SHA-256 |
| --- | --- |
| `crates/scm-sdk/src/engine.rs` | `682eb4656e3affd104c3e7dd3227952dddd7040bba93e673e44119945484b6f6` |
| `crates/scm-sdk/src/engine/tests.rs` | `93cba0c94e25276ab48f2bd70d5a8b64a0892aa8cea5f3e31e98c4d2e631d2a1` |
| `crates/scm-sdk/src/error.rs` | `5848076cfba6787e42bfa132d271be7e0d77b9743b751b9f2ab4557cb174dd26` |
| `crates/scm-sdk/src/error/diagnostic.rs` | `1725c67958e04ee1354f2d7ff43b9d0bb4bb4b54dcef3508139278ff3121df18` |
| `crates/scm-sdk/src/models/support.rs` | `c57d415f1220298bcaffe19a4b973fc98f68e8f870edaa22b5c4f14e62f84227` |
| `crates/scm-sdk/src/validation.rs` | `244dffdf780505fdc306d418417c5223a86cff0fd6fbfd2e175487403a5c4d2a` |
| `crates/scm-sdk/src/validation/tests.rs` | `f72060623636ceb99ba1df475af55cac8cf5ea043f6a88f6aead78a9b13d4817` |
| `crates/scm-sdk/src/validation/tests/diagnostics.rs` | `5f43da4078a6be28295f10128ee49365f95fcd450def213a84c608253e08a5a5` |
| `docs/ERRORS.md` | `1f9a8ca8a600c8c9c814f1df2476321a4ded831e0e431ade7c83b9a77dc8ba66` |
| `docs/VALIDATION.md` | `b4341c821983fabf01fa7584bd40335cfdd1c740f3776dfa5733a3f3a514cea1` |

## Original structured assessment

```json

{
  "repository": "scm-sdk-rs",
  "score": 7,
  "assessment": "Source-review score only. Nothing was compiled, executed or tested. The SDK diagnostics are a sound, additive design. Diagnostics are attached in the existing `walk` wrapper, so the schema walk stays single-pass and acceptance logic is untouched. Kinds and schema-owned field names are carried, never scalar values or input keys. `Debug` is redacted. The engine remaps response errors while keeping the status, request id and operation (assigned by `response.annotate`) and the `RemoteOutcome::Unknown` outcome. I found no definite compile error, redaction leak, or acceptance or normalization change. `with_diagnostic` is only called on the `unexpected field` branch, which already returned `Err(invalid())`. Union and discriminated-union failures build a fresh `invalid()` at the union level, so discarded branch paths do not leak. The score is held back by three things:\n- Diagnostic construction is not charged to the validator's work budget.\n- Path truncation drops the root end of the path.\n- Regression coverage is thinner than the plan's G1.3 list (no `parse_array` index, control-character, size-bound, record-key or typed-client coverage), and several test expectations depend on schema node kinds I could not verify.\nThe untested expectations are a verification gap, not a confirmed defect.",
  "findings": [
    {
      "severity": "medium",
      "title": "Diagnostic construction on discarded failures is outside the validator work budget",
      "path": "crates/scm-sdk/src/validation.rs",
      "line": 535,
      "evidence": "The `walk` wrapper calls `self.diagnostic(schema, input)` for every Validation error that lacks a diagnostic. `ZodUnion` (line 784-790) and the optional-variant loop of `ZodDiscriminatedUnion` (line 817-824) discard failing alternatives with `Err(_) => {}`. Each discarded failure still allocates a `String` for the schema id and an `Arc` of error details, and walks up to 64 graph nodes. None of this calls `tick` or is charged to `max_work`. `Mode::diagnostic_stage` and `diagnostic()` are not accounted for in `ValidationLimits`.",
      "impact": "Unions with many alternatives, or wide arrays of failing union elements, pay a constant-factor CPU and allocation overhead on failures that are then thrown away. It is linear in walk count, not unbounded, but it conflicts with the plan's requirement that diagnostic work stay within established limits. No test measures it. The only limit test checks that a `Limit` error is not reclassified.",
      "recommendation": "Build the diagnostic lazily or only at the outermost failure, or skip it inside alternative probing. Alternatively, document the bound and add a test over a large union or array of failures."
    },
    {
      "severity": "low",
      "title": "Response-validation Limit errors are now the original error, not a fresh `Error::new(Limit)`",
      "path": "crates/scm-sdk/src/engine.rs",
      "line": 649,
      "evidence": "Both `send_contract` and the second decode path now use `error.with_kind(kind).with_diagnostic_stage(ResponseValidation)` instead of `Error::new(kind)`. For `Limit` errors the original validator error, including any details it carries, is now kept. It also gains a stage-only diagnostic. The Limit path is not covered by any engine test, and the validator test asserts only that a `Limit` error has no diagnostic before the engine remaps it.",
      "impact": "This is a small behavior change on resource-limit responses. The kind is preserved, but the metadata and diagnostic presence differ from before. It is not proven harmful, and it is undocumented beyond the 'may have no field diagnostic' note.",
      "recommendation": "Add an engine test for an oversized or over-limit response asserting kind, outcome, metadata and diagnostic presence. State the intended behavior in docs/ERRORS.md."
    },
    {
      "severity": "low",
      "title": "Path truncation keeps the innermost 64 segments and drops the root side",
      "path": "crates/scm-sdk/src/error/diagnostic.rs",
      "line": 174,
      "evidence": "`prepend` returns early when `path.len() == 64`, setting `truncated`. Because paths are built leaf-to-root, the retained path is the leaf-side suffix. A consumer that renders it as an absolute path would show a misleading root. The unit test (line 214-218) checks only the length and the flag. `prepend_field` also marks `truncated` and substitutes `MapMember` for schema names over 128 bytes, which is unlikely in practice.",
      "impact": "The path is misleading only for extremely deep schemas, and `truncated()` signals it. A consumer that ignores the flag could render a wrong path.",
      "recommendation": "Document that a truncated path is a suffix. Alternatively, represent the dropped prefix with an explicit marker segment."
    },
    {
      "severity": "low",
      "title": "Regression coverage is narrower than the plan's G1.3 list",
      "path": "crates/scm-sdk/src/validation/tests/diagnostics.rs",
      "line": 148,
      "evidence": "The tests cover a wrong boolean, missing, null and wrong type, an unknown field, array index, record key, response stage, the work limit, a union and refinement, and the typed parser. These are missing:\n- `parse_array`/`parse_array_with_limits` index paths (changed in validation.rs:371-378).\n- Control characters.\n- Depth and size bounds.\n- A response-mode field path through the typed client.\n- `ZodRecord` key-validation failures, versus value failures.\n- The `Mode::Response` unknown-field passthrough staying accepted.\n- Preflight (`ensure_supported`) failures in `models::support::parse`.\n- Truncation exercised through a real walk.",
      "impact": "A change that regressed these paths would not be caught. Several tests assert exact `reason` and `expected` values, for example `Constraint` at line 174 and `expected == String` at line 67. Those values depend on schema node kinds and the fallback in `Context::diagnostic`, which I could not confirm. The graph is a single minified JSON line that tooling would not display.",
      "recommendation": "Execute these tests. Add the missing seams from the plan, and add a corpus check that accepted and rejected outcomes are unchanged."
    }
  ],
  "verification": {
    "executed": [
      "Read the scope manifest, the diffs and the new files.",
      "Read the surrounding `validation.rs` union and object code and searched for schema usages."
    ],
    "not_executed": [
      "cargo build, check, clippy or test, including no-default-features and feature matrices.",
      "The new tests: `validation::tests::diagnostics`, `error::diagnostic::tests`, and the engine decode-stage test.",
      "The existing acceptance, normalization and limit corpus.",
      "MSRV (1.89.0) validation.",
      "Any live endpoint.",
      "No code or test was run and nothing was edited."
    ],
    "limitations": [
      "The submitted evidence says only rustfmt and `git diff --check` were run. Type correctness, borrowing, and the `object()` parameter shadowing (the new `schema` parameter is shadowed inside the first loop, and the later use at line 991 relies on that shadow having ended) are judged by reading only.",
      "The test expectations were not checked against `schema_graph.json`. For example, I did not confirm that `is_dataservice_hosted` yields `Constraint`, that `type` has an expected String kind, or that `PolicyLatencySchema` rejects `[]` and accepts `{}`.",
      "I did not verify how `Error::details_mut` and `Clone` interact (Arc `make_mut` semantics).",
      "No assertion about the CLI adoption of the SDK getter: the CLI is still locked to scm-sdk 0.2.4."
    ]
  },
  "deferred_work": [
    "G3.1: the CLI and runtime-core adopt the SDK diagnostic getter, which needs an immutable SDK candidate. The CLI stays pinned to scm-sdk 0.2.4.",
    "Final dependency adoption across the four CLI consumers, and publication of an SDK version.",
    "G3.3 and G3.4 contract corrections, which depend on G0.3 evidence.",
    "A static allowed-field hint (optional in the plan).",
    "Native execution of the SDK tests and the feature-impact review."
  ],
  "verdict": "This is a source-review score of 7/10, not an acceptance result. The design and implementation look coherent and safe. There are no confirmed correctness, redaction or acceptance regressions in the scoped SDK changes. Unexecuted compilation, unexecuted tests and the unbudgeted diagnostic cost are the main risks. Run the SDK tests and the existing corpus before relying on this work."
}

```
