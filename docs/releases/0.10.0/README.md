# scm-sdk 0.10.0 release qualification

0.10.0 is the first release cut from the consolidated canonical repository
`https://git.cdot.io/cdot.io/scm-sdk-rs` (PR #1, PR #7, PR #8) and adds three
Prisma Access clients plus name-addressed GlobalProtect Authentication Settings:

- **`prisma_access::deployment::SharedInfrastructureSettingsClient`** (#3):
  `GET`/`PUT /config/deployment/v1/shared-infrastructure-settings` with
  OpenAPI-derived models, hyphenated connector CIDR block fields, local
  validation, redacted `Debug`, unknown-field preservation, and non-replayable
  `PUT`.
- **`prisma_access::mobile_agent::MobileUsersLocationsClient`** (#4):
  `GET`/`PUT /sse/config/v1/mobile-agent/locations?folder=Mobile+Users` on
  caller-admitted SASE endpoints (`mobile_users_locations()` /
  `mobile_users_locations_at()`), supporting envelope, array, and singleton
  `GET` responses and empty `200 OK` or JSON `PUT` responses.
- **`prisma_access::mobile_agent::MobileUsersEnableClient`** (#5):
  `GET`/`POST /sse/config/v1/mobile-agent/enable` on caller-admitted SASE
  endpoints (`mobile_users_enable()` / `mobile_users_enable_at()`), with
  non-replayable `POST`.
- **`prisma_access::mobile_agent::AuthSettingsClient`** (#6): switched from
  non-existent `/{id}` paths to name-addressed `GET`/`PUT`/`DELETE` matching
  the live `/config/mobile-agent/v1/authentication-settings` contract.
- **Metadata & CI/CD:** updated `Cargo.toml` `repository`, `homepage`, and
  `documentation` to `https://git.cdot.io/cdot.io/scm-sdk-rs` /
  `https://cdot65.github.io/scm-sdk-rs/` / `https://docs.rs/scm-sdk`; moved CI
  and `v*`-tag crates.io publishing to dedicated `scm-sdk-rs` Forgejo runners.

These are new qualification checks on a Linux x86-64 development host and on
the repository's dedicated Forgejo Actions runners (`talos-scm-sdk-rs-0/-1`).
Historical private-material, fleet, and live-service receipts remain historical
and are not relabeled.

## What was checked

Candidate source commit `e8060b638ed28b68b32caf48d1fe14f7e55ec96f`.

| Platform | Evidence | Result |
| --- | --- | --- |
| Linux x86-64 | Native. Clean package checks on Rust 1.99.0 and 1.89.0 ([1.99.0](package-qualification-1.99.0.json), [1.89.0](package-qualification-1.89.0.json)) | Pass |
| Cross targets | Compile-only (no native transports) across `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `aarch64-apple-darwin`, and `x86_64-pc-windows-msvc` ([record](cross-targets.json)) | Pass |

Each clean package check packaged 332 files with identical file contents across
both toolchains: SHA-256
`aec904ae25df50f0b05d0cbb2a36d659d711b6ece840eaf7be220e6a41a4425e` (`1,629,334`
bytes) with Cargo 1.99.0 and
`9508de4a88b3355592c0da0ebba281069ed929a31155d2b333114a61959594bc` (`1,629,328`
bytes) with Cargo 1.89.0.

Also checked:

- **Publish workflow & registry verification.** Published to crates.io on
  2026-12-20 via `.forgejo/workflows/publish.yml`
  ([Run #16](https://git.cdot.io/cdot.io/scm-sdk-rs/actions/runs/16)) on
  annotated tag `v0.10.0` (`d102bd170b78271ebf19256eaa001bff3b627306`). The
  downloaded `.crate` archive (`1,629,338` bytes, 332 files) matches the
  crates.io SHA-256 checksum
  `79e033a762080347d014566e6494a8598fa5331e13b99d5377e361fecc2a594b` and matches
  the qualified package contents aside from `.cargo_vcs_info.json` pointing to
  merge commit `d102bd170b78271ebf19256eaa001bff3b627306`
  ([registry receipt](registry.json)).
- **Publish dry run.** `cargo +1.99.0 publish -p scm-sdk --dry-run --locked`
  packaged 332 files (17.6 MiB uncompressed / 1.6 MiB compressed), compiled and
  verified cleanly, and stopped before upload ([output](publish-dry-run.txt)).
- **Readset & static checks.** `tools/current_readset.py --check`,
  `tools/current_source.py --static`, `tools/generate_scm_models.py --all --check`,
  `tools/test_current_source.py`, and `tools/test_ci.py -k CurrentCiContractTests`
  all pass.

## Not checked

- Private-material admission.
- Native macOS ARM64 and Windows x86-64 execution (compile-only cross-target
  checks only).
- Live write acceptance against a Prisma Access tenant for the newly added
  Shared Infrastructure Settings and Mobile Users Locations/Enable endpoints
  (verified against pinned `pan.dev` OpenAPI contracts with offline synthetic
  HTTP suites).
