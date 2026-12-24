# scm-sdk 0.13.0 release qualification

0.13.0 changes how two AI Gateway answers decode. It contains breaking changes:

- **Guardrail fields that nobody set** (#30): `async`, `sequential` and `deny` of
  `GatewayGuardrailDetailActions` and `is_enabled` of
  `GatewayGuardrailDetailChecksItem` are `Optional<bool>`, and so are their builder
  setters. A guardrail without them no longer fails `AIGatewayGuardrailsClient::get`.
  `Optional::Unset` means neither `false` nor `true`. `actions` and `checks` stay
  required, and `null` in one of the four fields still fails. The `SCHEMA` of three
  models has a new value.
- **Unknown events of a responses stream** (#23):
  `RuntimeClient::create_response_stream` yields
  `GatewayInferenceResponseStreamEvent::Unknown` for an event type that the SDK does
  not know, and goes on. Before, the stream ended with `ErrorKind::Decode`. An
  unknown event is never the end of the answer. An event of a known type that does
  not fit its schema still ends the stream with an error.

The [changelog](../../../CHANGELOG.md) has the full list. The
[registry receipt](registry.json) records the publication.

These are new qualification checks on one Linux x86-64 development host.
Historical private-material, fleet, and live-service receipts remain historical
and are not relabeled.

## What was checked

Candidate source commit `1729d102cce58245fcffda325711ebb47f303ad2`, on
2026-12-24.

| Platform | Evidence | Result |
| --- | --- | --- |
| Linux x86-64 | Native. Clean package checks on Rust 1.99.0 and 1.89.0 ([1.99.0](package-qualification-1.99.0.json), [1.89.0](package-qualification-1.89.0.json)) | Pass |
| Cross targets | Compile-only (no native transports) on Rust 1.99.0 across `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `aarch64-apple-darwin`, and `x86_64-pc-windows-msvc` ([record](cross-targets.json)) | Pass |

Each clean package check packaged 332 files with identical file contents across
both toolchains: SHA-256
`d6606c6c6880c9b26482a3d8ae06d5d61009aa3d136a6f1a5c53511839c368a4` (`1,636,507`
bytes) with Cargo 1.99.0 and
`a65eee9892110ba325e661f120d747bccc6790c5e3c09a6b31f5079b9f8c4128` (`1,636,506`
bytes) with Cargo 1.89.0. An archive made from another commit, such as the merge
commit, has another checksum, because `.cargo_vcs_info.json` names the commit.
Compare the file contents then.

Also checked:

- **Publish workflow and registry verification.** Published to crates.io on
  2026-12-24 via `.forgejo/workflows/publish.yml`
  ([Run #46](https://git.cdot.io/cdot.io/scm-sdk-rs/actions/runs/46)) on
  annotated tag `v0.13.0` (`feeaa1758b79d43eca1497e07152c8d186e40205`). The
  downloaded `.crate` archive (`1,636,514` bytes, 332 files) matches the
  crates.io SHA-256 checksum
  `94b83a302cf8873d079b4ef57e2284c5f0ae54218c3bd82e6f61759a38ef9ba5` and matches
  the qualified package contents aside from `.cargo_vcs_info.json`, which names
  the merge commit ([registry receipt](registry.json)).
- **Rust matrix.** `scripts/check-rust-matrix.py` for `all` on 1.99.0 and 1.89.0
  (format, check, Clippy with `-D warnings`, tests, examples, and rustdoc with
  `-D warnings`). On each version, 700 tests and doctests passed, and then 12
  tests of the examples; none failed or was ignored. Rust inputs SHA-256
  `63e7ec1d3c6fdcf7b4cdd7f9cf34f2ec02540ba6510e1c46073c308f0cfc02d9`. The full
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

After the candidate, only this directory and one entry of the changelog, about the
diagnostics of the raw SSE types, changed. Neither is in the package or among the
Rust inputs.

The Rust checks ran with `CARGO_INCREMENTAL=0`, at most two builds at a time, and
six build jobs and six test threads for each, to limit the load and the disk use
of the host.

## Not checked

- **The fixed calls against the real service.** Neither was tried as part of this
  qualification. The decoding in 0.13.0 is verified here only offline, with
  synthetic answers.
- **What the service sends for a guardrail.** An answer without `async`,
  `sequential` and `is_enabled` was seen on a development tenant on 2026-12-23, with
  0.12.0 or earlier. It shows what the service sends, not that 0.13.0 decodes it.
  A missing `deny` was never seen; accepting it is a precaution.
- **An unknown event in a real stream.** It was never seen. The unknown events in
  the tests are invented.
- The source generator check `tools/spec_adoption.py --check`, although #23 and #30
  changed that generator. It fails to start here, because the npm tooling that it
  needs (`tools/node_modules`) is not prepared in this checkout. For the same reason
  the `AdoptionTests` class of `tools/test_spec_adoption.py` ended with an error in
  its setup; the 11 other tests of that file pass.
- Private-material admission.
- Native macOS ARM64, Linux ARM64, and Windows x86-64 execution (compile-only
  cross-target checks only).

## Known limitations

- Only the event type of a responses stream is open. A new item type inside a known
  event still fails, as it does in `create_response`. See
  [Unknown events of a responses stream](../../GATEWAY_RUNTIME.md#unknown-events-of-a-responses-stream).
- Unchanged since 0.10.0: the walks of security profiles, API keys, and
  customer apps still take a page without its list for an empty page, so an
  incomplete list can look complete.
