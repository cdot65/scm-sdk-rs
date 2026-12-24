# scm-sdk 0.12.0 release qualification

0.12.0 changes how one AI Gateway answer decodes. It contains a breaking change:

- **Workspaces of an integration** (#22):
  `GatewayIntegrationWorkspacesResponse.global_workspace_access` is
  `Patch<GatewayGlobalWorkspaceAccess>`, and so is its builder setter. An
  integration whose global workspace access is `null` or missing no longer fails
  the whole `get_workspaces` answer. Neither state means `enabled: false`.
  `workspaces` and `object` stay required. The `SCHEMA` of the model has a new
  value.

The [changelog](../../../CHANGELOG.md) has the full list. The
[registry receipt](registry.json) records the publication.

These are new qualification checks on one Linux x86-64 development host.
Historical private-material, fleet, and live-service receipts remain historical
and are not relabeled.

## What was checked

Candidate source commit `728e9f1b1a4a21cd0d4e666ec910c4365bebac09`, on
2026-12-23.

| Platform | Evidence | Result |
| --- | --- | --- |
| Linux x86-64 | Native. Clean package checks on Rust 1.99.0 and 1.89.0 ([1.99.0](package-qualification-1.99.0.json), [1.89.0](package-qualification-1.89.0.json)) | Pass |
| Cross targets | Compile-only (no native transports) on Rust 1.99.0 across `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `aarch64-apple-darwin`, and `x86_64-pc-windows-msvc` ([record](cross-targets.json)) | Pass |

Each clean package check packaged 332 files with identical file contents across
both toolchains: SHA-256
`ea7a034e5b2b48328677681a3cd6172a83a9e57f0a5ec3324a2f20e3f1930b85` (`1,633,747`
bytes) with Cargo 1.99.0 and
`05af475a76a71292651b135ac4bc9abf24291b2e0f7478976c1f7923dc2d6648` (`1,633,744`
bytes) with Cargo 1.89.0. An archive made from another commit, such as the merge
commit, has another checksum, because `.cargo_vcs_info.json` names the commit.
Compare the file contents then.

Also checked:

- **Publish workflow and registry verification.** Published to crates.io on
  2026-12-24 via `.forgejo/workflows/publish.yml`
  ([Run #39](https://git.cdot.io/cdot.io/scm-sdk-rs/actions/runs/39)) on
  annotated tag `v0.12.0` (`cb08d64707a35e90351e8f4d63f53ad3fa10ef80`). The
  downloaded `.crate` archive (`1,633,745` bytes, 332 files) matches the
  crates.io SHA-256 checksum
  `d6937647d38840ea41db6ee66eeba9353561d050a97265c9ffcbf12f608242ee` and matches
  the qualified package contents aside from `.cargo_vcs_info.json`, which names
  the merge commit ([registry receipt](registry.json)).
- **Rust matrix.** `scripts/check-rust-matrix.py` for `all` on 1.99.0 and 1.89.0
  (format, check, Clippy with `-D warnings`, tests, examples, and rustdoc with
  `-D warnings`). On each version, 687 tests and doctests passed, and then 12
  tests of the examples; none failed or was ignored. Rust inputs SHA-256
  `03ec964532e20a9a17d142d951c82f35e62c9a7eb7a97235296a05502f9ce153`. The full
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

After the candidate, only this directory changed. It is not in the package or
among the Rust inputs.

The Rust checks ran with `CARGO_INCREMENTAL=0`, at most two builds at a time, and
six build jobs and six test threads for each, to limit the load and the disk use
of the host.

## Not checked

- **The fixed call against the real service.** It was not part of this
  qualification. What was seen on a development tenant on 2026-12-23, with 0.11.0,
  is that the service sends `null` for the global workspace access of a new
  integration. Issue #22 also records a `null` for one of seven integrations, read
  on the same day. Both show what the service sends, not that 0.12.0 decodes it.
  The decoding in 0.12.0 is verified here only offline, with synthetic answers.
- Whether the service ever leaves the field out. That was not seen; accepting it
  is a precaution.
- The source generator check `tools/spec_adoption.py --check`, although #22 changed
  that generator. The npm tooling that it needs (`tools/node_modules`) is not
  prepared in this checkout, and its pinned input needs a login.
  `tools/test_spec_adoption.py` ended with an error for the same reason.
- Private-material admission.
- Native macOS ARM64, Linux ARM64, and Windows x86-64 execution (compile-only
  cross-target checks only).

## Known limitation

Unchanged since 0.10.0: the walks of security profiles, API keys, and
customer apps still take a page without its list for an empty page, so an
incomplete list can look complete.
