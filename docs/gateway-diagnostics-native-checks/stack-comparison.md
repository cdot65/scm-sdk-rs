# Default-stack comparative experiment

This uses an artificial trusted graph, not a public frozen schema. Equivalent
test-only probes were injected into the unchanged base and candidate snapshots;
production validation sources were otherwise bound by hash. The probes do not
ship in the final source. Rust1.99 macOS ARM64 debug harness, default test worker,
cleared environment, RUST_MIN_STACK unset. Separate child processes disable core
dumps. Negative results are retained.

| Depth | Unchanged base | Final candidate |
| --- | --- | --- |
| 8 | passes | passes |
| 16 | passes | passes |
| 24 | passes | passes |
| 32 | passes | passes |
| 40 | passes | passes |
| 48 | passes | passes |
| 49 | passes | passes |
| 50 | passes | passes |
| 51 | passes | passes |
| 52 | passes | passes |
| 53 | passes | passes |
| 54 | passes | passes |
| 55 | stack overflow | passes |
| 56 | stack overflow | stack overflow |
| 64 | stack overflow | stack overflow |

The original candidate wrapper passed51 then failed52; the baseline passed54.
Removing that recursive diagnostic wrapper fixed the measured regression: the
final candidate passes55 before failing56. Diagnostics now attach at existing
core/effect boundaries and retain their original schema/input anchors. No
validation work/copy acceptance budget changed. This is a sampled comparison,
not a guarantee for arbitrary trusted schemas or every worker stack.

The deliberate70-level metadata-truncation fixture uses an explicit8MiB worker.
A real GatewayDeploymentUpdateRequestSchema document at depth64 runs on the
default worker in the complete216-test suites on both Rust1.89 and1.99, alongside
the129-byte trusted-field actual-walk test. Both suites pass.

[Results and source/log hashes](stack-comparison.json),
[baseline probe](baseline-stack-probe.rs.txt),
[candidate probe](candidate-stack-probe.rs.txt).

The one-level delta is not cited as a general performance improvement. It only
shows no loss at the baseline-safe samples in this macOS debug experiment; it
does not qualify release code generation, other platforms or arbitrary graphs.
