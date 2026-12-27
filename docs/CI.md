# Continuous Integration, Workflows, and Source Checks

## Active `cdot.io/scm-sdk-rs` workflows

`cdot.io/scm-sdk-rs` runs two Forgejo Actions workflows on its dedicated
repository-scoped runner (`runs-on: scm-sdk-rs`: `enterprise-scm-sdk-rs` on the
maintainer's workstation, two jobs at once, each with up to 6 CPUs and 12 GB of
memory), plus the GitHub Pages deploy workflow on the `docs/scm-github-pages`
branch. Jobs, including the publish job, wait while that machine is off or
asleep. The runner's setup is in `guests/rust-ci` of `cdot/proxmox`.

- **`.forgejo/workflows/ci.yml` (`SCM SDK CI`)** — runs on `push` to `main`,
  `pull_request` targeting `main`, and `workflow_dispatch` with
  `permissions: contents: read` and no secrets:
  1. `static-checks`: installs pinned Node `22.23.2`, `uv 0.13.1`, and Python
     `3.14.7`, then runs `tools/current_readset.py --check`,
     `tools/current_source.py --static`, and Python tooling/workflow unit tests.
  2. `rust-1.99.0`: installs pinned Rust `1.99.0` (`rustfmt`, `clippy`) and the
     four cross-compile targets, then runs `cargo fmt --check`, minimal build,
     Clippy (`-D warnings`) on default and all features, workspace tests,
     `cargo doc` (`-D warnings`), `scripts/check-cross.py`, and
     `cargo +1.99.0 publish -p scm-sdk --dry-run --locked`.
  3. `rust-msrv-1.89.0`: installs pinned MSRV Rust `1.89.0`, then checks minimal
     and all-features builds and runs library unit tests.
- **`.forgejo/workflows/publish.yml` (`Publish scm-sdk to crates.io`)** — runs
  on `v*` tag pushes or manual `workflow_dispatch` (`dry_run` defaults to
  `true`). Verifies `v<ver>` matches `crates/scm-sdk/Cargo.toml`, runs readset,
  fmt, Clippy, tests, and `cargo publish --dry-run --locked`, and publishes with
  `CARGO_REGISTRY_TOKEN` only on a `v*` tag or explicit `dry_run: false`.
- **GitHub Pages (`.github/workflows/docs-deploy.yml` on `docs/scm-github-pages`)**
  — mirrored automatically to `cdot65/scm-sdk-rs`, where GitHub Actions builds
  `docs-site/` and deploys to `https://cdot65.github.io/scm-sdk-rs/`.
- **Dropped legacy workflow:** `.forgejo/workflows/native-platforms.yml` from
  `archive/cdot-v0.2.5` targeted `linux-arm64`, `macos-arm64`, and
  `windows-amd64` runners not present on `cdot.io`; cross-target compile
  qualification runs in `ci.yml` via `scripts/check-cross.py`.

## Offline reference checks & product readset

The original CI source is retained verbatim at
`docs/ci-source/test_ci.py.original`; no fake native or old workflow is supplied
just to satisfy an obsolete import.

`tools/current_source.py` verifies four exact preloaded input manifests and bytes:
frozen TypeScript source, the original-lock npm capsule, Python3.14.7 Linux AMD64
and the notice-preserving uv0.13.1 capsule. It accepts no network or old-owner
fallback. Required inputs live under `/inputs/<package>/<file>` when running the
offline `tools/check-source.cjs` loader.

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
assertion accounting, active workflow invariants, and product readsets. It does
not run or qualify the offline Linux input loader or grant fleet, private,
package, release or deployment admission.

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

## Historical supervised migration notes

Prior to consolidation into `cdot.io/scm-sdk-rs`, the repository used a manual
shared Node workflow (`contracts-and-package`) backed by four preloaded input
archives totaling 174,355,038 bytes hosted in the `goshawks.io` generic package
registry. The negative source-copy test still excludes `.fleet` when building
its deliberately mutated fixture, and `tools/current_source.py --static` still
rejects any unreviewed change to `crates/`, `contracts/`, `Cargo.toml`, or
`.forgejo/workflows/`.
