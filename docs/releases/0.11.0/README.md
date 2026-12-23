# scm-sdk 0.11.0 release qualification

0.11.0 changes how AIRS scan and AgentGuard answers decode, and adds one custom
topic operation. It contains breaking changes:

- **AgentGuard scans** (#12): `AgentGuardScan.fingerprint` and `artifact_type`
  are `Nullable<String>`, so one scan with a null in them no longer fails the
  whole `list_scans` answer.
- **Scan results** (#16): `ScanResponse.timeout`, `error`, and `errors` are
  `Optional`, and `ScanIdResult.result` is `Patch<ScanResponse>`. A result
  without the three fields decodes, and so does a `null` or empty `result`.
- **Fields sent twice** (#17): on a client with scan authentication, `Scanner`,
  `send_json`, and `send_optional_json` fail with `ErrorKind::Decode` if a
  successful answer has the same field twice in one JSON object. Before, the last
  field won.
- **Latest topics** (#18): new `TopicsClient::list_latest_by_id`. With
  `RequestOptions::without_response_defaults()`, a topic walk fails on a page
  that lacks `custom_topics`.

The [changelog](../../../CHANGELOG.md) has the full list. The
[registry receipt](registry.json) records the publication.

These are new qualification checks on one Linux x86-64 development host.
Historical private-material, fleet, and live-service receipts remain historical
and are not relabeled.

## What was checked

Candidate source commit `3dc700ff1846032a6c3e475bfc67050492e872b0`, on
2026-12-23.

| Platform | Evidence | Result |
| --- | --- | --- |
| Linux x86-64 | Native. Clean package checks on Rust 1.99.0 and 1.89.0 ([1.99.0](package-qualification-1.99.0.json), [1.89.0](package-qualification-1.89.0.json)) | Pass |
| Cross targets | Compile-only (no native transports) on Rust 1.99.0 across `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `aarch64-apple-darwin`, and `x86_64-pc-windows-msvc` ([record](cross-targets.json)) | Pass |

Each clean package check packaged 332 files with identical file contents across
both toolchains: SHA-256
`49dfff56b14daf57e2b027295f0d1046c3470cb0cdb630f338fd6026585d0b9d` (`1,633,366`
bytes) with Cargo 1.99.0 and
`c65b07352b70c79dafc261d8ee6f6b1def72df2baccda85a833c61765a1d10c1` (`1,633,368`
bytes) with Cargo 1.89.0. An archive made from another commit, such as the merge
commit, has another checksum, because `.cargo_vcs_info.json` names the commit.
Compare the file contents then.

Also checked:

- **Publish workflow and registry verification.** Published to crates.io on
  2026-12-23 via `.forgejo/workflows/publish.yml`
  ([Run #31](https://git.cdot.io/cdot.io/scm-sdk-rs/actions/runs/31)) on
  annotated tag `v0.11.0` (`c87c81ee30d159a280be303dc0bab543a11d0a06`). The
  downloaded `.crate` archive (`1,633,368` bytes, 332 files) matches the
  crates.io SHA-256 checksum
  `b2c35c75d53d194efcb6c101ea799772ab5313aa2eca0d52ca8e207714311ebd` and matches
  the qualified package contents aside from `.cargo_vcs_info.json`, which names
  the merge commit ([registry receipt](registry.json)).
- **Rust matrix.** `scripts/check-rust-matrix.py` for `all` on 1.99.0 and 1.89.0
  (format, check, Clippy with `-D warnings`, tests, examples, and rustdoc with
  `-D warnings`). On each version, 682 tests and doctests passed, and then 12
  tests of the examples; none failed or was ignored. Rust inputs SHA-256
  `6d506356f9d29a0485a3d054c9de89b71d91ee7a7e2a5095b81901e260d55e3a`. The full
  receipts are not kept in Git.
- **Publish dry run.** `cargo +1.99.0 publish -p scm-sdk --dry-run --locked`
  packaged 332 files (17.6 MiB uncompressed / 1.6 MiB compressed), compiled the
  package, and stopped before upload ([output](publish-dry-run.txt)).
- **Readset and static checks.** `tools/current_readset.py --check`,
  `tools/current_source.py --static`, `tools/generate_scm_models.py --all --check`,
  `tools/test_current_source.py` (36 tests), and
  `tools/test_ci.py -k CurrentCiContractTests` (7 tests) pass, on Python 3.14.7
  and Node 22.23.2. `tools/test_bootstrap_reference.py` (11 tests) and
  `tools/test_bootstrap_tooling.py` (14 tests, 1 skipped) pass too.

After the candidate, only `CHANGELOG.md` and this directory changed. Neither is
in the package or among the Rust inputs.

The Rust checks ran with `CARGO_INCREMENTAL=0`, six build jobs, and six test
threads, to limit the load and the disk use of the host.

## Not checked

- **The real service.** Nothing in this release was tried against it with a
  result. The one attempt to read the AgentGuard lists on a development tenant,
  with the merged fix, was refused with HTTP 403 for every route, so it proves
  nothing. It was not part of this qualification, and no receipt of it is kept
  here. All behavior above is verified only offline, with synthetic answers.
- Whether the service sends `null` or `{}` for an unfinished scan result, a null
  `artifact_type` on the AgentGuard route, a field twice, or a topic page without
  `custom_topics`. These are assumptions or precautions, not observations.
- The source generator check `tools/spec_adoption.py --check`. The npm tooling
  that it needs (`tools/node_modules`) is not prepared in this checkout.
  `tools/test_spec_adoption.py` ended with an error for the same reason.
- Private-material admission.
- Native macOS ARM64, Linux ARM64, and Windows x86-64 execution (compile-only
  cross-target checks only).

## Known limitation

Unchanged since 0.10.0: the walks of security profiles, API keys, and
customer apps still take a page without its list for an empty page, so an
incomplete list can look complete. #18 changed this for custom topics only.
