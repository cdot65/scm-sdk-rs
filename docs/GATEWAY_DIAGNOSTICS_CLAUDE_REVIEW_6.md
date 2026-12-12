# Claude Code review, iteration 6

Score: **8/10**. Historical snapshot with supplied native evidence.

Actual model: `claude-sonnet-5-5`; reviewer used read-only tools.
Native execution was performed by the implementer and reviewed as recorded evidence.
All scoped hashes were verified unchanged after review.

## Structured result

```json
{
  "repository": "scm-sdk-rs",
  "score": 8,
  "assessment": "I found no correctness, compile or redaction defects in the scoped source. The diagnostics are bounded, value-free and annotation-only: the interpreter's accept/reject outcomes and primary error kinds are unchanged. I checked each call site: every `walk` caller that propagates failures commits a diagnostic, and every recovering caller (top-level `parse_one_of`, ZodUnion, and the optional-tag discriminated-union loop) uses `probe`, so discarded branches neither build metadata nor consume the single allowance. The engine copies only the value-free diagnostic into a fresh error and discards the validator's other metadata. `BufferedResponse::annotate` then attaches status, request id and `RemoteOutcome::Unknown`. Both engine callers use the same helper. All features that gate the engine paths (`scan`, `management`, `gateway`, `dlp`, `iam`, `model-security`, `red-team`, `agentguard`) imply `models`, so `with_diagnostic_stage` (gated on `models` or test) is available wherever it is called. The native log shows 214 passed, a clean Clippy run with `-D warnings`, and a clean no-default check on Rust 1.99.0 macOS ARM64. The recorded source hashes match the manifest. Two residual items are low severity: one about stack headroom, one about the documentation. I am reviewing supplied execution evidence, not running anything; this is not release acceptance.",
  "findings": [
    {
      "severity": "low",
      "title": "Stack headroom at the default 64-level depth is not qualified, and the new `walk` wrapper adds frames",
      "path": "crates/scm-sdk/src/validation/tests/diagnostics.rs",
      "line": 278,
      "evidence": "The 70-level synthetic fixture exhausted the default test-thread stack and now runs on an explicit 8 MiB worker (diagnostics.rs:278). Production `ValidationLimits::default().max_depth` is 64 (validation.rs:92), so real bounded input can recurse nearly as deeply. This change adds a `walk` wrapper with a `map_err` closure around `walk_inner` at each level (validation.rs:~561). Error carries `Option<ValidationDiagnostic>` only behind `details`. The evidence does not say whether the pre-change code also overflowed on that fixture, and no test runs a 64-deep real-contract input on a default-size thread.",
      "impact": "A possible but unmeasured increase in native stack use per JSON level. The native checks are deliberately silent on default-worker stack qualification, so it is unknown whether the default depth limit leaves headroom on small thread stacks. This is not a demonstrated defect.",
      "recommendation": "Run the same 64-deep fixture on the unmodified base and on this change in a default-stack thread, and record the result. If the new wrapper contributes materially, consider moving the diagnostic attach into `walk_inner`'s caller loop or marking the wrapper to limit frame growth."
    },
    {
      "severity": "low",
      "title": "Docs state per-context diagnostic bounds more strongly than the code and tests verify",
      "path": "docs/ERRORS.md",
      "line": 807,
      "evidence": "ERRORS.md says each context has a fixed allowance of one diagnostic, up to 64 wrapper lookups and 64 path segments of at most 128 bytes. The code matches: `diagnostics_left: 1`, a `0..64` loop in `diagnostic()`, and a 64-segment/128-byte cap in `prepend`. However, the 128-byte cap is tested only on the container (`diagnostic.rs` test `path_storage_and_field_copying_are_bounded`), not through a real walk with an overlong trusted field name. The truncation walk test covers only the 64-segment path.",
      "impact": "Documentation-level only. The behavior is simple and reviewable, but the claim that overlong trusted names become `MapMember` has no end-to-end test.",
      "recommendation": "Optionally add a synthetic-graph test with a 129-byte trusted property name through `Context::walk`. Otherwise leave as is."
    }
  ],
  "verification": {
    "executed": [
      "Provided native results, inspected via their recorded logs and evidence.json (executed by the implementer, not by me): `cargo test --locked --offline -p scm-sdk --no-default-features --features reqwest-transport,scan,management,red-team,dlp,model-security,gateway,agentguard --lib -- --test-threads=1` reported `214 passed; 0 failed`, with the two diagnostic-container tests listed as ok.",
      "Provided native results (same caveat): the matching Clippy run with `-D warnings` and `cargo check --locked --offline -p scm-sdk --no-default-features` both exited 0. The no-default log shows only the `scm-sdk` check and Finished, with no warnings.",
      "Source hashes: the `tested_source_sha256` entries for engine.rs, engine/tests.rs, error.rs, error/diagnostic.rs, models/support.rs, validation.rs, validation/tests.rs and validation/tests/diagnostics.rs in evidence.json match the manifest's scm-sdk-rs entries by visual inspection. The log hashes in evidence.json (8ce7eb70\u2026, 10335eab\u2026, e18865601\u2026) also match the manifest. I did not recompute any hash.",
      "Source I read: error/diagnostic.rs and validation/tests/diagnostics.rs in full; the full tracked diff (engine, engine tests, error.rs, support.rs, validation.rs, validation tests, ERRORS.md, VALIDATION.md); validation.rs `walk_inner` (lines 642\u2013909), the `walk`/`probe` call sites and the Cargo feature graph; engine.rs `BufferedResponse::annotate`. Docs and evidence files read: the scope file, GATEWAY_DIAGNOSTICS_NATIVE_CHECKS.md, evidence.json, manifest.json.",
      "Not read in full: the schema-evidence.json and generated-parser-evidence.md excerpts. I did not use them to support any finding, so frozen-node and generated-parser claims here rest only on the source files and test logs above."
    ],
    "not_executed": [
      "I executed nothing myself: no builds, tests, Clippy or services.",
      "MSRV 1.89 and non-macOS/ARM64 platforms.",
      "Live-service contract, fleet, package/release and SDK-to-CLI integration acceptance, all explicitly deferred.",
      "Default-stack (2 MiB) qualification of the 64-level depth limit."
    ],
    "limitations": [
      "The test run used `--test-threads=1` with only the feature profile above. Other single-feature combinations (for example `iam` alone) were not run. I inferred from Cargo.toml that each implies `models`, so the stage-remap helpers compile.",
      "The local schema fixtures establish local behavior only, not service vocabulary or replacement semantics.",
      "The second engine caller (~line 712) does not call `BufferedResponse::annotate`. That is unchanged from before this diff, so I did not treat it as a finding.",
      "I checked source hashes by inspection only."
    ]
  },
  "deferred_work": [
    "MSRV 1.89 and cross-platform runs.",
    "Default-stack/64-level qualification and a base-versus-change stack comparison.",
    "CLI adoption of the `Error::diagnostic()` getters.",
    "Live-service and fleet validation, release and package gates."
  ],
  "verdict": "No blocking source defects in this scoped change. The runtime fixes from native execution (explicit-stack fixture, `cfg(models or test)` helpers) are sound and the evidence is internally consistent. Two low-severity items remain. This is a scoped code review and not live, MSRV, package or release acceptance."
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
    "crates/scm-sdk/src/error.rs": "feddf421ca75db79f41899d915060975d098b2ee4d2f5e8294d146940e87491e",
    "crates/scm-sdk/src/error/diagnostic.rs": "fc3bbfa108818682ff5a1fd90be86899765d049a94d9d9587bc10254174cd95b",
    "crates/scm-sdk/src/models/support.rs": "c57d415f1220298bcaffe19a4b973fc98f68e8f870edaa22b5c4f14e62f84227",
    "crates/scm-sdk/src/validation.rs": "af0a14a0fe45b99d7373c88c9fbf20e642c2a0a055e55bc2054c60e6b98d87a6",
    "crates/scm-sdk/src/validation/tests.rs": "e612dc52501cb527896a143eaaa3c7ca20925767ae2669afa7525cd69e30fb37",
    "crates/scm-sdk/src/validation/tests/diagnostics.rs": "fb38a566bd70f5b1817bf702f189715dd54fef5710818b91740a2f72fdf0911e",
    "docs/ERRORS.md": "e14c9ed42abe45427919f24827f8d76a1efd62bd2b3551b01f4ee00ade2f8d16",
    "docs/VALIDATION.md": "b4341c821983fabf01fa7584bd40335cfdd1c740f3776dfa5733a3f3a514cea1",
    "docs/GATEWAY_DIAGNOSTICS_NATIVE_CHECKS.md": "228e24351d83fe4f3014728f6e825be013db2f385886c2a5498e7962166a9cea",
    "docs/gateway-diagnostics-native-checks/evidence.json": "eccc590688a556417eda24e7f62c7fe86562dea44fae17e2c288bd6eafb8205e",
    "docs/gateway-diagnostics-native-checks/sdk-no-default-final.log": "e18865601c55a77f237409462fa9a52198405a46cb4f208edceb916093ff5cf2",
    "docs/gateway-diagnostics-native-checks/sdk-lib.log": "8ce7eb70b56107243c03f6c871ebc100315e86578efc16c5006e7be45c9bd810",
    "docs/gateway-diagnostics-native-checks/sdk-clippy.log": "10335eab318b46320cb340046d6e3be7071f06255e0402238cc2a23004886521"
  }
}
```
