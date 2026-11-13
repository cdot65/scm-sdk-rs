# scm-sdk 0.2.6 release qualification

The owner requested an SDK-first release and configured the Cargo publisher in
this session. This is new manual qualification for the diagnostics release; old
CI, protected private-material, fleet and live-service receipts remain historical
and are not relabeled. No production comparison values or tenant stores were
used by the package checks. Ordinary workflows and protected services were not
activated.

The clean archive in [the qualification receipt](package-qualification.json)
passed 231 all-feature library tests, 150 minimal-feature library tests, 13
doctests and an external diagnostic API consumer on each of Rust 1.89 and 1.99,
on macOS ARM64. All-feature library Clippy passed with warnings denied.
The read-only Cargo publish dry run also passed. The separately recorded
[delta from published 0.2.5](delta-from-0.2.5.json) contains the reviewed
diagnostics implementation and expected version/README/package-metadata changes.

The receipt binds the pre-merge package to its clean source revision. Before
upload, the final merged revision must be packaged cleanly and its files compared
with that tested archive; only the VCS commit metadata may differ. Publication is
established by the subsequently verified registry checksum and downloaded bytes,
not by this candidate receipt. Unexecuted platforms and live contracts remain
outside this local scope.

## Published artifact

[Registry verification](registry.json) establishes publication of scm-sdk0.2.6.
The downloaded archive is byte-identical to the accepted final package, SHA256
`382715ffd429bf4c4b02364131c6bd183775d29e127cc2f3049c56043ee203e6`. The annotated Goshawks tag `v0.2.6` binds source
`2adbac8763de42e1d8facc97fe98e2d5c3321501`. Only VCS commit metadata differs
from the pre-merge tested package; all other packaged files are identical.
