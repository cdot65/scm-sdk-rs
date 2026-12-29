# scm-sdk 0.14.0 release qualification

0.14.0 corrects the models of thirteen Strata resources that named or typed fields unlike
the service (#35, #36, and point 2 of #40): DNS proxies, interface management profiles,
route prefix lists, BGP route maps and their redistributions, logical routers,
applications and application filters, HIP objects, HTTP server profiles, regions,
services, and devices. It contains breaking changes. The
[changelog](../../../CHANGELOG.md) has the full list, and
[`pan-scm-sdk-corrections.json`](../../../contracts/pan-scm-sdk-corrections.json) the
reason and the source of each correction. The [registry receipt](registry.json) records
the publication.

These are new qualification checks on one Linux x86-64 development host.
Historical private-material, fleet, and live-service receipts remain historical
and are not relabeled.

## What was checked

Candidate source commit `79969231c29e905382ff4eda0b124ecfa2216081`, on 2026-12-29.

| Platform | Evidence | Result |
| --- | --- | --- |
| Linux x86-64 | Native. Clean package checks on Rust 1.99.0 and 1.89.0 ([1.99.0](package-qualification-1.99.0.json), [1.89.0](package-qualification-1.89.0.json)) | Pass |
| Cross targets | Compile-only (no native transports) on Rust 1.99.0 across `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `aarch64-apple-darwin`, and `x86_64-pc-windows-msvc` ([record](cross-targets.json)) | Pass |

Each clean package check packaged 332 files: SHA-256 `3e180bab2765b5d3ca4953e19b636a972d559455f772ea098c7c8bf045402364` (`1,644,417` bytes) with Cargo
1.99.0 and `0ffb855014f3837a3749b35107cbe49ebe779aba49abaa8a0608c3f82e01719e` (`1,644,414` bytes) with Cargo 1.89.0. An archive made from another
commit, such as the merge commit, has another checksum, because `.cargo_vcs_info.json`
names the commit. Compare the file contents then.

Also checked:

- **Publish workflow and registry verification.** Published to crates.io on 2026-12-29 via
  `.forgejo/workflows/publish.yml`
  ([Run #64](https://git.cdot.io/cdot.io/scm-sdk-rs/actions/runs/64)) on annotated tag
  `v0.14.0` (`d8e52c3e91e0009a19ad2dcf7d977cb6af7b82ae`). The downloaded `.crate` archive
  (`1,644,415` bytes, 332 files) matches the crates.io SHA-256 checksum
  `d4e452bdca6a96d46d0dbbce21815ec016c5305071efbb9ad9a747fefd1ff82e`, and the contents of the
  package qualified with Cargo 1.99.0 aside from `.cargo_vcs_info.json`, which names the
  merge commit ([registry receipt](registry.json)).
- **The real service.** On 2026-12-29, on one real tenant, with the raw request client:
  - Test items of twelve kinds were made and read through the Create and Response models,
    in snippets that nothing used and that are deleted again. Eight kinds were also sent
    back through the Update models: DNS proxies, interface management profiles, route
    prefix lists, BGP route maps, all seven forms of their redistributions, logical
    routers, applications and application filters. Nothing was lost but what the
    changelog says.
  - Lists were read through the Response models: 5,630 applications of the vendor, 568
    regions, 27 HIP objects, 6 application filters, 2 services, 1 device, and interface
    management profiles, a logical router and a redistribution. Only `risk` of an
    application changes, from a text to a number, as before 0.14.0.
  - The writing ran before the last change of the models. That change only added optional
    fields to `ApplicationResponseModel`. The lists were read again after it.
- **Rust matrix.** `scripts/check-rust-matrix.py` for `all` on 1.99.0 and 1.89.0 (format,
  check, Clippy with `-D warnings`, tests, examples, and rustdoc with `-D warnings`): both
  pass. On each
  version, 732 tests, with the doctests and those of the examples, passed; none failed or
  was ignored. Rust inputs SHA-256
  `c66d13e44bb8d0f52ea94825ea1a20d9490b597288091349cd4d373c6dbfa490`. The full receipts
  are not kept in Git.
- **Publish dry run.** `cargo +1.99.0 publish -p scm-sdk --dry-run --locked` packaged 332
  files (17.7 MiB uncompressed / 1.6 MiB compressed), compiled the package, and stopped
  before upload ([output](publish-dry-run.txt)).
- **Readset and static checks.** `tools/current_readset.py --check`,
  `tools/current_source.py --static`, `tools/generate_scm_models.py --all --check`,
  `tools/verify_gateway_bindings.py --check`, `tools/test_current_source.py` (36 tests),
  and `tools/test_ci.py -k CurrentCiContractTests` (7 tests) pass, and so do
  `tools/test_bootstrap_reference.py` and `tools/test_bootstrap_tooling.py` (1 test
  skipped). They ran on Python 3.14.10, not on the pinned 3.14.7.

After the candidate, only this directory changed. It is neither in the package nor among
the Rust inputs.

## Not checked

- **A change of a device.** Devices were only read.
- **Updates of HIP objects, HTTP server profiles, regions and services** through the
  models.
- **The resource clients**, such as `applications()`, against the real service: the
  requests were sent with the raw request client. The clients were tried only with
  invented answers.
- **Every single field.** Which ones come only from the vendor's specification is marked
  in the corrections file.
- `tools/test_generate_scm_models.py` is not part of CI, and one of its tests fails, as
  it did for 0.13.1: `test_pan_dev_source_manifest_pinned` expects 13 specification files,
  and there are 27.
- The source generator check `tools/spec_adoption.py --check`. It needs npm tooling
  (`tools/node_modules`) that is not prepared in this checkout.
- Private-material admission.
- Native macOS ARM64, Linux ARM64, and Windows x86-64 execution (compile-only
  cross-target checks only).

## Known limitations

- `applications()` and `application_filters()` still refuse `Container::Device` before
  sending. The specification allows it, but nobody has tried it.
- Unchanged since 0.10.0: the walks of security profiles, API keys, and
  customer apps still take a page without its list for an empty page, so an
  incomplete list can look complete.
