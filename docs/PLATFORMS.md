# Platform qualification

The SDK's minimum Rust release is **1.89**. Current qualification also uses
**1.99.0**. Toolchain selection is explicit; scripts do not change the installed
default compiler.

| Target | Evidence boundary |
| --- | --- |
| `x86_64-unknown-linux-musl` | Native compiler/unit-test and loopback HTTP/WebSocket execution, with compiled examples and no-run doctests in retained phase checks. |
| `x86_64-unknown-linux-gnu` | Native all-feature compiler/unit-test execution on Rust 1.89.0, with compiled no-run doctests in the retained CI matrix receipt; portable core/product cross-compilation is also retained. |
| `aarch64-unknown-linux-gnu` | Compile-only minimal and all product/core features with caller transports. |
| `aarch64-apple-darwin` | Compile-only minimal and all product/core features with caller transports. |
| `x86_64-pc-windows-msvc` | Compile-only minimal and all product/core features with caller transports. |

The [GNU matrix receipt](https://git.cdot.io/cdot.io/scm-sdk-rs/src/commit/f52675003208edcbb7fad5564405ebe3cf0903ea/docs/checks/phase-08-ci-run-12/matrix-capture-receipt.json)
records six passing commands at source `8034e36`. Its host/compiler/feature scope
is independent of full workflow completion; current remote delivery outcomes are
recorded in [phase status](https://git.cdot.io/cdot.io/scm-sdk-rs/src/commit/f52675003208edcbb7fad5564405ebe3cf0903ea/docs/phase-status.json). This CI execution supplements the
native musl phase checks without implying other operating-system execution.

Cross-compilation does not link or run a target executable. It establishes Rust
source/type compatibility with the installed target standard library. Reqwest,
native WebSocket framing/TCP/TLS, certificate loading, proxies and native
cryptography are excluded from these cross-target checks. Their Apple,
Windows and ARM runtime behavior remains unqualified. Native GNU and musl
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

## 0.3.0, 0.4.0, 0.5.0 and 0.6.0 platform records

The table above is the historical boundary. Later releases keep their own
records:

- [0.3.0](releases/0.3.0/platforms.json): Linux x86-64 and macOS ARM64 executed
  natively; the Windows MSVC target was compile-checked.
- [0.4.0](releases/0.4.0/platforms.json): Linux x86-64, macOS ARM64 and Windows
  x86-64 (MSVC) all executed natively, including the native transports. Windows
  GNU test programs were also executed under Wine.
- [0.5.0](releases/0.5.0/platforms.json): Linux x86-64, macOS ARM64
  and Windows x86-64 (MSVC) all executed natively, including the native
  transports. macOS clean package archives are byte-identical to Linux on both
  Rust 1.99.0 and 1.89.0. Windows GNU test programs were also executed under
  Wine.
- [0.6.0](releases/0.6.0/platforms.json): Linux x86-64 native execution
  (including clean package checks on Rust 1.99.0 and 1.89.0) and compile-only
  cross-target qualification across `x86_64-unknown-linux-gnu`,
  `aarch64-unknown-linux-gnu`, `aarch64-apple-darwin`, and
  `x86_64-pc-windows-msvc`.

Wine runs Windows executables on Linux. It is evidence that the Windows build
passes its tests, not that a Windows machine was used.

## Reproduce cross-target checks

Install standard libraries for the exact compiler, then run the checker:

```sh
rustup target add --toolchain 1.99.0 x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu aarch64-apple-darwin x86_64-pc-windows-msvc
python3 scripts/check-cross.py --target aarch64-apple-darwin --output .local/checks/apple-compile.json
```

Omit `--target` to check all four; repeat it to select several. The checker runs
`cargo check --lib --locked --offline --no-default-features` for minimal and for
`models,scan,management,dlp,iam,gateway,agentguard,realtime,model-security,red-team,tracing`.
It verifies the selected dependency trees exclude reqwest, tokio-websockets,
rustls and AWS-LC. Reports preserve installed targets, actual compiler host,
feature sets, commands and outcomes. The repository's full native gate separately
qualifies defaults, transports, isolated features and their combinations.

Wasm and 32-bit native adapters are not qualified. The native WebSocket adapter
requires a 64-bit target; the caller-connector realtime API has a separate feature
boundary. No successful live provider session is implied by a platform build.
