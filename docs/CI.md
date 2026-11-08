# Current source checks and admission

The source candidate declares one ordinary `contracts-and-package` job in
`.forgejo/workflows/ci.yml`. It calls the supported instance-relative shared Node
workflow at full infrastructure commit
`ecd60974285cd6d1c466c3cec191bfcdb666c88c`. The wrapper is read-only, handles push,
pull request and manual dispatch, and cancels superseded source revisions. Its
project entrypoint is checksum-bound. The original CI source is retained verbatim
at `docs/ci-source/test_ci.py.original`; no fake native or old workflow is supplied
just to satisfy an obsolete import.

The common action runtime remains Node20.20.2. The project check uses Node22.23.2;
its Node wrapper launches the fixed stock Python3.10 loader with a fresh empty
HOME, controlled PATH and no inherited credentials or import/config injection.
`tools/current_source.py` verifies four exact preloaded input manifests and bytes:
frozen TypeScript source, the original-lock npm capsule, Python3.14.7 Linux AMD64
and the notice-preserving uv0.13.1 capsule. It accepts no network or old-owner
fallback. Required inputs live under `/data/inputs/<package>/<file>`, supplied by
the trusted init reader; that reader credential is not supplied to project code.

The loader validates bounded regular-file archives, all paths, member coverage and
confined symlink targets before extraction into its owned temporary runtime tree.
The upstream Python tree contains legitimate case-distinct names and requires a
case-sensitive Linux filesystem. Names and bytes are never rewritten to fit a
Mac filesystem. It checks exact Python/uv executable hashes and actual versions,
then uses Python3.14.7 for the offline frozen-source/npm bootstrap, corpus verifier,
focused bootstrap regressions and current CI/source tests. uv is probed from its
original checksum-bound binary; Python's direct admitted archive replaces a live
uv download during execution. No package lifecycle, private registration, live
service, Rust compilation, native application or publisher runs in this path.

`python3 tools/current_source.py --static` checks only current wiring, complete
assertion accounting and migration reuse readsets. It does not run or qualify the
Linux tools. A successful ordinary source event does not grant fleet, private,
package, release or deployment admission. The supervised external operator admits
the actual execution profile and observed required contexts from real evidence;
project-editable success JSON cannot authorize a protected operation.

[Current coverage](current-source-coverage.json) accounts for all116 original
commands and all37 original CI methods. Ten independent product/synthetic methods
are retained exactly; two release-document fixture cases retain the old guard
body with an explicit fixture-only binding. Old ancestry, current workflow,
phase-runner, historical live/publication and mixed fixture bindings have explicit
replacement or pending scopes. Original [coverage](verification-coverage.json)
and [Rust evidence](evidence-reuse.json) remain unchanged. Equality of the181-file
Rust and523-file retained-product readsets proves the recorded reuse condition;
changed product inputs invalidate reuse and require reviewed affected checks,
not an automatic replay of the48-job Rust matrix. The prior results retain their
original source, timestamps and limitations; static equality is no new Rust pass.

Actions/profile/current-context, protected source comparison, consumer review and
final package/version-collision gates remain external pending acceptance in
[verification status](verification-status.json). Privileged operations and new
GitHub distribution remain disabled. Ordinary same-repository and fork jobs
receive no production, signing, deployment, publisher or registered needle values.
