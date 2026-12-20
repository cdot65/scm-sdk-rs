# CLAUDE.md — Claude Code Instructions for SCM SDK

Read [`AGENTS.md`](AGENTS.md) first — it owns all shared architecture invariants, toolchain pins, check commands, readset rules, security boundaries, and release policy. This file adds Claude Code–specific workflows.

---

## 1. Forgejo Pull Requests & Releases (`tea` CLI)

Canonical source is Forgejo (`ssh://git@git-ssh.cdot.io/cdot.io/scm-sdk-rs.git`). Always use `tea` rather than `gh`:

```sh
# Inspect open PRs and create a PR without interactive prompts
tea pr ls --state open
tea pr create --base main --head <branch> --title "<type(scope): summary>" --description-file <file>

# Merge a PR (regular merge preserves commit tree equality for release bindings)
tea api -X POST 'repos/{owner}/{repo}/pulls/<n>/merge' -f Do=merge -F delete_branch_after_merge=false
```

- Keep all source work on feature branches; update `docs/current-source-readset.json` (`python3 tools/current_readset.py`) and `CURRENT_READSET_SHA` in `tools/current_source.py` whenever any file under `crates/` or `contracts/` changes.
- Only merge, tag, or publish to crates.io (via `.forgejo/workflows/publish.yml` or explicit owner-approved `cargo +1.99.0 publish -p scm-sdk --locked`) with explicit owner authorization. Record verified registry receipts under `docs/releases/<ver>/` after publication.

---

## 2. Command Cheat Sheet

| Goal | Command |
| --- | --- |
| Fast format & targeted test | `cargo +1.99.0 fmt --all -- --check && cargo +1.99.0 test -p scm-sdk --no-default-features --features <feat>` |
| Multi-context Rust gate | `python3 scripts/check-rust-matrix.py --jobs 4 1.99.0:<feat> 1.89.0:<feat> 1.99.0:all 1.89.0:all` |
| Refresh & verify readset | `python3 tools/current_readset.py` → update `CURRENT_READSET_SHA` → `python3 tools/current_source.py --static` |
| Clean package check | `python3 scripts/check-package.py --toolchain 1.99.0 --require-clean --output .local/checks/pkg-1.99.0.json` |
| Cross-target compile check | `python3 scripts/check-cross.py --output .local/checks/cross.json` |
| Docs site build (`docs/scm-github-pages`) | `cd docs-site && npm ci && npm run typecheck && npm run build` |

---

## 3. Code & Phase Reviews

When asked to review a PR, chunk, or phase:

- Read [`AGENTS.md`](AGENTS.md) and [`docs/PHASES.md`](docs/PHASES.md).
- Keep the checkout read-only during pure reviews; avoid credential files, tenant registrations, network mutations, commits, and pushes.
- Return concrete findings with file paths, line numbers, required fixes, and honest distinction between verified checks and unexecuted/live-unverified surfaces.
- When applying the phase rubric in `docs/PHASES.md`, score all five categories and the total out of 50 without rewarding unimplemented or untested claims.
