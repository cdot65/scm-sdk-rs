# Installation

`scm-sdk` is a native async Rust SDK for Strata Cloud Manager covering Prisma
AIRS, Prisma Access (SASE, ZTNA, ADEM), Prisma Access Browser, Strata Config &
Operations (NGFW + SASE), and shared IAM, Tenancy, Subscription, and DLP
services. Use Cargo to install it; your application does not need
Node.js or any Python/TypeScript SDK.

## Requirements

- Rust **1.89 or newer**.
- An application-owned Tokio runtime for async API calls.
- Credentials and access to the service you intend to call.

The SDK creates no runtime or background credential-loading process. Product
constructors do not read environment variables or tenant registration files.

## Add the dependency

Use the `scm` dependency alias so imports begin with `scm::`:

```toml
[dependencies]
scm = { package = "scm-sdk", version = "=0.10.0" }
tokio = { version = "1", features = ["macros", "rt"] }
```

The exact version pin makes upgrades explicit. The package name remains
`scm-sdk`; without the alias, its Rust import name is `scm_sdk`.

Default features enable AIRS scanning and the reqwest HTTP transport. This is
enough for the [quick start](/getting-started/quick-start).

## Select product features

Add the features your application uses:

```toml
[dependencies]
scm = { package = "scm-sdk", version = "=0.10.0", features = ["management", "red-team", "model-security"] }
tokio = { version = "1", features = ["macros", "rt"] }
```

Cargo features are additive. That configuration retains default scanning and
HTTP transport alongside the three selected product clients.

| Feature | Enables |
| --- | --- |
| `scan` | AIRS runtime scanning; enabled by default. |
| `reqwest-transport` | Default HTTP adapter with TLS verification; enabled by default. |
| `management` | AIRS management clients; also enables `dlp`. |
| `red-team` | AIRS Red Teaming clients. |
| `model-security` | AIRS Model Security clients. |
| `gateway` | AI Gateway clients; also enables `iam`. |
| `dlp` | Shared DLP clients. |
| `iam` | Full shared IAM clients (`IamClient`, scopes, access policies, service accounts + rotation, users, roles, custom roles, permissions, permission sets, OAuth `userinfo`). |
| `tenancy` | Shared SCM Tenancy Service Groups (`shared::tenancy`). |
| `subscription` | Shared SCM Subscription Instances & Licenses (`shared::subscription`). |
| `prisma-access` | Prisma Access SASE clients (`deployment`, `mobile_agent`, `insights`, `ztna`, `adem`). Granular: `prisma-access-deployment`, `prisma-access-mobile-agent`, `prisma-access-insights`, `prisma-access-ztna`, `prisma-access-adem`. |
| `prisma-browser` | Prisma Access Browser Management Console (`prisma_browser`, 13 subclients, 126 operations, plus `PrismaAccessClient::browser()`). |
| `strata` | Strata Cloud Manager clients (`operations`, `setup`, `objects`, `security`, `identity`, `network`, `incidents`; 75 services + Commit/Jobs). Granular: `strata-operations`, `strata-setup`, `strata-objects`, `strata-security`, `strata-identity`, `strata-network`, `strata-incidents`. |
| `models` | Typed models of every product, without their clients. |
| `models-<family>` | One product family's typed models without its client; see below. |
| `agentguard` | Experimental AgentGuard integration. |
| `realtime` | Experimental realtime interfaces with a caller-supplied connector; also enables `gateway`. |
| `ws-transport` | Native realtime WebSocket connector; also enables `realtime`. |
| `tracing` | Optional metadata-only tracing; your application installs the subscriber. |

For a Red Teaming application that does not need scanning:

```toml
scm = { package = "scm-sdk", version = "=0.10.0", default-features = false, features = ["reqwest-transport", "red-team"] }
```

Disabling `reqwest-transport` means supplying your own HTTP transport. HTTP and
WebSocket connectors have separate proxy and TLS configuration.

## Model features

Since **0.4.0** a product feature compiles only its own typed models, so a
single-product build no longer compiles every product's models. Each family's
models also have their own feature:

| Feature | Models | Enabled by |
| --- | --- | --- |
| `models-scan` | `airs::scan::models` | `scan` |
| `models-management` | `airs::management::models` | `management` |
| `models-model-security` | `airs::model_security::models` | `model-security` |
| `models-red-team` | `airs::red_team::models` | `red-team` |
| `models-gateway` | `airs::gateway::models` | `gateway` |
| `models-agentguard` | `airs::agentguard::models` | `agentguard` |
| `models-dlp` | `dlp::models` | `dlp`, and `management` through `dlp` |
| `models-iam` | `shared::iam::models` | `iam`, and `gateway` through `iam` |
| `models-tenancy` | `shared::tenancy::models` | `tenancy` |
| `models-subscription` | `shared::subscription::models` | `subscription` |
| `models-prisma-access` *(or granular `models-prisma-access-*`)* | `prisma_access::<domain>::models` | `prisma-access` *(or matching granular feature)* |
| `models-prisma-browser` | `prisma_browser::models` | `prisma-browser` |
| `models-strata` *(or granular `models-strata-*`)* | `strata::<domain>::models` | `strata` *(or matching granular feature)* |
| `models-core` | `shared::models` | Every feature above |
| `models` | All of the above | — |

**Breaking change from 0.3.0:** before 0.4.0 every product feature enabled all
model namespaces. With the default features, for example,
`scm_sdk::airs::gateway::models` now needs `gateway`, `models-gateway` or
`models`. To keep every namespace, add `models`; its meaning is unchanged. No
model, field or public path changed, and wire behavior is identical.

## Next steps

- [Make a first scan request](/getting-started/quick-start).
- [Choose credentials and endpoints](/getting-started/configuration).
- [Load selected environment variables](/getting-started/environment-variables).
- [Explore the product scope](/products/overview).
- [Browse the Rust API reference](/reference/api/).
