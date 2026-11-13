# Claude Code review, iteration 7

Score: **8/10**. Historical snapshot.

Model: `claude-sonnet-5-5`. Read-only reviewer; supplied native results.
All scoped hashes were verified unchanged after review.

## Structured result

```json
{
  "repository": "/Users/cdot/development/goshawks.io/scm-sdk-rs",
  "score": 8,
  "assessment": "Within its declared scope (value-free, bounded validation/decode diagnostics for the contract interpreter and buffered engine), I found no correctness, redaction, dry-run or acceptance defect. Diagnostics are attached only at the existing core and effect boundaries of walk(), in object/array/record descent, in the multipart and array entry points, and in the engine remap. They are derived only from the trusted graph and JSON kinds. Input object keys become MapMember. Overlong trusted field names become MapMember with truncated=true. Array indices are numeric positions. Unknown-field diagnostics carry only the container's schema id and the kind of the offending value. Union and discriminated-union alternatives run through probe(), which disables collection and restores the flag, so speculative branches neither allocate metadata nor consume the single diagnostic allowance. Limit errors are never annotated. contract_response_failure() rebuilds a fresh error carrying only the cloned diagnostic, so status, request id, operation and remote outcome come only from the buffered response annotate step. Debug on ValidationDiagnostic is redacted. Error details are copy-on-write through Arc::make_mut, so clones and stage remaps do not affect the original. The base-diff trace shows no change to the acceptance conditions: tick/copy_text/clone_value accounting is unchanged, and the added work is a bounded diagnostic() lookup of at most 64 wrapper steps, run at most once per Context and only on a decisive Validation failure. The remaining issues are low-severity: regression coverage gaps, stack-headroom evidence that is narrow, brittle generated-id tests, and a few API and consistency points.",
  "findings": [
    {
      "severity": "low",
      "title": "Several newly annotated paths have no regression test",
      "path": "crates/scm-sdk/src/validation.rs",
      "line": 776,
      "evidence": "walk() gained diagnostic attachment in ZodRecord key and value descent (776-798), the committing discriminated-union and intersection and pipeline sub-walks (733-734, 889-893), and the effects closure (964-981), which annotates finite_json and apply failures. I read validation/tests/diagnostics.rs in full and found no assertion that exercises a record-key failure, a record-value failure other than the jwt_sub_workspace_mapping case, a committing discriminated-union branch, an intersection, a pipeline, or an effect-stage (finite_json/transform) failure. Annotation there is reached only by the shared annotate_failure helper, whose logic is tested elsewhere.",
      "impact": "A later refactor could drop or misplace annotation on those branches, for example reporting the wrong path or consuming the allowance early, without any test failing. This is a coverage gap, not a current defect.",
      "recommendation": "Add focused assertions for the uncovered boundaries, including the allowance being consumed exactly once when an error propagates through nested committing walks."
    },
    {
      "severity": "low",
      "title": "Stack-headroom evidence is a single debug macOS sample, and the claimed improvement over base is within layout noise",
      "path": "crates/scm-sdk/src/validation.rs",
      "line": 643,
      "evidence": "I read stack-comparison.md and evidence.json. The comparison is Rust 1.99, macOS ARM64, debug, default test worker, on an artificial graph. Base passes 54 and fails 55; the candidate passes 55 and fails 56; both fail 64. walk() still gains an extra closure at 964-981 and calls to annotate_failure at 686, 962 and 981. The candidate passing one level deeper than base despite added code suggests frame-layout variance rather than a real improvement. No release-profile, 1.89, or non-macOS stack measurement was provided. The doc itself says this is a sampled comparison and not a guarantee.",
      "impact": "The no-regression conclusion for arbitrary trusted graphs and other platforms or profiles is not demonstrated. The arbitrary-graph overflow at 56/64 is preexisting and not presented as a pass. The real deployment schema at JSON depth 64 does pass on the default worker for both compilers, which bounds the practical risk for shipped schemas on this platform.",
      "recommendation": "Treat the stack result as macOS-debug evidence only. Do not cite it as evidence for release builds or other targets."
    },
    {
      "severity": "low",
      "title": "Tests hard-code generated schema node ids",
      "path": "crates/scm-sdk/src/validation/tests/diagnostics.rs",
      "line": 218,
      "evidence": "speculative_alternatives_have_one_fixed_diagnostic_allowance calls probe/walk on \"s006477\" and \"s000010\". The multipart tests use \"s004771\" and assert the diagnostic schema is \"s004772\" (386). validation/tests.rs already uses \"s009825\" in a comment and a call, so there is precedent.",
      "impact": "If the frozen graph is regenerated, these tests fail or silently test something else. This is test maintainability only and does not affect production behavior.",
      "recommendation": "Resolve ids from stable root names, or assert the ids against the graph shape in the test."
    },
    {
      "severity": "low",
      "title": "New public diagnostic types are reachable only through scm_sdk::error, and the stage diagnostic is attached only on contract decode paths",
      "path": "crates/scm-sdk/src/lib.rs",
      "line": 47,
      "evidence": "error.rs re-exports DiagnosticPathSegment, DiagnosticReason, DiagnosticStage, JsonKind and ValidationDiagnostic. lib.rs:47-50 re-exports only the older error types at the crate root, and error is a pub mod, so the new types are nameable but not alongside their siblings. The stage diagnostic is attached only on the two contract-decode paths in engine.rs (about 635 and 712) and in models/support.rs. Other decode failures carry no stage, although docs/ERRORS.md describes JSON or model failures providing a stage generally. parse_one_of_with_limits (validation.rs:213-215) also returns an empty-schema-list invalid() error with no diagnostic.",
      "impact": "Slight API inconsistency and under-documented coverage. No safety issue. I did not inspect whether tools/native_exports.py or native_export_probes.rs account for the new types, because those tools were not run.",
      "recommendation": "State the exact scope of stage coverage in the docs, and decide deliberately whether to re-export the types at the crate root."
    }
  ],
  "verification": {
    "executed": [
      "I personally executed no commands, builds or tests. Everything below was read with Read, Grep and Glob.",
      "Read: scope.md, manifest.json, the full tracked diff, error/diagnostic.rs (complete), validation/tests/diagnostics.rs (complete), docs/GATEWAY_DIAGNOSTICS_NATIVE_CHECKS.md, evidence.json, and stack-comparison.md.",
      "Read validation.rs: Context::new, probe, annotate_failure, diagnostic, unexpected_field, the full walk() including wrapper loop, core match, union and discriminated-union probes and the effects closure, object(), and parse_one_of, parse_multipart, parse_array and parse_optional (lines 196-1050).",
      "Grepped all walk and probe call sites, error.rs ErrorDetails and details_mut (Arc::make_mut copy-on-write), the diagnostic accessors and stage helpers in the diff, models/support.rs parse, engine.rs call sites and contract_response_failure, the feature graph in crates/scm-sdk/Cargo.toml (models is implied by every cfg-gated feature), and lib.rs exports.",
      "Implementer-supplied logs that I reviewed, not tests I ran: evidence.json records cargo test of 216 passed on Rust 1.99.0 and on 1.89.0, with the exact feature list and --test-threads=1, on macOS ARM64. It also records exit 0 for clippy -D warnings on 1.99.0 and a no-default-features cargo check on 1.99.0, with source and log hashes. The tested_source_sha256 values for the scope source files in evidence.json match the hashes in manifest.json. I did not open the raw .log files themselves, only the evidence table and the stack comparison.",
      "Implementer-supplied stack comparison that I reviewed: base passes 54 and fails 55; the final candidate passes 55 and fails 56; both fail 64 on the artificial trusted graph. The 70-level metadata-truncation fixture uses an explicit 8 MiB worker. A real deployment schema at JSON depth 64 and a 129-byte trusted field run in the 216-test suites.",
      "Traced the acceptance and budget behavior against the base diff: acceptance conditions, work/copy accounting and the primary ErrorKind mapping are unchanged. Only a Validation error is annotated, at most once per Context, and Limit stays Limit."
    ],
    "not_executed": [
      "Any build, test, clippy or compile by me",
      "Default-feature and per-feature-subset builds other than the two recorded (full feature set and no-default)",
      "Release-profile or non-macOS runs",
      "Raw .log contents, schema-evidence.json, generated-parser-evidence.md and the previous review JSON in depth",
      "tools/native_exports.py, native_export_probes.rs and other contract tooling",
      "Live service, CLI integration and SDK-adoption checks"
    ],
    "limitations": [
      "Execution evidence is implementer-supplied, covers macOS ARM64 only, and is hash-bound only through evidence.json.",
      "Stack evidence is debug-profile and sampled, and does not apply to arbitrary trusted graphs.",
      "I did not check whether the frozen-contract provenance ledgers need updating for the new error module."
    ]
  },
  "deferred_work": [
    "Adoption of the SDK getters in the CLI. The CLI intentionally stays on exact scm-sdk 0.2.4, so no dependency or publishing change is made here.",
    "Other platforms and release-profile qualification, including stack headroom.",
    "Live service and actual gateway contract validation, and fleet admission.",
    "Package publication and release readiness.",
    "Regression tests for the remaining annotated branches, and a decision on re-exporting the diagnostic types at the crate root."
  ],
  "verdict": "No critical, high or medium defects found in the scoped change. Four low-severity items are reported: test coverage gaps, narrow stack evidence, brittle id-based tests, and API and consistency notes. The change is correct and redaction-safe as written, subject to the reviewed implementer-supplied evidence. Release, integration, platform and service readiness are not claimed."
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
    "crates/scm-sdk/src/validation.rs": "823bae120cc28a7ff17e1a137e6ddd62a6192bb5d1e17f1cd65fcf40aa50b70d",
    "crates/scm-sdk/src/validation/tests.rs": "e612dc52501cb527896a143eaaa3c7ca20925767ae2669afa7525cd69e30fb37",
    "crates/scm-sdk/src/validation/tests/diagnostics.rs": "e0e3532ed7898928603886b23ab1b33075f6e22495316266cb5d330cb4de2341",
    "docs/ERRORS.md": "e14c9ed42abe45427919f24827f8d76a1efd62bd2b3551b01f4ee00ade2f8d16",
    "docs/VALIDATION.md": "b4341c821983fabf01fa7584bd40335cfdd1c740f3776dfa5733a3f3a514cea1",
    "docs/GATEWAY_DIAGNOSTICS_NATIVE_CHECKS.md": "4c33ddfe3d6eead4445b99f20e00073dfd02e5a551b5e64e52cdc3e078abbc4b",
    "docs/gateway-diagnostics-native-checks/evidence.json": "44452b79d49660f02ae4656e8812af70b8a532b584fca2ad56b07185452a5d02",
    "docs/gateway-diagnostics-native-checks/sdk-no-default-final.log": "2c6b5ea00d88cb8927c00f02a3e7959021b905074f4ece61e834678725c67d6c",
    "docs/gateway-diagnostics-native-checks/sdk-lib.log": "8ce7eb70b56107243c03f6c871ebc100315e86578efc16c5006e7be45c9bd810",
    "docs/gateway-diagnostics-native-checks/sdk-clippy.log": "10335eab318b46320cb340046d6e3be7071f06255e0402238cc2a23004886521",
    "docs/gateway-diagnostics-native-checks/sdk-baseline-stack-48.log": "656736c567fdbb003a971ed8a73e211205b74efe29b135d7a30609beab99c3b3",
    "docs/gateway-diagnostics-native-checks/sdk-baseline-stack-49.log": "7844eb02aa9676a73098651fd1d1195fd1625a5a09124ce840c7b8a275dd35b4",
    "docs/gateway-diagnostics-native-checks/candidate-stack-probe.rs.txt": "234398898b156bcb3d1b8de16206d29a29cb6340da5fcfb40246da97d8d7ef1c",
    "docs/gateway-diagnostics-native-checks/sdk-lib-qualified.log": "702cbd4542418d253ac28269b5ec076272e3596c104849c0760dd2d1e6b279f4",
    "docs/gateway-diagnostics-native-checks/baseline-stack-probe.rs.txt": "68c80d7ceb58d24f38953309318d49825bcef5a3cf4c20d8e56222133cd37fa0",
    "docs/gateway-diagnostics-native-checks/stack-comparison.json": "3d14567115fcd7a68e92814ce8ea198628a68cd3d7337459472d2e923c9a95b9",
    "docs/gateway-diagnostics-native-checks/sdk-candidate-stack-32.log": "cc12ca64ed2b368b04f014350670756a461f5ac72398eba3400e8f6ef9f5dde0",
    "docs/gateway-diagnostics-native-checks/sdk-candidate-final-stack-24.log": "cc12ca64ed2b368b04f014350670756a461f5ac72398eba3400e8f6ef9f5dde0",
    "docs/gateway-diagnostics-native-checks/sdk-candidate-final-stack-32.log": "cc12ca64ed2b368b04f014350670756a461f5ac72398eba3400e8f6ef9f5dde0",
    "docs/gateway-diagnostics-native-checks/sdk-candidate-stack-24.log": "cc12ca64ed2b368b04f014350670756a461f5ac72398eba3400e8f6ef9f5dde0",
    "docs/gateway-diagnostics-native-checks/sdk-baseline-stack-64.log": "225d35dc2c6c8c645c4186850b7f594517d1829c7f5aa3d530bae1b1a485db70",
    "docs/gateway-diagnostics-native-checks/sdk-candidate-final-stack-40.log": "cc12ca64ed2b368b04f014350670756a461f5ac72398eba3400e8f6ef9f5dde0",
    "docs/gateway-diagnostics-native-checks/sdk-baseline-stack-8.log": "656736c567fdbb003a971ed8a73e211205b74efe29b135d7a30609beab99c3b3",
    "docs/gateway-diagnostics-native-checks/sdk-candidate-final-stack-54.log": "cc12ca64ed2b368b04f014350670756a461f5ac72398eba3400e8f6ef9f5dde0",
    "docs/gateway-diagnostics-native-checks/sdk-msrv-qualified.log": "c990b98f7c13ca4bc9a5bc9886c10fdda754618ea2b73b68dbff580a9b638e12",
    "docs/gateway-diagnostics-native-checks/sdk-clippy-qualified.log": "49959df51db208e00c5a4449411acd1071ed4599437a5625b6921883041a7c47",
    "docs/gateway-diagnostics-native-checks/sdk-candidate-stack-56.log": "20c23b83245acb2f5dbac18a844fa1af1ff18a9bd19390077da1ba2dd01a1749",
    "docs/gateway-diagnostics-native-checks/sdk-candidate-final-stack-55.log": "cc12ca64ed2b368b04f014350670756a461f5ac72398eba3400e8f6ef9f5dde0",
    "docs/gateway-diagnostics-native-checks/sdk-baseline-stack-16.log": "656736c567fdbb003a971ed8a73e211205b74efe29b135d7a30609beab99c3b3",
    "docs/gateway-diagnostics-native-checks/sdk-candidate-stack-40.log": "cc12ca64ed2b368b04f014350670756a461f5ac72398eba3400e8f6ef9f5dde0",
    "docs/gateway-diagnostics-native-checks/sdk-candidate-final-stack-56.log": "feba905e0b34b6376828f7e725f1217e454fcb1ffe8948546a57a7a6ce5467e0",
    "docs/gateway-diagnostics-native-checks/sdk-candidate-final-stack-52.log": "cc12ca64ed2b368b04f014350670756a461f5ac72398eba3400e8f6ef9f5dde0",
    "docs/gateway-diagnostics-native-checks/sdk-candidate-final-stack-53.log": "cc12ca64ed2b368b04f014350670756a461f5ac72398eba3400e8f6ef9f5dde0",
    "docs/gateway-diagnostics-native-checks/sdk-candidate-final-stack-51.log": "cc12ca64ed2b368b04f014350670756a461f5ac72398eba3400e8f6ef9f5dde0",
    "docs/gateway-diagnostics-native-checks/sdk-candidate-final-stack-50.log": "cc12ca64ed2b368b04f014350670756a461f5ac72398eba3400e8f6ef9f5dde0",
    "docs/gateway-diagnostics-native-checks/sdk-candidate-final-stack-49.log": "cc12ca64ed2b368b04f014350670756a461f5ac72398eba3400e8f6ef9f5dde0",
    "docs/gateway-diagnostics-native-checks/sdk-candidate-final-stack-48.log": "cc12ca64ed2b368b04f014350670756a461f5ac72398eba3400e8f6ef9f5dde0",
    "docs/gateway-diagnostics-native-checks/stack-comparison.md": "bce0e7f664c2562e55efefd1457952ac556f6bcc5874c67b342bd82e69a65652",
    "docs/gateway-diagnostics-native-checks/sdk-candidate-stack-48.log": "cc12ca64ed2b368b04f014350670756a461f5ac72398eba3400e8f6ef9f5dde0",
    "docs/gateway-diagnostics-native-checks/sdk-candidate-stack-8.log": "cc12ca64ed2b368b04f014350670756a461f5ac72398eba3400e8f6ef9f5dde0",
    "docs/gateway-diagnostics-native-checks/sdk-clippy-final.log": "76fe517c4c98bcb75ae86abf3928182a9b5b02d191c9b4655d934888953295a2",
    "docs/gateway-diagnostics-native-checks/sdk-baseline-stack-24.log": "656736c567fdbb003a971ed8a73e211205b74efe29b135d7a30609beab99c3b3",
    "docs/gateway-diagnostics-native-checks/sdk-candidate-stack-64.log": "f3c433a4c05e0c7ac1552711773c8abb5f436fd2baf32e65d637d5c782aa295e",
    "docs/gateway-diagnostics-native-checks/sdk-candidate-final-stack-64.log": "e8c217a4a209d6a8f0f1c345d38578fb5d7e00a506c0670231126fe894388abc",
    "docs/gateway-diagnostics-native-checks/sdk-no-default-qualified.log": "93abb353e6054d3f0052655ec8521499edcac938ddaa7fc6aa7bba40a68e4faa",
    "docs/gateway-diagnostics-native-checks/sdk-baseline-stack-32.log": "656736c567fdbb003a971ed8a73e211205b74efe29b135d7a30609beab99c3b3",
    "docs/gateway-diagnostics-native-checks/sdk-baseline-stack-55.log": "186debe8571ad49c3f40d7e60689455d6c800ddf97cebd4255bba8bccb0a6adb",
    "docs/gateway-diagnostics-native-checks/sdk-candidate-final-stack-16.log": "cc12ca64ed2b368b04f014350670756a461f5ac72398eba3400e8f6ef9f5dde0",
    "docs/gateway-diagnostics-native-checks/sdk-lib-final.log": "2cd09eee410c827f209828e862eb3048727652053a89a010c6795bb180bf489e",
    "docs/gateway-diagnostics-native-checks/sdk-msrv-lib.log": "c1aefaaff9d85915248812188b4e7e8c717e7989dc78507f86c780fe706bc278",
    "docs/gateway-diagnostics-native-checks/sdk-baseline-stack-40.log": "656736c567fdbb003a971ed8a73e211205b74efe29b135d7a30609beab99c3b3",
    "docs/gateway-diagnostics-native-checks/sdk-baseline-stack-54.log": "656736c567fdbb003a971ed8a73e211205b74efe29b135d7a30609beab99c3b3",
    "docs/gateway-diagnostics-native-checks/sdk-baseline-stack-56.log": "b1a3c2f56812be68b52f56224dad03477606c9873d15acb04ccb33e54cdc31a2",
    "docs/gateway-diagnostics-native-checks/sdk-candidate-stack-16.log": "cc12ca64ed2b368b04f014350670756a461f5ac72398eba3400e8f6ef9f5dde0",
    "docs/gateway-diagnostics-native-checks/sdk-baseline-stack-53.log": "656736c567fdbb003a971ed8a73e211205b74efe29b135d7a30609beab99c3b3",
    "docs/gateway-diagnostics-native-checks/sdk-baseline-stack-52.log": "656736c567fdbb003a971ed8a73e211205b74efe29b135d7a30609beab99c3b3",
    "docs/gateway-diagnostics-native-checks/sdk-baseline-stack-50.log": "656736c567fdbb003a971ed8a73e211205b74efe29b135d7a30609beab99c3b3",
    "docs/gateway-diagnostics-native-checks/sdk-candidate-final-stack-8.log": "cc12ca64ed2b368b04f014350670756a461f5ac72398eba3400e8f6ef9f5dde0",
    "docs/gateway-diagnostics-native-checks/sdk-baseline-stack-51.log": "656736c567fdbb003a971ed8a73e211205b74efe29b135d7a30609beab99c3b3"
  }
}
```
