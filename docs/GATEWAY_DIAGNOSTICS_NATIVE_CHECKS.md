# Gateway reliability native checks: scm-sdk-rs

The owner supplied the test environment in this session. These new local checks
used isolated source copies, cleared inherited environments, locked dependencies
and synthetic/loopback fixtures on macOS ARM64. They do not relabel historical
CI or establish live-service, fleet or release acceptance. No real tenant config
or credentials were copied into the test source snapshots.

| Rust | Executed command | Result | Raw log |
| --- | --- | --- | --- |
| 1.99.0 | `cargo test --locked --offline -p scm-sdk --no-default-features --features reqwest-transport,scan,management,red-team,dlp,model-security,gateway,agentguard --lib -- --test-threads=1` | 217 passed | [log](gateway-diagnostics-native-checks/sdk-lib-review8.log) |
| 1.89.0 | `cargo test --locked --offline -p scm-sdk --no-default-features --features reqwest-transport,scan,management,red-team,dlp,model-security,gateway,agentguard --lib -- --test-threads=1` | 217 passed | [log](gateway-diagnostics-native-checks/sdk-msrv-review8.log) |
| 1.99.0 | `cargo test --locked --offline -p scm-sdk --no-default-features --features reqwest-transport,scan,management,red-team,dlp,model-security,gateway,agentguard --test gateway_diagnostics_api` | 1 passed | [log](gateway-diagnostics-native-checks/sdk-api-review8.log) |
| 1.89.0 | `cargo test --locked --offline -p scm-sdk --no-default-features --features reqwest-transport,scan,management,red-team,dlp,model-security,gateway,agentguard --test gateway_diagnostics_api` | 1 passed | [log](gateway-diagnostics-native-checks/sdk-msrv-api8.log) |
| 1.99.0 | `cargo clippy --locked --offline -p scm-sdk --no-default-features --features reqwest-transport,scan,management,red-team,dlp,model-security,gateway,agentguard --lib --tests -- -D warnings` | passed; no warnings | [log](gateway-diagnostics-native-checks/sdk-clippy-review8.log) |
| 1.99.0 | `cargo check --locked --offline -p scm-sdk --no-default-features` | passed; no warnings | [log](gateway-diagnostics-native-checks/sdk-no-default8.log) |

[Exact tested source, compiler, retained binary and log hashes](gateway-diagnostics-native-checks/evidence.json)
bind these results. The final candidate binaries were copied into separate
qualified-artifact paths so later builds cannot overwrite their bindings.

Initial native runs found and resolved a CLI error conversion, an isolated
dependency-cache miss, feature-off SDK warnings and the artificial deep-fixture
test-thread stack assumption. The final suites above pass.

Tooling side effect: the isolated Rust1.89 installation auto-updated the shared
rustup launcher from 1.29.1 to 1.29.3. No CLI installation was replaced.

Other platforms, actual service contracts and SDK-to-CLI getter adoption remain
separate work. No package publication or fleet admission is implied.

[Default-stack baseline/candidate comparison](gateway-diagnostics-native-checks/stack-comparison.md)
records the existing synthetic-chain limit. The final suites also test a real
deployment contract at depth64 on the default test worker, and a 129-byte trusted
field name through the actual interpreter, on both compilers.

The recursive diagnostic wrapper was removed after the fine-depth experiment
measured reduced headroom. Diagnostics now attach at the existing core/effect
boundaries. The final comparison passes depth55 versus54 on the unchanged base;
both still overflow the artificial graph at56/64. Qualified logs above cover
this final code. Earlier unlinked raw logs are retained as historical runs.

The new optional native diagnostic API also has an external consumer test using
its canonical scm_sdk::error namespace on both compilers. Frozen TypeScript
export/phase receipts remain historical; no regeneration or requalification of
those immutable ledgers is claimed by these local checks.
