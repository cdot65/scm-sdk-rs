# AGENTS.md — SCM SDK Coding Agent Guide

Shared instructions for every AI coding agent working in `cdot.io/scm-sdk-rs`.
If you are running in Claude Code, also read [`CLAUDE.md`](CLAUDE.md) for Claude Code–specific workflows.

---

## 1. Architecture & Code Invariants

- **Workspace layout:** The async Rust library lives in `crates/scm-sdk`. `contracts/` owns frozen licensed sources, fixtures, schemas, public export ledgers, and derivation provenance. `tools/` holds development-only Python/TypeScript generators and source checks; `scripts/` holds Rust/package qualification scripts.
- **Runtime & safety rules:**
  - Applications own their Tokio runtime, credential persistence, and enforcement policy.
  - Public Rust APIs carry no desktop types.
  - Project-owned `unsafe` code is forbidden (`#![forbid(unsafe_code)]`).
  - Preserve unknown response fields (`Extensions<JsonValue>`), omission vs. explicit `null` vs. value distinctions (`Optional<T>` / `Patch<T>`), caller destination policy (`DestinationPolicy` / `OriginPolicy`), and redacted `Debug`/`Display` formatting (`crate::redaction::redacted_debug!`).
  - Mutations (`POST`, `PUT`, `PATCH`, `DELETE`) never automatically replay on ambiguous failures and must retain `RemoteOutcome::Unknown`.
  - Validate inputs locally before authentication or transport dispatch (`ErrorKind::Validation` + `RemoteOutcome::NotSent`).
- **Frozen contracts & generated files:** Preserve bytes and notices in `contracts/` unless an explicit dependency/spec update is reviewed. Do not hand-edit `crates/scm-sdk/src/constants.rs` or `crates/scm-sdk/src/models/generated/*` outside their generators.

---

## 2. Repository, Branches & Pinned Toolchains

- **Canonical Git remote:** `ssh://git@git-ssh.cdot.io/cdot.io/scm-sdk-rs.git` (Forgejo at `https://git.cdot.io/cdot.io/scm-sdk-rs`). GitHub (`cdot65/scm-sdk-rs`) is a read-only push mirror — open PRs on Forgejo with `tea`, not `gh`.
- **Branches:**
  - `main` — SDK source, docs, and release receipts. Work on feature branches and merge via PRs (`cdot` may merge as sole owner).
  - `docs/scm-github-pages` — Docusaurus documentation site (`docs-site/`) deployed to `https://cdot65.github.io/scm-sdk-rs/` via `.github/workflows/docs-deploy.yml` when mirrored to GitHub.
- **Pinned toolchains** (authoritative lockfiles: `Cargo.lock`, `contracts/native-probes/Cargo.lock`, `tools/package-lock.json`):
  - **Rust:** `1.89.0` (MSRV) and `1.99.0` (current review toolchain)
  - **Node:** `22.23.2` (SDK tooling); `docs-site/.node-version` for Docusaurus
  - **Python / uv:** `3.14.7` / `0.13.1`

---

## 3. How to Make Changes & Run Checks

Select checks based on changed behavior, dependencies, and boundary risk — a commit or worktree alone does not require the full matrix unless you are preparing a release or changing cross-cutting/core/native boundaries.

### Focused Rust checks

```sh
# Format and run focused tests on both pinned Rust toolchains
cargo +1.99.0 fmt --all -- --check
cargo +1.99.0 clippy --workspace --all-targets --locked --no-default-features --features iam -- -D warnings
cargo +1.99.0 test --package scm-sdk --no-default-features --features iam

# Run full per-context gates (fmt, check, clippy -D warnings, tests, examples, doc -D warnings)
python3 scripts/check-rust-matrix.py --jobs 4 1.99.0:iam 1.89.0:iam 1.99.0:gateway 1.89.0:gateway 1.99.0:all 1.89.0:all
```

### Product readset refresh (required after any change under `crates/` or `contracts/`)

```sh
# 1. Regenerate docs/current-source-readset.json and print the new SHA-256
python3 tools/current_readset.py

# 2. Update CURRENT_READSET_SHA in tools/current_source.py with the printed digest

# 3. Verify static consistency and current-source unit tests
python3 tools/current_readset.py --check
python3 tools/current_source.py --static
python3 -m unittest discover -s tools -p test_current_source.py -v
```

### Release qualification & packaging

```sh
# Clean-package verification on both toolchains (requires a clean Git tree)
python3 scripts/check-package.py --toolchain 1.99.0 --require-clean --output docs/releases/<ver>/package-qualification-1.99.0.json
python3 scripts/check-package.py --toolchain 1.89.0 --require-clean --output docs/releases/<ver>/package-qualification-1.89.0.json

# Cross-target compile qualification and publish dry-run
python3 scripts/check-cross.py --output docs/releases/<ver>/cross-targets.json
cargo +1.99.0 publish -p scm-sdk --dry-run --locked
```

### Updating the GitHub Pages site (`docs/scm-github-pages`)

Branch from `origin/docs/scm-github-pages`, update pages under `docs-site/docs/`, verify locally, and merge back into `docs/scm-github-pages`:

```sh
cd docs-site
npm ci
npm run typecheck
npm run build
```

See [`docs/DEVELOPMENT.md`](docs/DEVELOPMENT.md), [`docs/PHASES.md`](docs/PHASES.md), and [`docs/RELEASE.md`](docs/RELEASE.md) for offline reference bootstrap and full qualification policy.

---

## 4. Security, Evidence & Publishing Rules

- **Credentials & tenant data:** Keep all tokens, secrets, tenant registrations, and live tenant/user identifiers strictly outside Git, packaged crates, tests, docs, and logs. Never mount production/registration needle values into ordinary PR jobs or run a candidate-provided scanner on them; see [`docs/PRIVATE_MATERIAL_ADMISSION.md`](docs/PRIVATE_MATERIAL_ADMISSION.md).
- **Honest evidence:** Never relabel historical private scans, historical live runs, or offline contract tests as newly executed or live-verified. Pending assertions in [`docs/verification-coverage.json`](docs/verification-coverage.json) and [`docs/verification-status.json`](docs/verification-status.json) remain explicit blockers. `tools/current_source.py --static` checks source consistency only and grants no privileged authorization.
- **Publishing:** Release publication to crates.io is automated via `.forgejo/workflows/publish.yml` (triggered on an approved annotated `v<ver>` tag or manual `workflow_dispatch`, using the `CARGO_REGISTRY_TOKEN` repository secret; `workflow_dispatch` defaults to `dry_run: true`). Verify the published `.crate` bytes and SHA-256 against the qualified archive, and never overwrite an already-published version with different bytes. See [`docs/RELEASE.md`](docs/RELEASE.md).
