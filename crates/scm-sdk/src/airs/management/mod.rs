//! AIRS management, authenticated with immutable SCM OAuth service credentials.
#[cfg(feature = "models-management")]
mod exception_pattern_models;
/// Typed contracts of this family. Enabled by `models-management`, by the product feature
/// and by `models`.
#[cfg(feature = "models-management")]
pub mod models {
    pub use super::exception_pattern_models::{CreateExceptionPatternRequest, ExceptionPattern};
    pub use crate::models::management::*;
}
#[cfg(feature = "management")]
mod api_keys;
#[cfg(feature = "management")]
mod customer_apps;
#[cfg(feature = "management")]
mod dashboard;
#[cfg(feature = "management")]
mod exception_patterns;
#[cfg(feature = "management")]
mod inventory;
#[cfg(feature = "management")]
mod oauth_management;
#[cfg(feature = "management")]
mod profiles;
#[cfg(feature = "management")]
mod topics;
#[cfg(feature = "management")]
use crate::{
    Client, Endpoint, Error, ErrorKind, RawRequest, RequestOptions, Result,
    data::{FiniteNumber, Optional},
    engine::AuthKind,
};
#[cfg(feature = "management")]
pub use api_keys::{ApiKeyListAllOptions, ApiKeysClient};
#[cfg(feature = "management")]
pub use customer_apps::{CustomerAppListAllOptions, CustomerAppsClient};
#[cfg(feature = "management")]
pub use dashboard::*;
#[cfg(feature = "management")]
pub use exception_pattern_models::{CreateExceptionPatternRequest, ExceptionPattern};
#[cfg(feature = "management")]
pub use exception_patterns::ExceptionPatternsClient;
#[cfg(feature = "management")]
pub use inventory::*;
#[cfg(feature = "management")]
pub use oauth_management::{GetTokenOptions, OAuthManagementClient};
#[cfg(feature = "management")]
pub use profiles::{PaginationOptions, ProfileListAllOptions, ProfilesClient};
#[cfg(feature = "management")]
use serde::{Serialize, de::DeserializeOwned};
#[cfg(feature = "management")]
use std::sync::Arc;
#[cfg(feature = "management")]
pub use topics::{TopicListAllOptions, TopicListOptions, TopicsClient};

#[cfg(feature = "management")]
const WORKSPACE_HEADER: &str = "x-workspace-id";

/// Default workspace identifier sent as `x-workspace-id` on workspace-scoped
/// AIRS management requests when no explicit workspace is selected.
#[cfg(feature = "management")]
pub const DEFAULT_WORKSPACE_ID: &str = "workspace_default";

/// Management client plus the caller's workspace selection.
///
/// Workspace-scoped AIRS management resource clients always send `x-workspace-id`,
/// defaulting to [`DEFAULT_WORKSPACE_ID`] (`"workspace_default"`) when no explicit
/// workspace is selected. Unscoped clients (`dashboard`, `deployment_profiles`,
/// `dlp_profiles`, `oauth`, and canonical `dlp`) hold a plain [`Client`] and never
/// send `x-workspace-id`.
#[cfg(feature = "management")]
#[derive(Clone)]
pub(super) struct Scoped {
    client: Client,
    workspace: Option<Arc<str>>,
}
#[cfg(feature = "management")]
impl std::ops::Deref for Scoped {
    type Target = Client;
    fn deref(&self) -> &Client {
        &self.client
    }
}
#[cfg(feature = "management")]
impl std::fmt::Debug for Scoped {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Scoped")
            .field("client", &self.client)
            .field("workspace_selected", &self.workspace.is_some())
            .finish()
    }
}
#[cfg(feature = "management")]
impl Scoped {
    pub(super) fn new(client: Client) -> Self {
        Self {
            client,
            workspace: None,
        }
    }
    /// Select a workspace. The identifier is an opaque visible-ASCII token.
    pub(super) fn with_workspace(&self, workspace_id: &str) -> Result<Self> {
        if workspace_id.is_empty()
            || workspace_id.len() > 256
            || !workspace_id.bytes().all(|byte| byte.is_ascii_graphic())
        {
            return Err(Error::new(ErrorKind::Validation));
        }
        Ok(Self {
            client: self.client.clone(),
            workspace: Some(workspace_id.into()),
        })
    }
    pub(super) fn with_default_workspace(&self) -> Self {
        Self::new(self.client.clone())
    }
    pub(super) fn workspace_id(&self) -> &str {
        self.workspace.as_deref().unwrap_or(DEFAULT_WORKSPACE_ID)
    }
    pub(super) fn plain(&self) -> &Client {
        &self.client
    }
    fn scope(&self, request: RawRequest) -> Result<RawRequest> {
        request.header(WORKSPACE_HEADER, self.workspace_id())
    }
    pub(super) async fn send_contract<R: DeserializeOwned>(
        &self,
        request: RawRequest,
        schema: &str,
        options: Option<&RequestOptions>,
    ) -> Result<R> {
        self.client
            .send_contract(self.scope(request)?, schema, options)
            .await
    }
    pub(super) async fn send_model<T: Serialize, R: DeserializeOwned>(
        &self,
        request: RawRequest,
        body: &T,
        request_schema: &str,
        response_schema: &str,
        options: Option<&RequestOptions>,
    ) -> Result<R> {
        self.client
            .send_model(
                self.scope(request)?,
                body,
                request_schema,
                response_schema,
                options,
            )
            .await
    }
    pub(super) async fn send_json<R: DeserializeOwned>(
        &self,
        request: RawRequest,
        options: Option<&RequestOptions>,
    ) -> Result<R> {
        self.client.send_json(self.scope(request)?, options).await
    }
}

/// Product resource clients share one identity, transport, session and destination policy.
#[cfg(feature = "management")]
#[derive(Clone, Debug)]
pub struct ManagementClient {
    client: Scoped,
    dashboard_client: Client,
}
#[cfg(feature = "management")]
impl ManagementClient {
    /// Create AIRS management resource clients from a configured SCM OAuth client.
    ///
    /// Enable `management`. The supplied endpoint is the AIRS management base;
    /// dashboard requests derive their tenant header from the same OAuth identity.
    /// Workspace-scoped resource clients (`profiles`, `topics`, `api_keys`,
    /// `customer_apps`, `scan_logs`, and `exception_patterns`) send
    /// `x-workspace-id` defaulting to [`DEFAULT_WORKSPACE_ID`] (`"workspace_default"`).
    ///
    /// ```no_run
    /// use scm_sdk::{Client, Result, airs::management::{ManagementClient, PaginationOptions}};
    /// async fn profile_page(oauth: Client) -> Result<()> {
    ///     let management = ManagementClient::new(oauth)?;
    ///     let _page = management.profiles().list(PaginationOptions::default(), None).await?;
    ///     Ok(())
    /// }
    /// ```
    pub fn new(client: Client) -> Result<Self> {
        client.require_auth(AuthKind::OAuth)?;
        let dashboard_client = client.with_tsg_header(true)?;
        Ok(Self {
            client: Scoped::new(client),
            dashboard_client,
        })
    }
    /// Borrow the shared AIRS management client and its cancellation session.
    pub fn client(&self) -> &Client {
        self.client.plain()
    }
    /// Select the workspace sent as `x-workspace-id` for workspace-scoped resource
    /// clients created from this facade (`profiles`, `topics`, `api_keys`,
    /// `customer_apps`, `scan_logs`, and `exception_patterns`).
    ///
    /// Unscoped clients (`dashboard`, `deployment_profiles`, `dlp_profiles`, `oauth`,
    /// and canonical `dlp`) never carry `x-workspace-id`. The identifier must be a
    /// non-empty visible-ASCII token of at most 256 bytes.
    pub fn with_workspace(&self, workspace_id: &str) -> Result<Self> {
        Ok(Self {
            client: self.client.with_workspace(workspace_id)?,
            dashboard_client: self.dashboard_client.clone(),
        })
    }
    /// Reset workspace-scoped resource clients to [`DEFAULT_WORKSPACE_ID`] (`"workspace_default"`).
    pub fn with_default_workspace(&self) -> Self {
        Self {
            client: self.client.with_default_workspace(),
            dashboard_client: self.dashboard_client.clone(),
        }
    }
    /// The workspace identifier sent as `x-workspace-id` on workspace-scoped requests.
    pub fn workspace_id(&self) -> &str {
        self.client.workspace_id()
    }
    /// Override only the dashboard origin/base path, subject to the shared policy.
    pub fn with_dashboard_endpoint(mut self, endpoint: Endpoint) -> Result<Self> {
        self.dashboard_client = self.dashboard_client.with_endpoint(endpoint)?;
        Ok(self)
    }
    /// Access security profiles using the configured management endpoint.
    pub fn profiles(&self) -> ProfilesClient {
        ProfilesClient {
            client: self.client.clone(),
        }
    }
    /// Access custom topics and topic associations.
    pub fn topics(&self) -> TopicsClient {
        TopicsClient {
            client: self.client.clone(),
        }
    }
    /// Access AIRS scan API keys for this OAuth tenant.
    pub fn api_keys(&self) -> ApiKeysClient {
        ApiKeysClient {
            client: self.client.clone(),
        }
    }
    /// Access customer applications for this OAuth tenant.
    pub fn customer_apps(&self) -> CustomerAppsClient {
        CustomerAppsClient {
            client: self.client.clone(),
        }
    }
    /// Access dashboard reads through the explicitly scoped dashboard endpoint.
    pub fn dashboard(&self) -> DashboardClient {
        DashboardClient {
            client: self.dashboard_client.clone(),
        }
    }
    /// Access deployment profile inventory.
    pub fn deployment_profiles(&self) -> DeploymentProfilesClient {
        DeploymentProfilesClient {
            client: self.client.plain().clone(),
        }
    }
    /// Access the legacy AIRS management DLP profile listing.
    pub fn dlp_profiles(&self) -> DlpProfilesClient {
        DlpProfilesClient {
            client: self.client.plain().clone(),
        }
    }
    /// Access scan-log inventory with the management client's request bounds.
    pub fn scan_logs(&self) -> ScanLogsClient {
        ScanLogsClient {
            client: self.client.clone(),
        }
    }
    /// Access workspace-scoped exception patterns (`/v1/mgmt/exceptionpattern`).
    pub fn exception_patterns(&self) -> ExceptionPatternsClient {
        ExceptionPatternsClient {
            client: self.client.clone(),
        }
    }
    /// Access explicit token-management operations using the shared OAuth identity.
    pub fn oauth(&self) -> Result<OAuthManagementClient> {
        OAuthManagementClient::new(self.client.plain().clone())
    }
    /// Canonical DLP requires its own explicitly admitted endpoint.
    pub fn dlp(&self, endpoint: Endpoint) -> Result<crate::dlp::DlpClient> {
        crate::dlp::DlpClient::new(self.client.plain().with_endpoint(endpoint)?)
    }
}
#[cfg(feature = "management")]
fn tenant(client: &Client) -> Result<&str> {
    client
        .oauth_context()
        .map(|context| context.tsg_id())
        .ok_or_else(|| Error::new(ErrorKind::Authentication))
}
#[cfg(feature = "management")]
fn uuid(value: &str) -> Result<()> {
    if crate::data::is_uuid(value) {
        Ok(())
    } else {
        Err(Error::new(ErrorKind::Validation))
    }
}
#[cfg(feature = "management")]
const ECMASCRIPT_WHITESPACE: &[char] = &[
    '\u{0009}', '\u{000a}', '\u{000b}', '\u{000c}', '\u{000d}', '\u{0020}', '\u{00a0}', '\u{1680}',
    '\u{2000}', '\u{2001}', '\u{2002}', '\u{2003}', '\u{2004}', '\u{2005}', '\u{2006}', '\u{2007}',
    '\u{2008}', '\u{2009}', '\u{200a}', '\u{2028}', '\u{2029}', '\u{202f}', '\u{205f}', '\u{3000}',
    '\u{feff}',
];
#[cfg(feature = "management")]
fn nonblank(value: &str) -> Result<()> {
    if value.trim_matches(ECMASCRIPT_WHITESPACE).is_empty() {
        Err(Error::new(ErrorKind::Validation))
    } else {
        Ok(())
    }
}
#[cfg(feature = "management")]
fn next_offset(value: Optional<FiniteNumber>) -> Result<Option<u64>> {
    match value {
        Optional::Unset => Ok(None),
        Optional::Value(value) => match value.as_f64() {
            Some(0.0) => Ok(None),
            Some(n) if n > 0.0 && n.fract() == 0.0 && n <= 9_007_199_254_740_991.0 => {
                Ok(Some(n as u64))
            }
            _ => Err(Error::new(ErrorKind::Decode)),
        },
    }
}
#[cfg(feature = "management")]
fn optional_items<T>(value: Optional<Vec<T>>) -> Vec<T> {
    value.into_option().unwrap_or_default()
}
