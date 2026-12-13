# scm-sdk 0.4.0 release qualification

0.4.0 splits the generated models by product family. **0.4.0 is published**;
see [Published artifact](#published-artifact). The sections before it are the
candidate record made before publication.

These are new manual checks on development hosts. Old CI, protected
private-material, fleet and live-service receipts remain historical and are not
relabeled. No production comparison values, tenant stores or credentials were
used.

## What changed

- `src/models/generated.rs` was one 6.8 MB file. It is now a short root plus 20
  parts under `src/models/generated/`, the largest 0.66 MB.
- A part compiles only under its family's `models-*` feature. `models` still
  enables every family. A product feature now enables only its own family,
  which is the breaking change.
- Every one of the 186,745 lines of the 0.3.0 file is present in the parts.
  The only added lines are the per-part headers.
- [Build timing](build-timing.json), rebuilding only this crate in the debug
  profile on one 32-core Linux host:

| Features | 0.3.0 | 0.4.0 |
| --- | --- | --- |
| `scan` | 10.0 s | 0.7 s |
| `dlp` | 10.1 s | 0.9 s |
| `red-team` | 10.1 s | 2.4 s |
| `gateway` | 10.3 s | 5.9 s |
| all features | 15.0 s | 11.2 s |

## What was checked

Source commit `a10faff7e9c309c0589e22dc9373f7211d21ff58`.

| Platform | Evidence | Result |
| --- | --- | --- |
| Linux x86-64 | Native. Clean package checks on Rust 1.99.0 and 1.89.0 ([1.99.0](package-qualification-1.99.0.json), [1.89.0](package-qualification-1.89.0.json)) and [24 check contexts](local-verification.json) | Pass |
| macOS ARM64 | Native. Six check contexts and both clean package checks, from a fresh clone | Pass; archives byte-identical to Linux |
| Windows x86-64 (MSVC) | Native, Windows Server 2022. `cargo test` with all, default and no features on Rust 1.99.0, all features on 1.89.0, plus Clippy and the offline example | Pass: 591 tests with all features on each toolchain |
| Windows x86-64 (GNU) | Windows executables run under Wine: 37 test programs, 559 tests | Pass |

[Platform record](platforms.json) has the per-run detail and what each kind of
evidence does and does not show.

Each clean package check ran 151 library tests with no default features, 232
with all features, 16 doctests, seven offline examples inside the extracted
archive, the frozen export probes from a separate consumer crate, and the same
seven examples from that consumer. The archives from the two toolchains contain
195 files with identical contents: SHA-256
`5e66e17ac600fadac5cee5252d18eac44089eec6066433fd29d65cd5eb4f2cf8` with Cargo
1.99.0 and `1e1b28819076e1bbbf5503833e516d62c6282f52061eb025a1f477624346b6ed`
with Cargo 1.89.0.

Also checked:

- **Dependencies.** `scripts/check-dependencies.py` passes with the pinned
  cargo-audit 0.22.2 and cargo-deny 0.20.2 ([receipt](dependency-policy.json)).
  No dependency changed since 0.3.0.
- **Cross targets.** `scripts/check-cross.py` passes for all four targets
  ([record](cross-targets.json)).
- **Publish dry run.** Packaged, verified and stopped before upload
  ([output](publish-dry-run.txt)).
- **Delta.** [Delta from published 0.3.0](delta-from-0.3.0.json): 20 files
  added, 25 changed, none removed, 150 unchanged.
- **Repository tests.** 592 Rust tests pass with all features, as in 0.3.0.
  Single-product runs execute fewer tests than before because they no longer
  compile other products' models; those tests still run under `models` and
  all features.

## Not checked

- Private-material admission and live tenants.
- On Windows, `scripts/check-rust.py` and `scripts/check-package.py` were not
  run because the host has no Git or Python; `cargo` was run directly, without
  the rustfmt and rustdoc steps.

## Published artifact

[Registry verification](registry.json) establishes publication of scm-sdk 0.4.0
on 2026-12-13. The archive downloaded from crates.io is byte-identical to the
uploaded package, SHA-256
`302f72884197de2869b16e4059a5dd2b9a2e16d0bb22f6aacf8003f04473c80c`, and the
registry reports the same checksum. The annotated Goshawks tag `v0.4.0` binds
source `ebbea290c26b004e2127633c29832dbd5a2330eb`, the merge of the reviewed
pull request head `7ab33ca33aa72c1b9793bccd4cd284e6f7fb008d`; the two have the
same tree.

[The final package](final-package-binding.json) was built from the merge commit
with Cargo 1.99.0. All 195 files match the qualified archives except
`.cargo_vcs_info.json`, which records the commit. [Publish output](publish.txt).

The ordinary CI workflow `Credential-free SDK qualification` passed on the
reviewed head before the merge.
