# SCM SDK source guidance

This async Rust workspace lives in `crates/scm-sdk`. Applications own their
runtime; public Rust has no desktop types and project-owned unsafe code is
forbidden. Preserve unknown responses, omission/null/value distinctions, caller
destination policy and redacted formatting. `contracts/` owns frozen licensed
sources, fixtures, schemas, public export ledgers and derivation provenance.
Preserve their bytes/notices unless an explicit dependency change is reviewed.

Canonical source is `ssh://git@git-ssh.cdot.io/goshawks.io/scm-sdk-rs.git`.
The independent root is a source reset, not a release or live acceptance. After
bootstrap use PRs and relevant stable checks; cdot may merge as sole owner.
Existing histories, reviews, seals and published releases remain unchanged.

Use project pins: Rust 1.89.0 minimum and reviewed 1.99.0, Node 22.23.2,
Python 3.14.7 and uv 0.13.1. Cargo/tools lockfiles remain authoritative.
`docs/DEVELOPMENT.md` describes exact preloaded source/npm-capsule offline preparation and focused
checks. `docs/PHASES.md` and `docs/verification-coverage.json` account for inherited
assertions; old ancestry-bound phase qualification is explicitly disabled here.
Do not relabel historical private scans or acceptance as newly executed.

Select checks from changed behavior, dependencies and boundary risk. Run relevant
formatting/lint/typechecks and focused regressions; exercise affected native flows.
A new namespace/root, commit, worktree or source hash alone does not require the
full Rust matrix or native gates. Broad qualification requires an explicit
architecture, native/security/lifecycle/identity-storage, release or unbounded
impact reason. Reuse native evidence only with exact executable/bundle/native
component hash proof and relevant conditions. Preserve other unaffected evidence
with an honest impact rationale and original raw bindings. Pending assertions
remain blockers, not implied passes.

Keep credentials and tenant registrations outside Git, packages and logs.
Never mount production/registration needle values into ordinary PR jobs or run
a candidate-provided scanner on them. Any private-material proof uses the fixed
protected operator boundary in `docs/PRIVATE_MATERIAL_ADMISSION.md`.
Ordinary PR jobs have no production, signing, deployment or publishing identity.
The current source wrapper pins the reviewed shared Node interface; actual SDK
profile, runtime, required-context and source/private admission remain separate
external gates. `tools/current_source.py --static` is consistency only. Never
interpret project-editable JSON as protected authorization. Publishing is manual from an approved revision;
accept final artifacts by hash and promote unchanged bytes. Never overwrite a
used package version with different bytes. GitHub distribution needs explicit
project/destination opt-in. See `docs/RELEASE.md`.

The BonBon board remains **SCM SDK** (`01a1b59d-587f-706b-b318-9c8e9fb450e3`).
Claude Code is the only BonBon interface; other agents provide handoffs without
connecting. Only the owner validates; preserve other claims and keep secret or
personal values out of cards. Read `docs/agents/issue-tracker.md` for board policy.
