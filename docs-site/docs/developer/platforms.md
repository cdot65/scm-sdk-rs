---
title: Platform Support
---

The SDK's minimum Rust release is **1.89**. Current qualification also uses
**1.99.0**. Toolchain selection is explicit; scripts do not change the installed
default compiler.

## 0.10.0 qualification checks

The 0.10.0 release was verified natively on Linux x86-64 (development host and
dedicated `scm-sdk-rs` Forgejo runners) and compile-checked across all four
targets ([qualification record](https://github.com/cdot65/scm-sdk-rs/blob/main/docs/releases/0.10.0/README.md),
[cross-target record](https://github.com/cdot65/scm-sdk-rs/blob/main/docs/releases/0.10.0/cross-targets.json)):

| Target | Host | What ran |
| --- | --- | --- |
| `x86_64-unknown-linux-gnu` | Linux x86-64 | Clean package checks on Rust 1.99.0 and 1.89.0 (332 files), publish dry-run, and full CI matrix (`static-checks`, `rust-1.99.0`, `rust-msrv-1.89.0`) on dedicated Forgejo runners |
| `aarch64-unknown-linux-gnu`, `aarch64-apple-darwin`, `x86_64-pc-windows-msvc` | Linux x86-64 (cross) | `scripts/check-cross.py` compile-only qualification for minimal and transport-independent product features on Rust 1.99.0 |

## 0.9.1 qualification checks

The 0.9.1 patch release was verified natively on Linux x86-64 and
compile-checked across all four targets
([platform record](https://github.com/cdot65/scm-sdk-rs/blob/main/docs/releases/0.9.1/platforms.json)):

| Target | Host | What ran |
| --- | --- | --- |
| `x86_64-unknown-linux-gnu` | Linux x86-64 | Clean package checks on Rust 1.99.0 and 1.89.0 (330 files), plus 10 `check-rust-matrix` contexts (`minimal`, `default`, `iam`, `prisma-browser`, `prisma-access`) on both toolchains |
| `aarch64-unknown-linux-gnu`, `aarch64-apple-darwin`, `x86_64-pc-windows-msvc` | Linux x86-64 (cross) | `scripts/check-cross.py` compile-only qualification for minimal and transport-independent product features on Rust 1.99.0 |

## 0.9.0 qualification checks

The 0.9.0 release candidate was verified natively on Linux x86-64 and
compile-checked across all four targets
([platform record](https://github.com/cdot65/scm-sdk-rs/blob/main/docs/releases/0.9.0/platforms.json)):

| Target | Host | What ran |
| --- | --- | --- |
| `x86_64-unknown-linux-gnu` | Linux x86-64 | Clean package checks on Rust 1.99.0 and 1.89.0 (330 files), plus 16 `check-rust-matrix` contexts (`minimal`, `default`, `iam`, `tenancy`, `subscription`, `prisma-access`, `prisma-browser`, `strata`) on both toolchains and 8-context `models`/`all` matrix on PR #57 |
| `aarch64-unknown-linux-gnu`, `aarch64-apple-darwin`, `x86_64-pc-windows-msvc` | Linux x86-64 (cross) | `scripts/check-cross.py` compile-only qualification for minimal and transport-independent product features (including `iam`, `tenancy`, `subscription`, `prisma-access`, `prisma-browser`, and `strata`) on Rust 1.99.0 |

## 0.8.0 qualification checks

The 0.8.0 release candidate was verified natively on Linux x86-64 and
compile-checked across all four targets
([platform record](https://github.com/cdot65/scm-sdk-rs/blob/main/docs/releases/0.8.0/platforms.json)):

| Target | Host | What ran |
| --- | --- | --- |
| `x86_64-unknown-linux-gnu` | Linux x86-64 | Clean package checks on Rust 1.99.0 and 1.89.0 (321 files, including `prisma_access` and `strata_config` offline examples), plus 10 `check-rust-matrix` contexts (`minimal`, `default`, `prisma-access`, `strata`, `models`) on both toolchains |
| `aarch64-unknown-linux-gnu`, `aarch64-apple-darwin`, `x86_64-pc-windows-msvc` | Linux x86-64 (cross) | `scripts/check-cross.py` compile-only qualification for minimal and transport-independent product features (including `prisma-access` and `strata`) on Rust 1.99.0 |

## 0.7.0 qualification checks

The 0.7.0 release candidate was verified natively on Linux x86-64 and
compile-checked across all four targets
([platform record](https://github.com/cdot65/scm-sdk-rs/blob/main/docs/releases/0.7.0/platforms.json)):

| Target | Host | What ran |
| --- | --- | --- |
| `x86_64-unknown-linux-gnu` | Linux x86-64 | Clean package checks on Rust 1.99.0 and 1.89.0 (199 files), 6 full `iam`/`gateway`/`all` matrix contexts on PR #22 + `default`/`minimal`/`models`/`iam` contexts on `0.7.0`, plus `models-iam` clippy on both toolchains |
| `aarch64-unknown-linux-gnu`, `aarch64-apple-darwin`, `x86_64-pc-windows-msvc` | Linux x86-64 (cross) | `scripts/check-cross.py` compile-only qualification for minimal and transport-independent product features on Rust 1.99.0 |

## 0.6.0 qualification checks

The 0.6.0 release candidate was verified natively on Linux x86-64 and
compile-checked across all four targets
([platform record](https://github.com/cdot65/scm-sdk-rs/blob/main/docs/releases/0.6.0/platforms.json)):

| Target | Host | What ran |
| --- | --- | --- |
| `x86_64-unknown-linux-gnu` | Linux x86-64 | Clean package checks on Rust 1.99.0 and 1.89.0 (199 files), 9 check contexts (`619` tests with all features on both toolchains; `211` IAM tests), plus `models-iam` clippy on both toolchains |
| `aarch64-unknown-linux-gnu`, `aarch64-apple-darwin`, `x86_64-pc-windows-msvc` | Linux x86-64 (cross) | `scripts/check-cross.py` compile-only qualification for minimal and transport-independent product features on Rust 1.99.0 |

## 0.5.0 native checks

The 0.5.0 release candidate was built and tested natively on three platforms
([platform record](https://github.com/cdot65/scm-sdk-rs/blob/main/docs/releases/0.5.0/platforms.json)):

| Target | Host | What ran |
| --- | --- | --- |
| `x86_64-unknown-linux-gnu` | Linux x86-64 | Clean package checks on Rust 1.99.0 and 1.89.0 (197 files), and 24 check contexts covering default, minimal, all (`600` tests on both toolchains), and each single feature (`272` management tests) |
| `aarch64-apple-darwin` | Apple silicon Mac, macOS 27.2 | Eight check contexts (`all`, `default`, `minimal`, and `management`) and the clean package check, each on Rust 1.99.0 and 1.89.0, from a fresh clone. Both packaged archives are byte-identical to the Linux ones |
| `x86_64-pc-windows-msvc` | Windows Server 2022, MSVC build tools 2022 | `cargo test` with every feature, including the native HTTP, TLS and WebSocket transports, on Rust 1.99.0 and 1.89.0 (599 tests), plus default (212) and minimal (185) features, Clippy, and the `spec_adoption` and `directional_profiles` offline examples on 1.99.0 |

On Windows the repository's Python check scripts, formatting and rustdoc
checks were not run; `cargo` was run directly. A supporting `x86_64-pc-windows-gnu`
run executed 39 test programs (567 tests) under Wine, which is not Windows.
These are offline checks; none establishes live service behavior.

## 0.4.0 native checks

The 0.4.0 release candidate was built and tested natively on three platforms
([platform record](https://github.com/cdot65/scm-sdk-rs/blob/main/docs/releases/0.4.0/platforms.json)):

| Target | Host | What ran |
| --- | --- | --- |
| `x86_64-unknown-linux-gnu` | Linux x86-64 | Clean package checks on Rust 1.99.0 and 1.89.0, and 24 check contexts covering default, minimal, all and each single feature |
| `aarch64-apple-darwin` | Apple silicon Mac, macOS 27.2.1 | All, default and minimal feature checks and the clean package check, each on Rust 1.99.0 and 1.89.0, from a fresh clone. The packaged archives are byte-identical to the Linux ones |
| `x86_64-pc-windows-msvc` | Windows Server 2022, MSVC build tools 2022 | `cargo test` with every feature, including the native HTTP, TLS and WebSocket transports, on Rust 1.99.0 and 1.89.0 (591 tests), plus default and minimal features, Clippy and the `spec_adoption` example on 1.99.0 |

On Windows the repository's Python check scripts, formatting and rustdoc
checks were not run; `cargo` was run directly. A supporting `x86_64-pc-windows-gnu`
run executed 37 test programs (559 tests) under Wine, which is not Windows.
These are offline checks; none establishes live service behavior.

## Earlier evidence

| Target | Evidence boundary |
| --- | --- |
| `x86_64-unknown-linux-musl` | Native compiler/unit-test and loopback HTTP/WebSocket execution, with compiled examples and no-run doctests in retained phase checks. |
| `x86_64-unknown-linux-gnu` | Native all-feature compiler/unit-test execution on Rust 1.89.0, with compiled no-run doctests in the retained CI matrix receipt; portable core/product cross-compilation is also retained. |
| `aarch64-unknown-linux-gnu` | Compile-only minimal and all product/core features with caller transports. |
| `aarch64-apple-darwin` | Compile-only minimal and all product/core features with caller transports. |
| `x86_64-pc-windows-msvc` | Compile-only minimal and all product/core features with caller transports. |

The [GNU matrix receipt](https://github.com/cdot65/scm-sdk-rs/blob/efe9de04d9f60d48e6ba8528d1a07e86376d706d/docs/checks/phase-08-ci-run-12/matrix-capture-receipt.json)
records six passing commands at source `8034e36`. Its host/compiler/feature scope
is independent of full workflow completion; current remote delivery outcomes are
recorded in [phase status](https://github.com/cdot65/scm-sdk-rs/blob/efe9de04d9f60d48e6ba8528d1a07e86376d706d/docs/phase-status.json). This CI execution supplements the
native musl phase checks without implying other operating-system execution.

Cross-compilation does not link or run a target executable. It establishes Rust
source/type compatibility with the installed target standard library. Reqwest,
native WebSocket framing/TCP/TLS, certificate loading, proxies and native
cryptography are excluded from these cross-target checks. Apart from the 0.4.0
and 0.5.0 native runs above, their Apple, Windows and ARM runtime behavior
remains unqualified. Native GNU and musl
execution remains bounded by the feature/compiler and loopback cases in their
actual reports. Caller-provided
`Transport` and `WebSocketConnector` implementations own their platform behavior.

## Vendor update boundary

The 0.2.0 update records fresh Phase 12 native checks on
`x86_64-unknown-linux-musl` for Rust 1.89.0/1.99.0 default, minimal and all features,
plus isolated MSRV Red Team. Its package/public consumer checks use the same host.
Earlier GNU and cross-target receipts above retain their original source scope;
they do not establish fresh native acceptance of this vendor update. The configured
remote matrix records its actual host/compiler scope when it executes.

## Reproduce cross-target checks

Install standard libraries for the exact compiler, then run the checker:

```sh
rustup target add --toolchain 1.99.0 x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu aarch64-apple-darwin x86_64-pc-windows-msvc
python3 scripts/check-cross.py --target aarch64-apple-darwin --output .local/checks/apple-compile.json
```

Omit `--target` to check all four; repeat it to select several. The checker runs
`cargo check --lib --locked --offline --no-default-features` for minimal and for
`models,scan,management,dlp,iam,tenancy,subscription,gateway,agentguard,realtime,model-security,red-team,prisma-access,prisma-browser,strata,tracing`.
It verifies the selected dependency trees exclude reqwest, tokio-websockets,
rustls and AWS-LC. Reports preserve installed targets, actual compiler host,
feature sets, commands and outcomes. The repository's full native gate separately
qualifies defaults, transports, isolated features and their combinations.

Wasm and 32-bit native adapters are not qualified. The native WebSocket adapter
requires a 64-bit target; the caller-connector realtime API has a separate feature
boundary. No successful live provider session is implied by a platform build.
