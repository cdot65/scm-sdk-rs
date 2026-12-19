//! Distinct SCM OAuth, runtime-key, and public Gateway credential planes.
#[cfg(feature = "realtime")]
pub use crate::realtime::{
    GatewayRealtimeConnection, GatewayRealtimeOptions, GatewayRealtimeReceiver,
    GatewayRealtimeSender, GatewayWebSocket, GatewayWebSocketFactory, WebSocketConnector,
};
/// Typed contracts of this family. Enabled by `models-gateway`, by the product feature
/// and by `models`.
#[cfg(feature = "models-gateway")]
pub mod models {
    pub use crate::models::gateway::*;
    /// Schemas of the official Prisma AIRS AI Gateway specification for the
    /// operations added after the 0.34.0 baseline.
    pub use crate::models::gateway_official as official;
}
/// Root of one pinned official operation contract (`query`, `body` or `response`).
#[cfg(feature = "gateway")]
macro_rules! official_root {
    ($operation:literal, $part:literal) => {
        concat!("vendor:ai-gateway:22c32c3:", $operation, ":", $part)
    };
}
#[cfg(feature = "gateway")]
mod admin_guardrails;
#[cfg(feature = "gateway")]
mod api_keys;
#[cfg(feature = "gateway")]
mod audit_logs;
#[cfg(feature = "gateway")]
mod common;
#[cfg(feature = "gateway")]
mod configs;
#[cfg(feature = "gateway")]
mod deployments;
#[cfg(feature = "gateway")]
mod egress_allowlist;
#[cfg(feature = "gateway")]
mod guardrails;
#[cfg(feature = "gateway")]
mod helpers;
#[cfg(feature = "gateway")]
mod integrations;
#[cfg(feature = "gateway")]
mod log_exports;
#[cfg(feature = "gateway")]
mod mcp_integrations;
#[cfg(feature = "gateway")]
mod mcp_servers;
#[cfg(feature = "gateway")]
mod mcp_tags;
#[cfg(feature = "gateway")]
mod model_pricing;
#[cfg(feature = "gateway")]
mod organisations;
#[cfg(feature = "gateway")]
mod plugins;
#[cfg(feature = "gateway")]
mod providers;
#[cfg(feature = "gateway")]
mod provision;
#[cfg(feature = "gateway")]
mod rate_limits;
#[cfg(feature = "gateway")]
mod runtime;
#[cfg(feature = "gateway")]
mod secret_references;
#[cfg(feature = "gateway")]
mod telemetry;
#[cfg(feature = "gateway")]
mod usage_limits;
#[cfg(feature = "gateway")]
mod workspace_service;
#[cfg(feature = "gateway")]
mod workspaces;
#[cfg(feature = "gateway")]
pub use crate::routing::{GatewayRouting, RuntimeReplay};
#[cfg(feature = "gateway")]
pub use admin_guardrails::*;
#[cfg(feature = "gateway")]
pub use api_keys::*;
#[cfg(feature = "gateway")]
pub use audit_logs::*;
#[cfg(feature = "gateway")]
pub use common::{
    AIGatewayPlane, AIGatewayWorkspaceGetOptions, AIGatewayWorkspaceListOptions,
    AIGatewayWorkspaceScopedListOptions, AIGatewayWorkspaceStatus,
};
#[cfg(feature = "gateway")]
pub use configs::*;
#[cfg(feature = "gateway")]
pub use deployments::*;
#[cfg(feature = "gateway")]
pub use egress_allowlist::*;
#[cfg(feature = "gateway")]
pub use guardrails::*;
#[cfg(feature = "gateway")]
pub use helpers::*;
#[cfg(feature = "gateway")]
pub use integrations::*;
#[cfg(feature = "gateway")]
pub use log_exports::*;
#[cfg(feature = "gateway")]
pub use mcp_integrations::*;
#[cfg(feature = "gateway")]
pub use mcp_servers::*;
#[cfg(feature = "gateway")]
pub use mcp_tags::mcp_tags_filter;
#[cfg(feature = "gateway")]
pub use model_pricing::*;
#[cfg(feature = "gateway")]
pub use organisations::*;
#[cfg(feature = "gateway")]
pub use plugins::*;
#[cfg(feature = "gateway")]
pub use providers::*;
#[cfg(feature = "gateway")]
pub use provision::*;
#[cfg(feature = "gateway")]
pub use rate_limits::*;
#[cfg(feature = "gateway")]
pub use runtime::*;
#[cfg(feature = "gateway")]
pub use secret_references::*;
#[cfg(feature = "gateway")]
pub use telemetry::*;
#[cfg(feature = "gateway")]
pub use usage_limits::*;
#[cfg(feature = "gateway")]
pub use workspace_service::*;
#[cfg(feature = "gateway")]
pub use workspaces::*;
#[cfg(feature = "gateway")]
#[derive(Clone, Debug)]
/// SCM OAuth control-plane resources with separately admitted admin and IAM bases.
pub struct AIGatewayClient {
    data: crate::Client,
    admin: crate::Client,
    iam: crate::shared::iam::IamScopesClient,
    iam_access_policies: crate::shared::iam::IamAccessPoliciesClient,
    runtime: Option<RuntimeClient>,
    workspace: Option<common::WorkspaceId>,
}
#[cfg(feature = "gateway")]
impl AIGatewayClient {
    /// Share one scoped SCM identity across explicitly admitted control-plane endpoints.
    ///
    /// Enable `gateway`. The OAuth client selects the data base; its policy must
    /// also admit admin and IAM. Runtime inference has separate credentials.
    ///
    /// ```no_run
    /// use scm_sdk::{Client, Endpoint, Result,
    ///     airs::gateway::{AIGatewayClient, AIGatewayWorkspaceScopedListOptions}};
    /// async fn service_keys(
    ///     oauth: Client, admin: Endpoint, iam: Endpoint, workspace_id: &str,
    /// ) -> Result<()> {
    ///     let gateway = AIGatewayClient::new(oauth, admin, iam)?;
    ///     let query = AIGatewayWorkspaceScopedListOptions::new(workspace_id);
    ///     let _keys = gateway.api_keys().list_service(&query, None).await?;
    ///     Ok(())
    /// }
    /// ```
    pub fn new(
        data: crate::Client,
        admin_endpoint: crate::Endpoint,
        iam_endpoint: crate::Endpoint,
    ) -> crate::Result<Self> {
        let data = common::oauth(data)?;
        let admin = data.with_endpoint(admin_endpoint)?;
        let iam_client = data.with_endpoint(iam_endpoint)?;
        let iam = crate::shared::iam::IamScopesClient::new(iam_client.clone())?;
        let iam_access_policies = crate::shared::iam::IamAccessPoliciesClient::new(iam_client)?;
        Ok(Self {
            data,
            admin,
            iam,
            iam_access_policies,
            runtime: None,
            workspace: None,
        })
    }
    /// Select the workspace for control-plane resource clients created from this facade.
    ///
    /// The official specification requires a `workspace_id` query parameter on
    /// control-plane operations for configs, guardrails, MCP servers, providers
    /// and rate and usage limits. After a selection those requests carry it,
    /// unless the call supplies its own `workspace_id`. Without a selection
    /// requests are sent exactly as before. The identifier is a workspace UUID.
    ///
    /// ```no_run
    /// use scm_sdk::{Result, airs::gateway::AIGatewayClient};
    /// async fn guardrail(gateway: &AIGatewayClient, workspace_id: &str, id: &str) -> Result<()> {
    ///     let scoped = gateway.with_workspace(workspace_id)?;
    ///     let _guardrail = scoped.guardrails().get(id, None).await?;
    ///     Ok(())
    /// }
    /// ```
    pub fn with_workspace(&self, workspace_id: &str) -> crate::Result<Self> {
        let mut scoped = self.clone();
        scoped.workspace = Some(common::WorkspaceId::new(workspace_id)?);
        Ok(scoped)
    }
    /// Stop adding a workspace to control-plane requests.
    pub fn without_workspace(&self) -> Self {
        let mut plain = self.clone();
        plain.workspace = None;
        plain
    }
    /// The selected workspace, if any.
    pub fn workspace_id(&self) -> Option<&str> {
        self.workspace.as_ref().map(common::WorkspaceId::as_str)
    }
    fn scoped(&self) -> common::Scoped {
        common::Scoped::with_workspace(self.data.clone(), self.workspace.clone())
    }
    /// Borrow the OAuth data-plane client and its shared session.
    pub fn client(&self) -> &crate::Client {
        &self.data
    }
    /// Attach a separately constructed runtime-key client. SCM OAuth is never copied into it.
    pub fn with_runtime(mut self, runtime: RuntimeClient) -> Self {
        self.runtime = Some(runtime);
        self
    }
    /// Return the attached runtime client, or a configuration error if none was attached.
    pub fn inference(&self) -> crate::Result<RuntimeClient> {
        self.runtime
            .clone()
            .ok_or_else(|| crate::Error::new(crate::ErrorKind::Configuration))
    }
    /// Return the same separately authenticated client used for runtime resources.
    pub fn runtime_resources(&self) -> crate::Result<RuntimeClient> {
        self.inference()
    }
    /// Access unified tenant IAM services at the explicitly selected IAM base.
    pub fn iam(&self) -> crate::shared::iam::IamClient {
        crate::shared::iam::IamClient::new(self.iam.client().clone())
            .expect("gateway IAM client is already validated")
    }
    /// Access tenant scope operations at the explicitly selected IAM base.
    pub fn iam_scopes(&self) -> crate::shared::iam::IamScopesClient {
        self.iam.clone()
    }
    /// Access tenant IAM access policy operations at the explicitly selected IAM base.
    pub fn iam_access_policies(&self) -> crate::shared::iam::IamAccessPoliciesClient {
        self.iam_access_policies.clone()
    }
    /// Access workspace reads and explicit admin-plane provisioning workflows.
    pub fn workspaces(&self) -> AIGatewayWorkspacesClient {
        AIGatewayWorkspacesClient {
            client: self.data.clone(),
            admin: self.admin.clone(),
            iam: Some(self.iam.clone()),
        }
    }
    pub fn guardrails(&self) -> AIGatewayGuardrailsClient {
        AIGatewayGuardrailsClient {
            client: self.scoped(),
            admin: Some(self.admin.clone()),
        }
    }
    pub fn telemetry(&self) -> AIGatewayTelemetryClient {
        AIGatewayTelemetryClient {
            client: self.data.clone(),
        }
    }
    pub fn configs(&self) -> AIGatewayConfigsClient {
        AIGatewayConfigsClient {
            client: self.scoped(),
        }
    }
    pub fn deployments(&self) -> AIGatewayDeploymentsClient {
        AIGatewayDeploymentsClient {
            client: self.admin.clone(),
        }
    }
    pub fn organisations(&self) -> AIGatewayOrganisationsClient {
        AIGatewayOrganisationsClient {
            client: self.admin.clone(),
        }
    }
    pub fn providers(&self) -> AIGatewayProvidersClient {
        AIGatewayProvidersClient {
            client: self.scoped(),
        }
    }
    pub fn rate_limits(&self) -> AIGatewayRateLimitsClient {
        AIGatewayRateLimitsClient {
            client: self.scoped(),
        }
    }
    pub fn log_exports(&self) -> AIGatewayLogExportsClient {
        AIGatewayLogExportsClient {
            client: self.data.clone(),
        }
    }
    pub fn api_keys(&self) -> AIGatewayApiKeysClient {
        AIGatewayApiKeysClient {
            client: self.data.clone(),
        }
    }
    pub fn integrations(&self) -> AIGatewayIntegrationsClient {
        AIGatewayIntegrationsClient {
            client: self.admin.clone(),
        }
    }
    pub fn mcp_servers(&self) -> AIGatewayMcpServersClient {
        AIGatewayMcpServersClient {
            client: self.scoped(),
        }
    }
    pub fn mcp_integrations(&self) -> AIGatewayMcpIntegrationsClient {
        AIGatewayMcpIntegrationsClient {
            client: self.admin.clone(),
        }
    }
    pub fn admin_guardrails(&self) -> AIGatewayAdminGuardrailsClient {
        AIGatewayAdminGuardrailsClient {
            client: self.admin.clone(),
        }
    }
    pub fn usage_limits(&self) -> AIGatewayUsageLimitsClient {
        AIGatewayUsageLimitsClient {
            client: self.scoped(),
        }
    }
    pub fn secret_references(&self) -> AIGatewaySecretReferencesClient {
        AIGatewaySecretReferencesClient {
            client: self.admin.clone(),
        }
    }
    pub fn plugins(&self) -> AIGatewayPluginsClient {
        AIGatewayPluginsClient {
            client: self.admin.clone(),
        }
    }
    /// Access the organisation egress allowlist on the admin plane.
    pub fn egress_allowlist(&self) -> AIGatewayEgressAllowlistClient {
        AIGatewayEgressAllowlistClient {
            client: self.admin.clone(),
        }
    }
    /// Reach the Workspace Service at its own explicitly admitted endpoint.
    ///
    /// The client's destination policy must admit `endpoint`. The same OAuth
    /// identity is used; the tenant routing header is not sent on Workspace
    /// Service requests. This client's admitted IAM scope and access-policy
    /// clients are attached automatically so [`WorkspaceServiceClient::provision`]
    /// works without additional IAM configuration.
    pub fn workspace_service(
        &self,
        endpoint: crate::Endpoint,
    ) -> crate::Result<WorkspaceServiceClient> {
        let mut service = WorkspaceServiceClient::new(self.data.with_endpoint(endpoint)?)?;
        service.iam = Some(self.iam.clone());
        service.iam_access_policies = Some(self.iam_access_policies.clone());
        Ok(service)
    }
    pub fn audit_logs(&self) -> AIGatewayAuditLogsClient {
        AIGatewayAuditLogsClient {
            client: self.admin.clone(),
        }
    }
}
#[cfg(feature = "gateway")]
pub type GatewayClient = AIGatewayClient;

/// Experimental, explicitly configured Portkey control-plane access policies.
#[cfg(feature = "gateway")]
pub mod access_policies;
#[cfg(feature = "gateway")]
pub use access_policies::AccessPoliciesClient;
