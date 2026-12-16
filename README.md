# SCM SDK for Rust (`scm-sdk`)

Native async Rust SDK for Palo Alto Networks **Strata Cloud Manager**, covering **Prisma AIRS** (Scanning, Management, Model Security, Red Team, AI Gateway, AgentGuard) and shared **DLP** and **IAM** services.

- **Documentation site:** https://cdot65.github.io/scm-sdk-rs/
- **API reference:** https://docs.rs/scm-sdk
- **Package:** https://crates.io/crates/scm-sdk — Crate version: **0.7.0**
- **Minimum Rust version:** `1.89.0` (qualified on `1.89.0` and `1.99.0`)

Applications own their async Tokio runtime, credential storage, and destination policy. Project-owned `unsafe` code is forbidden (`#![forbid(unsafe_code)]`), ordinary `Debug`/`Display` formatting is redacted, and response models preserve omission, explicit `null`, and unknown fields losslessly.

> **Disclaimer:** Community-maintained by `cdot65` under Apache-2.0. This is not an official Palo Alto Networks SDK.

---

## Installation

Add `scm-sdk` to `Cargo.toml` (the short `scm` dependency alias is optional):

```toml
[dependencies]
scm = { package = "scm-sdk", version = "=0.7.0", features = ["scan", "management", "iam"] }
```

### Cargo features

Default features enable `scan` and `reqwest-transport`. Every product family compiles only its own client and typed models.

| Feature | Enables |
| --- | --- |
| `scan` *(default)* | AIRS Runtime Scanning (`airs::scan`) |
| `reqwest-transport` *(default)* | Built-in `reqwest` HTTPS/HTTP2 transport |
| `management` | AIRS Management (`airs::management`, includes `dlp`) |
| `iam` | Shared SCM IAM scopes and access policies (`shared::iam`) |
| `dlp` | Shared Enterprise DLP (`dlp`) |
| `gateway` | AI Gateway control/data/admin/runtime clients (`airs::gateway`, includes `iam`) |
| `model-security` | AIRS Model Security data/management & supply chain (`airs::model_security`) |
| `red-team` | AIRS Red Team data/management planes (`airs::red_team`) |
| `agentguard` | Experimental AgentGuard client (`airs::agentguard`) |
| `realtime` / `ws-transport` | Realtime WebSocket API / built-in native WebSocket connector |
| `tracing` | Optional fixed-metadata `tracing` spans (never logs payloads/secrets) |
| `models` / `models-<family>` | Typed model contracts without client code (`models-scan`, `models-management`, `models-iam`, `models-dlp`, `models-gateway`, `models-model-security`, `models-red-team`, `models-agentguard`) |

---

## Quick Start

### 1. Runtime scanning (`scan`)

```rust,no_run
use scm_sdk::{
    Result, Secret,
    airs::scan::{Content, Region, Scanner, models::AiProfile},
    data::Optional,
};

async fn scan_prompt(api_key: Secret) -> Result<()> {
    let scanner = Scanner::for_region(Region::Us, Some(api_key), None)?;
    let profile = AiProfile::builder()
        .profile_name(Optional::Value("default-profile".into()))
        .build()?;
    let content = Content::builder().prompt("Summarize this report.").build()?;
    let _result = scanner.sync_scan(&profile, &content, None).await?;
    Ok(())
}
```

See [examples/scan.rs](crates/scm-sdk/examples/scan.rs) and [docs/SCANNING.md](docs/SCANNING.md).

### 2. AIRS management with workspace scoping (`management`)

Workspace-scoped AIRS management clients send `x-workspace-id` on every request (defaulting to `"workspace_default"`).

```rust,no_run
use scm_sdk::{
    Client, Endpoint, Result, Secret,
    airs::management::{CreateExceptionPatternRequest, ManagementClient},
    auth::AuthContext,
    constants::{DEFAULT_MGMT_ENDPOINT, DEFAULT_TOKEN_ENDPOINT},
};

async fn create_exception(client_id: String, client_secret: Secret, tsg_id: String) -> Result<()> {
    let issuer = Endpoint::parse(DEFAULT_TOKEN_ENDPOINT)?;
    let identity = AuthContext::new(issuer, client_id, 1, tsg_id)?;
    let base = Client::builder(Endpoint::parse(DEFAULT_MGMT_ENDPOINT)?)
        .oauth_credentials(identity, client_secret, true)
        .build()?;

    let mgmt = ManagementClient::new(base)?.with_workspace("ws_team_a1b2c3")?;
    let req = CreateExceptionPatternRequest::new("allow-demo", "benign-token", "exact");
    let _pattern = mgmt.exception_patterns().create(&req, None).await?;
    Ok(())
}
```

### 3. Shared IAM scopes, workspace binding, and 4-step provisioning (`iam`, `gateway`)

Create a scope with `IamScopesClient`, bind a workspace UUID (`resource_type: "airs_workspace"`) with `bind_workspace`, and assign a user or service account a role (for example `"superuser"` or `"view_only_admin"`) with `IamAccessPoliciesClient::assign_scope` — or orchestrate all four steps end-to-end with `WorkspaceServiceClient::provision` (reached via `AIGatewayClient::workspace_service(endpoint)` or `WorkspaceServiceClient::new(client)?.with_iam_endpoint(iam)`).

```rust,no_run
use scm_sdk::{
    Client, Endpoint, Result, Secret,
    auth::AuthContext,
    constants::{DEFAULT_IAM_ENDPOINT, DEFAULT_TOKEN_ENDPOINT},
    data::Optional,
    shared::iam::{
        IamAccessPoliciesClient, IamScopesClient,
        models::IamScopeCreateInput,
    },
};

async fn provision_scope_access(
    client_id: String,
    client_secret: Secret,
    tsg_id: String,
    workspace_uuid: &str,
) -> Result<()> {
    let issuer = Endpoint::parse(DEFAULT_TOKEN_ENDPOINT)?;
    let identity = AuthContext::new(issuer, client_id, 1, tsg_id)?;
    let base = Client::builder(Endpoint::parse(DEFAULT_IAM_ENDPOINT)?)
        .oauth_credentials(identity, client_secret, true)
        .build()?;

    let scopes = IamScopesClient::new(base.clone())?;
    let input = IamScopeCreateInput::builder()
        .name("ws_team_a1b2c3".into())
        .description(Optional::Value("Team workspace scope".into()))
        .build()?;
    let scope = scopes.create(&input, None).await?;
    let _bound = scopes.bind_workspace(&scope.name, workspace_uuid, None).await?;

    let policies = IamAccessPoliciesClient::new(base)?;
    let _assigned = policies
        .assign_scope("user@example.com", "view_only_admin", &scope.name, None)
        .await?;
    Ok(())
}
```

`AIGatewayClient` exposes `gateway.iam_scopes()`, `gateway.iam_access_policies()`, and `gateway.workspace_service(endpoint)` (with admitted IAM scopes and access policies wired automatically for 4-step provisioning; see [docs/PROVISIONING.md](docs/PROVISIONING.md)).

---

## Guides & Reference

- **Getting started:** [Foundation](docs/FOUNDATION.md), [Configuration](docs/CONFIGURATION.md), [OAuth](docs/OAUTH.md), [Errors](docs/ERRORS.md), [Models](docs/MODELS.md)
- **Product planes:** [Scanning](docs/SCANNING.md), [Management](docs/MANAGEMENT.md), [IAM](docs/IAM.md), [DLP](docs/DLP.md), [Model Security](docs/MODEL_SECURITY.md), [Red Team](docs/RED_TEAM.md), [Red Team Resources](docs/RED_TEAM_RESOURCES.md), [AI Gateway](docs/GATEWAY.md), [Gateway Controls](docs/GATEWAY_CONTROL.md), [Gateway Runtime](docs/GATEWAY_RUNTIME.md), [AgentGuard](docs/AGENTGUARD.md), [Realtime](docs/REALTIME.md)
- **Shared mechanics:** [Validation](docs/VALIDATION.md), [Pagination](docs/PAGINATION.md), [Streaming](docs/STREAMING.md), [Provisioning & Recovery](docs/PROVISIONING.md), [Observability](docs/OBSERVABILITY.md), [Response Defaults](docs/RESPONSE_DEFAULTS.md)

---

## Releases & Qualification

- **Latest release:** `0.7.0` — fixes IAM scope-to-workspace binding (`resource_type: "airs_workspace"` + workspace UUID, omitted unset `metadata`), adds `IamScopeResourceType` and `bind_resource` / `unbind_workspace` / `unbind_resource`, and adds 4-step `WorkspaceServiceClient::provision`. See [CHANGELOG.md](CHANGELOG.md), [0.7.0 release qualification](docs/releases/0.7.0/README.md), and [registry verification](docs/releases/0.7.0/registry.json).
- **Previous releases:** `0.6.0` ([qualification](docs/releases/0.6.0/README.md), [registry](docs/releases/0.6.0/registry.json)), `0.5.0` ([qualification](docs/releases/0.5.0/README.md), [registry](docs/releases/0.5.0/registry.json)), `0.4.0` ([qualification](docs/releases/0.4.0/README.md)), `0.3.0` ([qualification](docs/releases/0.3.0/README.md)), `0.2.6` ([registry](docs/releases/0.2.6/registry.json)). Historical baseline parity covers all 448 concrete methods and 3,820 exports in frozen `@cdot65/prisma-airs-sdk` `0.34.0` ([operation matrix](contracts/native-operations.json), [export ledger](contracts/native-exports.json)).
- **Qualification boundaries:** Offline contract suites, platform evidence ([PLATFORMS.md](docs/PLATFORMS.md)), dependency policy ([DEPENDENCIES.md](docs/DEPENDENCIES.md)), packaging verification ([PACKAGING.md](docs/PACKAGING.md)), live acceptance ([LIVE_ACCEPTANCE.md](docs/LIVE_ACCEPTANCE.md)), stability ([STABILITY.md](docs/STABILITY.md)), and security ([SECURITY.md](docs/SECURITY.md)) are recorded separately.

---

## Development

- Repository development guide: [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md)
- Release boundaries and publication procedure: [docs/RELEASE.md](docs/RELEASE.md)
- Coding-agent instructions: [AGENTS.md](AGENTS.md) and [CLAUDE.md](CLAUDE.md)

Maintained by `cdot65`. Project-owned source code is licensed under [Apache-2.0](LICENSE) with retained third-party notices in [NOTICE](NOTICE).
