# Claude Code review, iteration 8

Score: **8.5/10**. Historical snapshot; later documentation/runtime changes require another review.

Model: `claude-sonnet-5-5`. Reviewer independently invoked the restricted
hash verifier and retained synthetic test binaries; all replay checks passed.

## Structured result

```json
{
  "repository": "/Users/cdot/development/goshawks.io/scm-sdk-rs",
  "score": 8.5,
  "assessment": "I found no correctness or security defects in the scoped change. It adds a bounded, value-free diagnostic to Error, reachable only through the explicit diagnostic() getter. Debug output stays redacted. Acceptance and the primary ErrorKind are unchanged; the engine only adds a stage and keeps Limit as Limit. Annotation happens after the interpreter returns, at the existing core and effect boundaries, and costs no work or copy budget.\n\nBudget design: each Context has one diagnostic allowance (diagnostics_left = 1). Speculative paths go through probe(), which switches collection off and restores it afterwards. I checked every recovering call site in validation.rs: the ZodUnion loop, both ZodDiscriminatedUnion probe sites and parse_one_of. All use probe() and discard errors. All other walk() callers propagate with `?`. So a swallowed branch cannot consume the allowance or leak a misleading path. annotate_failure only fires for ErrorKind::Validation with no existing diagnostic, so inner, more specific diagnostics are never overwritten and Limit errors stay metadata-free.\n\nRedaction: field segments come only from the trusted schema. Input record keys and unknown keys become MapMember or the containing object's id. Only JSON kinds are recorded, never values. Field names over 128 bytes become MapMember. Paths cap at 64 segments (prepend pops the leaf end, so the root prefix is kept) and set truncated().\n\nEngine: contract_response_failure builds a fresh Error, copying only the diagnostic and the Limit/Decode kind. Validator status, operation, outcome and failure_kind are dropped, and the buffered response attaches the real metadata afterwards. The test response_contract_remapping_carries_only_value_free_diagnostics covers this. Engine tests assert status, request id, operation and RemoteOutcome::Unknown after post-send decode failures at all three stages and for a Limit.\n\nFeature gating: with_diagnostic_stage and set_stage are cfg(models or test). Every feature that calls them (scan, management, gateway, dlp, iam, model-security, red-team, agentguard) implies models in Cargo.toml.\n\nRegression coverage is strong: the diagnostics.rs tests, the external consumer test, and the committing-boundary test. The committing-boundary test covers record key/value, pipeline, intersection, discriminated union, finite-json and nonblank. The remaining gaps are minor and recorded below.",
  "findings": [
    {
      "severity": "low",
      "title": "Public schema() exposes generated node ids that are not stable across graph regeneration",
      "path": "crates/scm-sdk/src/error/diagnostic.rs",
      "line": 118,
      "evidence": "schema() returns the canonical embedded node id (for example s000637 or s006477). The docs describe it as a canonical embedded node identifier, and tests bind to concrete generated ids. Only multipart tests resolve the public name through sid().",
      "impact": "Consumers who match on schema() across SDK versions may break when the frozen graph is regenerated. This is an intended, documented tradeoff and not a safety issue.",
      "recommendation": "Document that the id is opaque, or map it to the stable public schema name where one exists."
    },
    {
      "severity": "low",
      "title": "Diagnostic expected-kind fallback is a heuristic and is silent for composite nodes",
      "path": "crates/scm-sdk/src/validation.rs",
      "line": 574,
      "evidence": "diagnostic() follows at most 64 wrapper hops. It sets expected only for primitive, array, object, record, null and literal kinds. For other kinds, such as unions, intersections and pipelines, expected is None and a same-kind failure is reported as Constraint. This is tested only on the deployment-schema and synthetic-graph paths.",
      "impact": "Reason and expected can be less precise than a hand-written validator would give. They are never wrong in a way that leaks data, and acceptance is unaffected.",
      "recommendation": "State in ERRORS.md that reason and expected are best-effort hints, not a complete explanation."
    }
  ],
  "verification": {
    "executed": [
      "I personally ran /var/folders/gb/80rbbhr936z3k_4n4m3fr0j00000gn/T/airs-gateway-claude-review-8-fw41sr01/verify-sdk-native exactly, with timeout 300000, no arguments and no redirection. It verified all frozen source, binary and log SHA256 values against the bundle. It replayed the retained test binaries with a cleared environment: sdk-lib-review8 217/217, sdk-msrv-review8 217/217, sdk-api-review8 1/1 and sdk-msrv-api8 1/1. Exit codes were all 0 and the total was 436 tests passed; all_passed was true.",
      "I read the receipt scm-sdk-rs-independent-verification.json's contents only through the command's stdout, not as a separate file read."
    ],
    "not_executed": [
      "No Cargo build, Clippy or no-default check by me; I rely on the retained logs and the bundle hashes.",
      "No other-platform, live-service or fleet checks.",
      "No separate read of verification-bundle.json, schema-evidence.json, generated-parser-evidence.md, scm-sdk-rs-previous-review.json, manifest.json, stack-comparison.md or the native-check logs.",
      "No re-measurement of the stack comparison (base passes 54/fails 55, final passes 55/fails 56, both fail 64)."
    ],
    "limitations": [
      "Inspected directly: the scope file, the full tracked diff, verify_native.py, verify-sdk-native, error/diagnostic.rs, validation/tests/diagnostics.rs, gateway_diagnostics_api.rs, validation.rs (interpreter paths and every walk/recover call site), and Cargo.toml feature wiring. The engine.rs, engine/tests.rs, error.rs, support.rs, ERRORS.md and VALIDATION.md changes I reviewed through the diff rather than the full files.",
      "The scope file's native-checks table and stack-comparison claims were taken from the scope text, not re-read from the logs.",
      "The replay ran retained debug binaries on macOS ARM64 with the default parallel harness. It did not rebuild source.",
      "The stack comparison is sampled evidence, not a general stack or performance guarantee. The synthetic 56/64-deep chain still overflows on both base and final, which is a preexisting limit.",
      "Stage metadata is not guaranteed on raw, text, stream, WebSocket or pre-walk errors. ERRORS.md documents this."
    ]
  },
  "deferred_work": [
    "Other platforms (Linux/Windows) and release-profile stack behaviour.",
    "Live service contract validation.",
    "SDK-to-CLI getter adoption; the CLI stays on scm-sdk 0.2.4.",
    "Frozen TypeScript export and phase ledger regeneration (historical).",
    "Package publication, versioning and fleet admission.",
    "A cargo feature-matrix run beyond the listed combination."
  ],
  "verdict": "No correctness or security defects found in the scoped diff. Two low-severity documentation or stability notes remain. The independent replay confirms the retained hashes and passing counts. This is a scoped code review, not release approval."
}
```

## Independent replay receipt

```json
{
  "repository": "scm-sdk-rs",
  "hashes_verified": true,
  "checks": [
    {
      "name": "sdk-lib-review8",
      "exit_code": 0,
      "passed": 217,
      "expected": 217,
      "elapsed_seconds": 0.996,
      "log": "/private/var/folders/gb/80rbbhr936z3k_4n4m3fr0j00000gn/T/airs-gateway-claude-review-8-fw41sr01/scm-sdk-rs-independent-sdk-lib-review8.log",
      "log_sha256": "dfcc786a21a57418ed915b0b554abff51660d1ad82cf5a08cd6daec2323dc8a8"
    },
    {
      "name": "sdk-msrv-review8",
      "exit_code": 0,
      "passed": 217,
      "expected": 217,
      "elapsed_seconds": 0.955,
      "log": "/private/var/folders/gb/80rbbhr936z3k_4n4m3fr0j00000gn/T/airs-gateway-claude-review-8-fw41sr01/scm-sdk-rs-independent-sdk-msrv-review8.log",
      "log_sha256": "d002ba9e6dc3c99e29294fcd7690071ee32816259873f524cd9e143c472b700b"
    },
    {
      "name": "sdk-api-review8",
      "exit_code": 0,
      "passed": 1,
      "expected": 1,
      "elapsed_seconds": 0.292,
      "log": "/private/var/folders/gb/80rbbhr936z3k_4n4m3fr0j00000gn/T/airs-gateway-claude-review-8-fw41sr01/scm-sdk-rs-independent-sdk-api-review8.log",
      "log_sha256": "7575078fc8e85508d9ad5956ea841cb0dc8297b2878b60aaebaae198389eafea"
    },
    {
      "name": "sdk-msrv-api8",
      "exit_code": 0,
      "passed": 1,
      "expected": 1,
      "elapsed_seconds": 0.251,
      "log": "/private/var/folders/gb/80rbbhr936z3k_4n4m3fr0j00000gn/T/airs-gateway-claude-review-8-fw41sr01/scm-sdk-rs-independent-sdk-msrv-api8.log",
      "log_sha256": "489a04c001b951212b15a31db68bc4ea808944919b72944cd75b845076558283"
    }
  ],
  "all_passed": true,
  "note": "Replays only retained synthetic/loopback test binaries with a cleared environment; no Cargo, source edits, config stores or live service access."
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
    "crates/scm-sdk/src/validation/tests/diagnostics.rs": "9524d42e7d6f2561af258ce2beb48c267766ae8a26ef4977abdbece2f5750533",
    "docs/ERRORS.md": "13c7cda02ab51585f5bbe892d030dbab36bcacd3ca7a19fdf944c8a19dd3bc53",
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
