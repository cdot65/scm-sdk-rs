# scm-sdk 0.13.1 release qualification

0.13.1 reads an error answer in the `_errors` form, which the frozen SCM
specifications document for the configuration and operations services (#46). It
contains no breaking change:

- `Error::service_code` is the code of the first entry, and `Error::request_id` is
  `_request_id` if no response header gave an ID.
- `Error::problem` has the message of the first entry as its detail, if it is exactly
  one of the messages in the frozen specifications. Any other message is withheld.
  `details` and `help` are never retained.
- An answer that has a key of another error form is read as before.

The [changelog](../../../CHANGELOG.md) has the full list. The
[registry receipt](registry.json) records the publication.

These are new qualification checks on one Linux x86-64 development host.
Historical private-material, fleet, and live-service receipts remain historical
and are not relabeled.

## What was checked

Candidate source commit `3dcff470abc54fbcec6886b16bcf75b4ac435c65`, on
2026-12-25.

| Platform | Evidence | Result |
| --- | --- | --- |
| Linux x86-64 | Native. Clean package checks on Rust 1.99.0 and 1.89.0 ([1.99.0](package-qualification-1.99.0.json), [1.89.0](package-qualification-1.89.0.json)) | Pass |
| Cross targets | Compile-only (no native transports) on Rust 1.99.0 across `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `aarch64-apple-darwin`, and `x86_64-pc-windows-msvc` ([record](cross-targets.json)) | Pass |

Each clean package check packaged 332 files with identical file contents across
both toolchains: SHA-256
`c41cf3ec1c52324971057463542a39f84c1aad4d15f6ba62334b5982a0038c92` (`1,637,884`
bytes) with Cargo 1.99.0 and
`9e353b2c3c46154def3158e958111a1e379548917347080e4caabb99734bbe5f` (`1,637,882`
bytes) with Cargo 1.89.0. An archive made from another commit, such as the merge
commit, has another checksum, because `.cargo_vcs_info.json` names the commit.
Compare the file contents then.

Also checked:

- **Publish workflow and registry verification.** Published to crates.io on
  2026-12-25 via `.forgejo/workflows/publish.yml`
  ([Run #56](https://git.cdot.io/cdot.io/scm-sdk-rs/actions/runs/56)) on
  annotated tag `v0.13.1` (`efdb47f2911547ed5beaf3d299c75c9882b8d53b`). The
  downloaded `.crate` archive (`1,637,884` bytes, 332 files) matches the
  crates.io SHA-256 checksum
  `07bff8fb0d9ad6443ae751e3b7dd20a62dfa0621889b5205adb3061168375d3b` and matches
  the qualified package contents aside from `.cargo_vcs_info.json`, which names
  the merge commit ([registry receipt](registry.json)).
- **Rust matrix.** `scripts/check-rust-matrix.py` for `all` on 1.99.0 and 1.89.0
  (format, check, Clippy with `-D warnings`, tests, examples, and rustdoc with
  `-D warnings`). On each version, 703 tests and doctests passed, and then 12
  tests of the examples; none failed or was ignored. Rust inputs SHA-256
  `c510789d1b0c657500ae9bd62ab6aa8deddd465500ef1985499ea51050652f73`. The full
  receipts are not kept in Git.
- **Publish dry run.** `cargo +1.99.0 publish -p scm-sdk --dry-run --locked`
  packaged 332 files (17.6 MiB uncompressed / 1.6 MiB compressed), compiled the
  package, and stopped before upload ([output](publish-dry-run.txt)).
- **Readset and static checks.** `tools/current_readset.py --check`,
  `tools/current_source.py --static`, `tools/generate_scm_models.py --all --check`,
  `tools/verify_gateway_bindings.py --check`, `tools/test_current_source.py`
  (36 tests), and `tools/test_ci.py -k CurrentCiContractTests` (7 tests) pass, on
  Python 3.14.7 and Node 22.23.2. `tools/test_bootstrap_reference.py` (11 tests)
  and `tools/test_bootstrap_tooling.py` (14 tests) pass too.

The records of the cross targets and of the dry run do not name a commit. Both checks ran
on the clean candidate, right after the package checks.

After the candidate, only this directory and the wording of the changelog and of
`docs/ERRORS.md` changed. None of them is in the package or among the Rust inputs.

The Rust checks ran with `CARGO_INCREMENTAL=0`, at most two builds at a time, and
six build jobs and six test threads for each, to limit the load and the disk use
of the host.

## Not checked

- **The form of a real refusal.** Nobody has seen the body of a real refusal of
  Strata. It is therefore not proven that refusals have the `_errors` form. The form
  comes from the frozen specifications, and the answers in the tests are invented. If
  real refusals have another form, 0.13.1 gives no more than 0.13.0 did.
- **The real service.** Nothing was tried against it as part of this qualification.
- The source generator check `tools/spec_adoption.py --check`. It needs npm tooling
  (`tools/node_modules`) that is not prepared in this checkout. That generator did
  not change since 0.13.0.
- Private-material admission.
- Native macOS ARM64, Linux ARM64, and Windows x86-64 execution (compile-only
  cross-target checks only).

## Known limitations

- An answer with a key of another error form, even with the value `null`, is not read
  as `_errors`. See
  [The `_errors` form of SCM](../../ERRORS.md#the-_errors-form-of-scm).
- Unchanged since 0.10.0: the walks of security profiles, API keys, and
  customer apps still take a page without its list for an empty page, so an
  incomplete list can look complete.
