---
title: Rust Examples
---

# Rust examples

Examples are included with the crate source. Offline examples validate models without credentials or service calls. Examples that contact a service use an application-owned runtime and explicit credentials; review their environment inputs and Cargo features before running them because they can create billable or persistent resources.

- [Access Policies](https://github.com/cdot65/scm-sdk-rs/blob/v0.10.0/crates/scm-sdk/examples/access_policies.rs)
- [Directional Profiles](https://github.com/cdot65/scm-sdk-rs/blob/v0.10.0/crates/scm-sdk/examples/directional_profiles.rs) — offline; see the [guide](/airs/directional-profiles).
- [Foundation](https://github.com/cdot65/scm-sdk-rs/blob/v0.10.0/crates/scm-sdk/examples/foundation.rs)
- [Gateway](https://github.com/cdot65/scm-sdk-rs/blob/v0.10.0/crates/scm-sdk/examples/gateway.rs)
- [Management](https://github.com/cdot65/scm-sdk-rs/blob/v0.10.0/crates/scm-sdk/examples/management.rs)
- [Model And Red Team](https://github.com/cdot65/scm-sdk-rs/blob/v0.10.0/crates/scm-sdk/examples/model_and_red_team.rs)
- [Pagination](https://github.com/cdot65/scm-sdk-rs/blob/v0.10.0/crates/scm-sdk/examples/pagination.rs)
- [Prisma Access](https://github.com/cdot65/scm-sdk-rs/blob/v0.10.0/crates/scm-sdk/examples/prisma_access.rs) — offline; exercises `PrismaAccessClient` across Deployment, Mobile Agent, and Insights (added in 0.8.0).
- [Realtime](https://github.com/cdot65/scm-sdk-rs/blob/v0.10.0/crates/scm-sdk/examples/realtime.rs)
- [Red Team Dataplane](https://github.com/cdot65/scm-sdk-rs/blob/v0.10.0/crates/scm-sdk/examples/red_team_dataplane.rs)
- [Red Team Management](https://github.com/cdot65/scm-sdk-rs/blob/v0.10.0/crates/scm-sdk/examples/red_team_management.rs)
- [Response Compatibility](https://github.com/cdot65/scm-sdk-rs/blob/v0.10.0/crates/scm-sdk/examples/response_compatibility.rs)
- [Response Defaults](https://github.com/cdot65/scm-sdk-rs/blob/v0.10.0/crates/scm-sdk/examples/response_defaults.rs)
- [Scan](https://github.com/cdot65/scm-sdk-rs/blob/v0.10.0/crates/scm-sdk/examples/scan.rs)
- [Spec Adoption](https://github.com/cdot65/scm-sdk-rs/blob/v0.10.0/crates/scm-sdk/examples/spec_adoption.rs) — offline; exercises one operation from each product family adopted in 0.3.0.
- [Strata Config](https://github.com/cdot65/scm-sdk-rs/blob/v0.10.0/crates/scm-sdk/examples/strata_config.rs) — offline; exercises `StrataClient` across Operations, Objects, Security, Network, and Incidents (added in 0.8.0).

The release qualification harness `live_qualification.rs` and the bounded MCP
tags acceptance harness `mcp_tags_live.rs` are excluded from the application
example list above; their execution and evidence rules are documented under
[Live Qualification](/developer/live-qualification).

Cargo declares these additional feature requirements:

| Example | Required feature |
| --- | --- |
| `access_policies` | `gateway` |
| `directional_profiles` | `management` |
| `mcp_tags_live` | `gateway`, `reqwest-transport` |
| `prisma_access` | `prisma-access` |
| `response_defaults` | `red-team` |
| `response_compatibility` | `red-team` |
| `red_team_management` | `red-team` |
| `spec_adoption` | `model-security`, `red-team`, `dlp`, `gateway` |
| `strata_config` | `strata` |

Other examples have no additional `required-features` declaration in Cargo.toml;
inspect each source for optional feature-gated demonstrations and inputs.
