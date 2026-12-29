# Development

`crates/scm-sdk` is the async Rust library. `contracts/` contains current public
contracts, licensed frozen source/fixture provenance and generated model/export
ledgers. `tools/` owns development-only Python/TypeScript generation and contract
checks; `scripts/` owns Rust/package tooling. Applications consuming the published
crate need Cargo and their own async runtime, not Node or Python.

Preserve Cargo.lock, tools/package-lock.json and current pins: Rust 1.89.0/1.99.0,
Node 22.23.2, Python 3.14.7 and uv 0.13.1. The bootstrap supports Python 3.12 or
newer for local tooling, while the qualified fleet must exercise the exact profile.
Do not silently substitute another toolchain or newer upstream source.

A trusted ordinary-job preparation step obtains the exact read-only input named
in `contracts/inputs/typescript-reference.json` from the `goshawks.io` generic
registry. Preload `source.tar.gz` outside the checkout, then run:

```sh
python3 tools/bootstrap_reference.py --input-archive /approved/input/source.tar.gz --verify-only
python3 tools/bootstrap_reference.py --input-archive /approved/input/source.tar.gz --tooling-capsule /approved/input/capsule.tar.gz
python3 -m unittest discover -s tools -p test_bootstrap_reference.py -v
python3 -m unittest discover -s tools -p test_bootstrap_tooling.py -v
python3 tools/verify-contracts.py
```

`SCM_SDK_REFERENCE_ARCHIVE` can supply the source archive path;
`SCM_SDK_NPM_CAPSULE` supplies the tooling capsule. Normal preparation requires
both exact preloaded inputs; `--verify-only` verifies source without tooling.
It is required even when `.local/typescript` exists: every invocation checks the
preloaded size/SHA-256, safe extraction and complete cached file identity before
using the frozen source. A failed proof never installs partial source or overwrites
a changed cache. `--verify-only` skips npm installation; the ordinary path installs
the committed tools lock with scripts/audit disabled and links its owned modules.
There is no old-owner Git/HTTP or registry fallback. Missing inputs fail closed. The original
TypeScript commit stays historical provenance; no ancestors are imported.

Choose Rust formatting, check/lint/test feature selections from actual changes.
To run several `scripts/check-rust.py` contexts side by side, each in its own
target directory, use the matrix runner. It skips contexts whose receipt already
passed for the current Rust inputs:

```sh
python3 scripts/check-rust-matrix.py --jobs 4 1.99.0:all 1.89.0:all 1.99.0:gateway 1.99.0:dlp
```

The generated models live in `crates/scm-sdk/src/models/generated/`, one part per
product family, and each part compiles only under that family's `models-*`
feature. A single-product check therefore compiles only that product's models.
Run focused generator regressions when their contracts change. Read the maintained
product guides (`FOUNDATION.md`, `CONFIGURATION.md`, `SECURITY.md`, `VALIDATION.md`
and product-plane guides) before changing public behavior. Retain all licensed
source notices and required license-exclusion evidence. New dependency upgrades
need their own reviewed inputs and affected verification.

The Strata and Prisma Access models come from the frozen `pan-scm-sdk 0.15.1` schemas
through `tools/generate_scm_models.py`. Where the service or the vendor's specification
differs, add a correction with its reason, source and basis to
`contracts/pan-scm-sdk-corrections.json`; never edit the schemas or the generated files.
A correction that does not fit the frozen schema fails the generator. Then run:

```sh
python3 tools/generate_scm_models.py --all
python3 tools/generate_scm_models.py --all --check
python3 -m unittest discover -s tools -p test_generate_scm_models.py -v
```

Historical phase suites remain source material but are disabled for admission in
this new history. [Coverage](verification-coverage.json) keeps their assertions
visible; [status](verification-status.json) lists blockers. Follow [PHASES.md](PHASES.md)
for risk-based selection and honest evidence reuse. No local tooling check proves
new-fleet, live-service or release acceptance. Keep credentials outside Git and
log only sanitized identifiers/outcomes.

The retained npm lock keeps all original URLs, including three Verdaccio tarballs.
Generation1's local network failure remains historical evidence. The published
`contracts/inputs/npm-tooling.json` capsule preserves all 49 exact tarballs, SHA512
integrities, notices and provenance. `bootstrap_reference.py` delegates to the
fixed internal `bootstrap_tooling.py`; no JSON recipe string is executed.

The helper proves outer SHA/size, canonical safe extraction, every original
package/lock/notice binding and exact Node22.23.2/npm10.9.8 before consuming tooling.
It creates an empty temporary HOME and scratch cache, uses `/dev/null` as user
config plus a distinct empty global config (npm rejects loading `/dev/null` twice),
and runs only fixed `cache add` and `ci` argv with `--offline --ignore-scripts
--no-audit --no-fund`. No inherited credentials, project `.npmrc`, persistent
global cache or direct Verdaccio access is used. It installs in owned scratch
space and replaces generated `tools/node_modules` only after successful proof;
failed preparation preserves existing modules. An owned tooling link is then
created in the verified frozen source. If both the final move and its rollback
fail, the previous generated modules remain in `tools/.npm-recovery-*/node_modules`
outside disposable staging for operator recovery; preparation reports failure.

Actual entrypoint integration passed locally on the exact pinned runtimes. This
proves affected input/tooling behavior, not new-fleet or protected acceptance.
Private material is governed separately by [the protected operator boundary](PRIVATE_MATERIAL_ADMISSION.md).

## New current-source interface

Use `python3 tools/current_source.py --static` for local source/wiring consistency.
The default `tools/check-source.cjs` entrypoint is restricted to the admitted Linux
AMD64 Node22 profile at `/opt/goshawks/node-project/bin/node`; it preloads all four
exact input packets, stages Python3.14.7/uv0.13.1 in an owned temporary directory,
and executes bounded offline checks. See [CI](CI.md) for the exact scope and input
paths. The Python distribution requires a case-sensitive filesystem; preserve its
original case-distinct paths. Mac stream/data checks do not qualify Linux execution.

The original CI/product fixtures are separated from old history/workflow imports.
Run `python3 -m unittest discover -s tools -p test_ci.py -v` and the focused
`test_current_source.py` suite on the exact local development Python/Node pins.
These tests perform synthetic process/Git fixtures and data validation, without
compiling Rust or performing live/private/release operations. Full process-group
execution of the source suite requires Linux: the leader remains unreaped until
group cleanup, and macOS can refuse a signal to a zombie-only group with `EPERM`.
That error remains a refusal because it cannot establish that no live descendant
was denied the signal. Local Mac lifecycle/data results remain narrower evidence.
The old complete
CI suite remains verbatim as inactive source, with every method dispositioned in
[current coverage](current-source-coverage.json). Original phase and publication
bindings remain unadmitted rather than supplied synthetic current evidence.
