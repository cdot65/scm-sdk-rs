# Current source checks and admission

The source candidate declares one manual ordinary `contracts-and-package` job in
`.forgejo/workflows/ci.yml`. It calls the supported instance-relative shared Node
workflow at full infrastructure commit
`edd4a0fb8006765d0e227b055636c8d2aceab8ed`. The wrapper is read-only and accepts only `workflow_dispatch`. Its existing
concurrency contract is retained; the supervised operator starts one selected
SDK attempt at a time and resolves it before a further dispatch. Its
project entrypoint is checksum-bound. The original CI source is retained verbatim
at `docs/ci-source/test_ci.py.original`; no fake native or old workflow is supplied
just to satisfy an obsolete import.

The common action runtime remains Node20.20.2. The project check uses Node22.23.2;
its Node wrapper launches the fixed stock Python3.10 loader with a fresh empty
HOME, controlled PATH and no inherited credentials or import/config injection.
`tools/current_source.py` verifies four exact preloaded input manifests and bytes:
frozen TypeScript source, the original-lock npm capsule, Python3.14.7 Linux AMD64
and the notice-preserving uv0.13.1 capsule. It accepts no network or old-owner
fallback. Required inputs live under `/inputs/<package>/<file>`, supplied by
the trusted init reader; that reader credential is not supplied to project code.
The qualified Pod mounts that same input volume read-only at `/inputs` in the
workload. The Node caller passes exactly that directory to the loader; it does
not create an alias or search an alternate path.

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

The imported source retains its accepted external protected-source proof and
original bindings; unchanged source fixtures do not acquire a new private scan
gate from this workflow change. Actions/profile/current-context, consumer review
and final package/version-collision gates remain external pending acceptance in
[verification status](verification-status.json). Privileged operations and new
GitHub distribution remain disabled. Ordinary same-repository and fork jobs
receive no production, signing, deployment, publisher or registered needle values.


## Current product readset

Product changes after the source reset (the 0.2.6 diagnostics release, then
the December 2026 specification adoption) changed Rust and contract inputs, so
the original migration readset no longer describes the source. From 0.2.6 until
the adoption, the static check refused `main`. `docs/current-source-policy.json`
and `docs/evidence-reuse.json` are kept byte-identical as historical records and
are still hash-checked.

`python3 tools/current_source.py --static` now compares the checkout with
`docs/current-source-readset.json`, which is pinned by `CURRENT_READSET_SHA` in
that tool. It still refuses any changed, added or missing file under `crates/`
and `contracts/`. It recomputes from the two documents whether the 48 original
Linux Rust results can be reused and reports `rust_original_results_reusable`.
For this source the answer is false: the results remain a record of the selected
original source only.

`python3 tools/current_readset.py` is the only writer of the readset and never
runs in CI. After a reviewed product change, run it and copy the printed digest
into `CURRENT_READSET_SHA`. The affected local checks for the current change are
summarized in `docs/evidence/spec-adoption-2026-12/local-verification.json`. They
are not fleet, package, release, private-material or live-service acceptance.

## Initial supervised manual adoption

This workflow retains the existing declared job name `contracts-and-package` for
status-context continuity. Its executable scope is the seven genuine offline
source checks described above; the job name does not claim a Cargo package was
built or accepted. The Node entrypoint, runtime preparation, subprocess cleanup,
input manifests, checks and all product/readset/fixture bytes are unchanged.
The workflow-template binding and its exact-trigger test change together, so
`current_source.py --static` still refuses any unexpected active workflow.

The selected reusable workflow is pinned to the qualified infrastructure commit
`edd4a0fb8006765d0e227b055636c8d2aceab8ed`. Its workflow bytes are identical to
the previously pinned revision: action Node20.20.2, separate project Node22.23.2,
checksum-bound project script, checkout/action pins and five-minute job limit
remain unchanged. The four trusted-init inputs total 174,355,038 bytes; each fits
the ordinary profile's 128MiB limit and the set fits its 768MiB limit. Exact
manifests are also catalogued in `goshawks.io/build-infrastructure/inputs/`.

The trusted external operator must admit the exact SDK repository/source,
workflow/run/attempt/job handle, current fleet enforcement and those four input
manifest hashes, retire the init-only reader after successful preload, collect
the genuine task/runtime result, then prove owned cleanup. Project code receives
no reader, registration needle, signing or publishing credential. Use the
existing qualified operator; this change supplies no daemon or automatic queue
consumer. Keep Actions disabled until the reviewed manual qualification is ready.
Bind the actual expanded SDK status context from that run before making it a
required check or considering later automation. No new PR or cancellation
qualification is claimed by a source-only manual workflow proposal.

The prior accepted seven-command cold and warm runtime/input/source results retain their original
bytes, times and narrower scope. The new affected boundary is the SDK's real
Forgejo shared-workflow call and exact-task lifecycle. It needs that manual
consumer qualification, not a replay of the unrelated 48-job Rust matrix,
historical live-service suites, native applications or P09/P10 gates. Rust
format/lint/feature tests remain selected by actual Rust/dependency changes;
Cargo package/version/publication and protected/native consumers remain separate.


The negative source-copy test excludes `.fleet`, the shared job's ephemeral
scratch/evidence directory, when building its deliberately mutated fixture.
With the qualified caller, TMPDIR is nested below `.fleet/node-scratch`; copying
that directory would traverse the test's own destination. Checked source files
remain in the copy, and the test still modifies the library and workspace inputs
and requires the strict reuse checker to reject both changes.
