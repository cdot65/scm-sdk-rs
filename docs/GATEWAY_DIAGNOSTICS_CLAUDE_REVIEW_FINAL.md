# Final Claude Code review: scm-sdk-rs

**Score: 9/10. No required code changes remain in the declared scope.**

Actual reviewer: Claude Code, model `claude-sonnet-5-5`.
This is iteration9; earlier reports retain their original scores and snapshots.
The reviewer personally invoked the restricted verifier: all current source,
retained binary and log hashes matched, and **436 synthetic test executions**
passed across Rust1.89 and1.99 on macOS ARM64. Unit/debug replays used the default
parallel harness. The reviewer did not rebuild source or rerun Clippy; those
provided build/lint records are in the native-check evidence.

[Independent replay receipt and raw logs](gateway-diagnostics-native-checks/claude-final-replay.json) record what Claude executed.
The reviewed source hashes were rechecked unchanged after the review completed.

This is a scoped code-quality result, not release, live-service, other-platform
or fleet acceptance. Immutable SDK adoption in the CLI and actual service-contract
qualification remain separate work. Optional notes are preserved below; none is
required before merging this scope. No package versions, locks, frozen contracts
or published artifacts were changed.

The local MSRV setup also auto-updated the shared rustup launcher from1.29.1 to
1.29.3, as disclosed in the native environment evidence. No CLI install was replaced.

## Exact reviewer result

```json
{
  "repository": "scm-sdk-rs",
  "score": 9,
  "assessment": "No correctness or security defect found within the declared scope. Diagnostics are an additive, value-free layer on the existing interpreter. The design is bounded: one final diagnostic per context, a 64-segment path cap, a 128-byte field cap and a 64-step wrapper lookup. Input keys and scalar values are never copied. Speculative union and ordered-alternative branches run through probe() with diagnostics disabled, so they neither build metadata nor use up the single allowance. Engine remapping through contract_response_failure builds a fresh error. It carries over only the value-free diagnostic and the Limit/Decode kind, and the buffered response then attaches status, request id, operation and remote outcome. The ResponseJson, ResponseValidation and ResponseModel stages are exercised in tests, including the Limit path and a known-field path. Redacted Debug is preserved, and the external-consumer test uses the canonical scm_sdk::error namespace. Every feature that gates the engine call sites implies `models` (Cargo.toml lines 19-29), so the cfg(any(feature = \"models\", test)) helpers are reachable wherever they are used. The ERRORS.md notes on opaque schema IDs and best-effort reason/expected now match the code. I did not re-read the full body of validation/tests/diagnostics.rs or the native-check evidence docs line by line. My score rests on the diff, the new diagnostic.rs, the external consumer test, the replayed verifier and the native-checks index in the scope file. It is 9, not higher, because of the low-severity items below and because the evidence is macOS-only with a few acknowledged limits.",
  "findings": [
    {
      "severity": "low",
      "title": "Diagnostic coverage is a best-effort hint, not a contract",
      "path": "crates/scm-sdk/src/validation.rs",
      "line": 574,
      "evidence": "diagnostic() derives `expected` only from the leading wrapper chain (up to 64 steps) and a fixed kind table. Anything else, including unions, intersections and pipelines, falls to `_ => None` and reports Constraint.",
      "impact": "Consumers get coarse hints for composite schemas. ERRORS.md documents this, so it is an accepted tradeoff and not a defect.",
      "recommendation": "No change required.",
      "required_before_merge": false
    },
    {
      "severity": "low",
      "title": "Path truncation drops the leaf, which is the most informative segment",
      "path": "crates/scm-sdk/src/error/diagnostic.rs",
      "line": 175,
      "evidence": "prepend() inserts at index 0 and pops the last element when the length exceeds 64. A deep failure therefore keeps the root prefix and loses the leaf. The behavior is documented and unit-tested, and `truncated` is set.",
      "impact": "Optional polish only. Realistic schemas are far shallower than 64 segments.",
      "recommendation": "No change required.",
      "required_before_merge": false
    },
    {
      "severity": "low",
      "title": "Per-feature compile matrix is not evidenced",
      "path": "crates/scm-sdk/src/engine.rs",
      "line": 1348,
      "evidence": "The native runs cover the all-features lib, the clippy run and the no-default check. Individual feature subsets, such as `iam` alone, are not separately built. The Cargo.toml feature graph shows all of them imply `models`, so I found no gap by reading.",
      "impact": "Residual risk only. A cfg mismatch would show up as a compile error in a subset build.",
      "recommendation": "Optional: add a single-feature `cargo check` for a couple of subsets in the next CI pass.",
      "required_before_merge": false
    }
  ],
  "verification": {
    "executed": [
      "Read the scope file, verify_native.py, the verify-sdk-native wrapper (a 5-line python -I launcher) and verification-bundle.json.",
      "Personally ran `/var/folders/gb/80rbbhr936z3k_4n4m3fr0j00000gn/T/airs-gateway-claude-review-9-824_slj3/verify-sdk-native` with a 300000 ms timeout. It exited 0, hashes were verified, and all_passed was true with 436 tests in total.",
      "Verifier replay results: sdk-lib-review8 (Rust 1.99) 217/217, sdk-msrv-review8 (Rust 1.89) 217/217, sdk-api-review8 1/1 and sdk-msrv-api8 1/1.",
      "Read the full tracked diff (910 lines), diagnostic.rs and gateway_diagnostics_api.rs.",
      "Read the relevant Cargo.toml feature lines (features at lines 16-29) using Grep."
    ],
    "not_executed": [
      "Cargo build, test or clippy (not permitted).",
      "A follow-up Bash attempt to inspect the feature graph was denied by the environment, so I used Grep instead.",
      "The verifier's `resulting scm-sdk-rs-independent-verification.json` was not read back after the run; I relied on its stdout.",
      "The CLI repository checks in the bundle were not run.",
      "Line-by-line reading of validation/tests/diagnostics.rs, the stack-comparison files and the schema-evidence/generated-parser evidence.",
      "No live service or real tenant access."
    ],
    "limitations": [
      "What I personally ran was a replay of retained binaries. The compile, clippy and no-default results, and the original test runs, come from the supplied native logs and evidence.json.",
      "Unit/debug replays use the default parallel harness, and the API replays use --test-threads=1.",
      "Evidence is macOS ARM64 only.",
      "Stack-depth evidence is sampled macOS-debug data. It does not guarantee behavior for arbitrary schemas.",
      "The binary hashes were verified, but I cannot independently prove they were built from the hashed source beyond what the supplied evidence states."
    ]
  },
  "deferred_work": [
    "Real service vocabulary and replace/merge behavior",
    "Other platforms and the fleet",
    "SDK getter adoption in the CLI",
    "Package publication and release approval (not requested)",
    "Regenerating or requalifying the frozen TypeScript export ledgers (not claimed)"
  ],
  "required_changes_for_9": [],
  "verdict": "No required code changes remain in this scope. Candid scoped score is 9. The three low findings are optional polish or accepted documented tradeoffs. No release approval is implied."
}
```

## Reviewed snapshot bindings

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
    "crates/scm-sdk/src/validation/tests/diagnostics.rs": "9524d42e7d6f2561af258ce2beb48c267766ae8a26ef4977abdbece2f5750533",
    "docs/ERRORS.md": "8b7d58cdae5ebde8b00170c4c03a4eca4a2f73cc5f493cb8da4980c43a521abf",
    "docs/VALIDATION.md": "b4341c821983fabf01fa7584bd40335cfdd1c740f3776dfa5733a3f3a514cea1",
    "docs/GATEWAY_DIAGNOSTICS_NATIVE_CHECKS.md": "0e757f4dd7544ce3d67aa2ca06e2bebb1391b2d54a7679c637093f6147bf22c8",
    "docs/gateway-diagnostics-native-checks/evidence.json": "58eb9bf8ccb0a2f6efc3d0edfced4e3423ad651b29675e99ceaf12320c0e3005",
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
    "docs/gateway-diagnostics-native-checks/stack-comparison.md": "11d993dfcf77451f0e230af659952d6babc954725822e0311ef51e7780f6e3db",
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
    "docs/gateway-diagnostics-native-checks/sdk-baseline-stack-51.log": "656736c567fdbb003a971ed8a73e211205b74efe29b135d7a30609beab99c3b3",
    "docs/gateway-diagnostics-native-checks/sdk-lib-review8.log": "190b4f18d74d3f85bb14fb1cc2a07203ad546f80280726485f2c896568a381c7",
    "docs/gateway-diagnostics-native-checks/sdk-msrv-review8.log": "817cfd790576849edf9bf80204e0da7ada2acea458914818e8b6b914a57fe589",
    "docs/gateway-diagnostics-native-checks/sdk-clippy-review8.log": "66382b71a8d6bc98175b722f4471d7e132cd04812fdadcefce0f21a4d2afa13e",
    "docs/gateway-diagnostics-native-checks/sdk-api-review8.log": "3382fa20b8e445beed0565427c39b9e8c511a578f2d4e7360a24cf31e6741fea",
    "docs/gateway-diagnostics-native-checks/sdk-msrv-api8.log": "4f1cc583539bbfe608b976f12d74d3dbc1d36a7267f2801e52b0b2b48d4a718a",
    "docs/gateway-diagnostics-native-checks/sdk-no-default8.log": "0048c169e255943cc437271a54222e727f3bdf1686c16d3c0de81a8aa5304ea6",
    "crates/scm-sdk/tests/gateway_diagnostics_api.rs": "8f8cf78c59b990c006d73bec8f667bb969feac1953d808b17aee844a061fda7f"
  }
}
```
