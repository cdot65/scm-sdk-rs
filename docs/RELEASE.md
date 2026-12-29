# Release boundaries

The source reset retained `scm-sdk` 0.2.5 and did not publish a release. The owner
has now requested a separate 0.2.6 diagnostics release followed by CLI adoption.
The 0.2.6 registry artifact is now [published and verified](releases/0.2.6/registry.json). Preserve original
source/tag/registry receipts and historical GitHub history/releases. The owner
requested 0.3.0 for the December 2026 specification adoption; the 0.3.0 registry
artifact is now [published and verified](releases/0.3.0/registry.json). 0.4.0 splits the generated models by product family and is also
[published and verified](releases/0.4.0/registry.json). 0.5.0 adds AIRS
management `x-workspace-id` workspace scoping and `ExceptionPatternsClient` and
is also [published and verified](releases/0.5.0/registry.json). 0.6.0 adds `shared::iam::IamAccessPoliciesClient` (`/iam/v1/access_policies`),
scope/tenant PRN helpers, and `AIGatewayClient::iam_access_policies()` and is
also [published and verified](releases/0.6.0/registry.json). 0.7.0 fixes IAM
scope-to-workspace binding (`airs_workspace` + workspace UUID), adds
`IamScopeResourceType` / `bind_resource` / `unbind_workspace` / `unbind_resource`,
and adds 4-step `WorkspaceServiceClient::provision` and is also
[published and verified](releases/0.7.0/registry.json). 0.8.0 adds top-level
`scm_sdk::prisma_access` (18 services) and `scm_sdk::strata` (75 services +
Commit/Jobs) delivering 100% 1:1 `pan-scm-sdk 0.15.1` service parity,
bearer-token auth, and live wire-compatibility fixes and is also
[published and verified](releases/0.8.0/registry.json). 0.9.0 completes shared
SCM IAM (`IamClient`, service accounts, users, roles, custom roles, permissions,
permission sets, OAuth `userinfo`), adds shared Tenancy (`shared::tenancy`) and
Subscription (`shared::subscription`), adds Prisma Access ZTNA Connector v2.0
(37 ops) and ADEM Telemetry v2 (13 ops), and adds top-level
`scm_sdk::prisma_browser` covering 100% (79 paths / 126 ops) of the Prisma
Access Browser Management Console API and is also
[published and verified](releases/0.9.0/registry.json). 0.9.1 aligns
`prisma_browser` `BulkDeleteApplicationsRequest` (`appIds`), `BrowserAssetUpload`
typed asset IDs / `asset_id()`, `UserRequestActionRequest`, and
`PublishDraftRequest` with live-verified wire contracts and is also
[published and verified](releases/0.9.1/registry.json). 0.10.0 adds Prisma
Access `SharedInfrastructureSettingsClient`, `MobileUsersLocationsClient`, and
`MobileUsersEnableClient`, fixes `AuthSettingsClient` to be name-addressed,
updates crate `repository`/`homepage`/`documentation` metadata to
`https://git.cdot.io/cdot.io/scm-sdk-rs`, and introduces automated crates.io
publishing via `.forgejo/workflows/publish.yml` and is also
[published and verified](releases/0.10.0/registry.json)
([qualification](releases/0.10.0/README.md)). 0.11.0 decodes incomplete and
unfinished AIRS scan results and AgentGuard scans with a null `fingerprint` or
`artifact_type`, rejects a scan answer with a field sent twice, and adds
`TopicsClient::list_latest_by_id`, with breaking changes, and is also
[published and verified](releases/0.11.0/registry.json)
([qualification](releases/0.11.0/README.md)). 0.12.0 decodes the workspaces of a
gateway integration whose `global_workspace_access` is `null` or missing, with a
breaking change, and is also [published and verified](releases/0.12.0/registry.json)
([qualification](releases/0.12.0/README.md)). 0.13.0 decodes a gateway guardrail
without `async`, `sequential`, `deny` or `is_enabled` and keeps a responses stream
going at an unknown event type, with breaking changes, and is also
[published and verified](releases/0.13.0/registry.json)
([qualification](releases/0.13.0/README.md)). 0.13.1 reads an error answer in the
`_errors` form of the SCM configuration and operations services, without breaking
changes, and is also [published and verified](releases/0.13.1/registry.json)
([qualification](releases/0.13.1/README.md)). 0.14.0 corrects the models of thirteen
Strata resources that named or typed fields unlike the service, with breaking changes,
and is also [published and verified](releases/0.14.0/registry.json)
([qualification](releases/0.14.0/README.md)). The desktop
consumer remains pinned to published =0.2.4; source migration does not upgrade it.

Release publication to crates.io is automated via `.forgejo/workflows/publish.yml`
on `cdot.io/scm-sdk-rs` (triggered on an approved annotated `v<ver>` tag or
manual `workflow_dispatch`, using the `CARGO_REGISTRY_TOKEN` repository secret;
`workflow_dispatch` defaults to `dry_run: true`). Earlier releases through `0.9.1`
were published manually via `cargo +1.99.0 publish -p scm-sdk --locked`.
Before publication, inspect existing crates.io, original Forgejo/GitHub releases
and immutable tag/artifact bindings as well as the new destination. A new empty
repository never permits different bytes under a used version. README/repository
metadata changes can affect package bytes even when Rust implementation is
unchanged. Do not republish 0.2.5 unless the exact already-accepted digest matches.

Forgejo orchestrates builds and any protected signing/publication. Build once for
each admitted target; bind exact source, immutable input, toolchain and verification
manifests. Review any signing/packaging transformation and accept the final bytes
by hash. Promote unchanged accepted bytes. Retry transport only after checking
remote status and digest; conflicts stop publication instead of rebuilding,
overwriting or deleting/recreating a version.

Ordinary PR jobs have no publication, production, deployment or signing credentials.
Repository-scoped secrets alone do not isolate same-repository PRs. A verified
external workload policy or protected operation service must resolve approved
revision/workflow, required results and accepted hashes without executing untrusted
privileged instructions. Keep privileged operations disabled until intended access
and same-repository/fork denial tests pass. Production promotion is a separate
explicit control; serialize it without cancelling in-flight operations.

The retained Rust evidence distinguishes compile-only no-run doctests from the
original x86_64-unknown-linux-gnu public-consumer compile/execute probes. Keep
those scopes and original timestamps explicit; source checks do not rerun or
relabel either result.

Existing platform scope is preserved. The old native labels do not prove new
Mac ARM64, Linux ARM64 or Windows AMD64 capability; each affected pool needs real
readiness. Desktop-only platform deferrals are not silently applied to this SDK.
Source/root changes alone do not trigger the full Rust/native matrix; release
qualification itself needs an explicit recorded scope. Complete focused checks and
cross-consumer review before costly acceptance.

Historical private-material receipts depend on their original Git ancestry. Keep
them unchanged at the original source; never rewrite their heads or invent a fresh
scan. The destination remains blocked until a valid scoped scan/reuse case and all
applicable assertions in [verification coverage](verification-coverage.json) are
accounted for. [Verification status](verification-status.json) is not a release pass.

Forgejo (`cdot.io/scm-sdk-rs`) is the canonical source, with a push mirror
enabled to `github.com/cdot65/scm-sdk-rs` (which builds and hosts GitHub
Pages at `https://cdot65.github.io/scm-sdk-rs/` from `docs/scm-github-pages` via
`.github/workflows/docs-deploy.yml`). Any additional GitHub distribution or
release publication needs explicit project/destination opt-in and verified
access. Existing docs URLs remain consumer requirements. Historical procedures
and receipts remain accessible at the
[original selected source](https://git.cdot.io/cdot.io/scm-sdk-rs/src/commit/f52675003208edcbb7fad5564405ebe3cf0903ea/docs/RELEASE.md).
