# scm-sdk 0.3.0 release qualification

The owner requested version 0.3.0 for the December 2026 specification adoption
on 2026-12-13. **0.3.0 is published**; see [Published artifact](#published-artifact).
The sections before it are the candidate record made before publication.

These are new manual checks on one Linux x86-64 development host. Old CI,
protected private-material, fleet and live-service receipts remain historical
and are not relabeled. No production comparison values, tenant stores or
credentials were used. Ordinary workflows and protected services were not
activated.

## What was checked

Source commit `6aa2646bd93f9df44cc9255c2459f227567ba9fb`, with a clean
repository before and after each run.

| Check | Rust 1.99.0 | Rust 1.89.0 |
| --- | --- | --- |
| `scripts/check-package.py --require-clean` | pass, [proof](package-qualification-1.99.0.json) | pass, [proof](package-qualification-1.89.0.json) |
| Library tests, no default features | 151 pass | 151 pass |
| Library tests, all features | 232 pass | 232 pass |
| Doctests, all features | 16 pass | 16 pass |
| Examples compile, all features | pass | pass |
| Seven offline examples run in the extracted archive | pass | pass |
| Separate consumer: 3,820 frozen export probes | pass | pass |
| Separate consumer: seven offline examples | pass | pass |
| Archive SHA-256 | `36f00d70db2a22ba597ec87343be14e05ba48f4e6dcc7e4d0f8987ed56b49880` | `adcd1ed959213feacdc635b8f4cc0c1791b24e09cde47344f08b6d2503cc3772` |

The two archives contain 175 files with identical contents. They differ only
in container metadata: Cargo 1.89.0 and 1.99.0 write different timestamps for
the files Cargo generates.

The new `spec_adoption` example is one of the seven. It calls one adopted
operation of each product family through a synthetic transport and asserts the
request that was sent, both inside the extracted archive and from the separate
consumer crate.

Also checked:

- **Publish dry run.** `cargo +1.99.0 publish -p scm-sdk --dry-run --locked`
  packaged, verified and stopped before upload
  ([output](publish-dry-run.txt)). Nothing was uploaded.
- **Registry state.** On 2026-12-13 crates.io listed 0.2.6 as the newest
  version and no 0.3.0. The remote had the tag `v0.2.6` and no `v0.3.0`. The
  published 0.2.6 archive was downloaded and matched its recorded SHA-256
  `382715ffd429bf4c4b02364131c6bd183775d29e127cc2f3049c56043ee203e6`.
- **Delta.** [Delta from published 0.2.6](delta-from-0.2.6.json): 28 files
  added, 44 changed, none removed, 103 unchanged.
- **Dependencies.** The lockfiles inherited from 0.2.6 failed cargo-audit:
  four RustSec advisories and four yanked packages, all reported after 0.2.6
  was published. They were updated and both lockfiles now pass with warnings
  denied ([audit record](dependency-audit.json),
  [dependency review](../../DEPENDENCIES.md#030-advisory-update)).
  `scripts/check-dependencies.py` then passed for the updated locks with the
  pinned cargo-audit 0.22.2 and cargo-deny 0.20.2: fresh RustSec audits of
  both lockfiles and the license, source and bans policy over all 206
  packages of the SDK graph ([receipt](dependency-policy.json)).
- **Repository checks.** The [local verification record](../../evidence/spec-adoption-2026-12/local-verification.json)
  lists the `scripts/check-rust.py` runs (format, check, Clippy with warnings
  denied, tests, examples, rustdoc) on the same Rust inputs.

## Not checked

- Only Linux x86-64 executed code. Other platforms were not run.
- Private-material admission and the 30 remaining contexts of the original
  48-context Rust matrix were not run. The ordinary CI job ran after this
  record was written; see below.
- No adopted operation has been exercised against a live tenant.

## Published artifact

[Registry verification](registry.json) establishes publication of scm-sdk 0.3.0
on 2026-12-13. The archive downloaded from crates.io is byte-identical to the
uploaded package, SHA-256
`427bf170a6d0c6d49589f19e1de0cb49c2f1e446d952d2da194b84d40fdb5164`, and the
registry reports the same checksum. The annotated Goshawks tag `v0.3.0` binds
source `4e6b0be9878e7fd646d8f35b86265e10df68d633`, the merge of the reviewed
pull request head `4b15e1db26c1e6f647a31890801d837b7f25c8ec`; the two have the
same tree.

[The final package](final-package-binding.json) was built from the merge commit
with Cargo 1.99.0. All 175 files match the qualified archives except
`.cargo_vcs_info.json`, which records the commit. [Publish output](publish.txt).

The ordinary CI workflow `Credential-free SDK qualification` passed as run 5 on
the reviewed head before the merge. It is a source check on an
operator-admitted one-shot runner, not fleet, private-material or package
admission.

## Platforms

Recorded after publication, from the tag `v0.3.0`: the [platform record](platforms.json).
macOS ARM64 passed natively (six check contexts and both clean package checks),
and the Rust 1.99.0 archive built on the Mac is byte-identical to the published
crate. The Windows MSVC target was compile-checked only.
