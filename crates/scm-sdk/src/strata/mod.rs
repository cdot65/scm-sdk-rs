//! Strata Cloud Manager configuration, operations, and incidents parent namespace.
//!
//! Covers shared SCM domains (`operations`, `setup`, `objects`, `security`,
//! `identity`, `network`, `incidents`) used across both Prisma Access and NGFW
//! deployments.

#[cfg(any(
    feature = "strata-operations",
    feature = "strata-setup",
    feature = "strata-objects",
    feature = "strata-security",
    feature = "strata-identity",
    feature = "strata-network",
    feature = "strata-incidents"
))]
pub use crate::scm_config::{
    Container, DEFAULT_SASE_ENDPOINT, DEFAULT_STRATA_ENDPOINT, DEFAULT_STRATA_INSIGHTS_ENDPOINT,
    DEFAULT_STRATA_REGION, DEFAULT_STRATA_TOKEN_ENDPOINT, HEADER_PANW_REGION, HEADER_PRISMA_TENANT,
    JobPollOptions, ListOptions, ListPage, MoveDestination, RuleMoveRequest, Rulebase,
};

#[cfg(feature = "strata-incidents")]
pub mod incidents;
pub mod operations;
#[cfg(feature = "strata-setup")]
pub mod setup;

#[cfg(any(
    feature = "strata-operations",
    feature = "strata-setup",
    feature = "strata-objects",
    feature = "strata-security",
    feature = "strata-identity",
    feature = "strata-network",
    feature = "strata-incidents"
))]
use crate::{Client, Result};

/// Parent-level Strata Cloud Manager client facade.
///
/// Accepts either OAuth2 client-credentials (`AuthContext` against
/// [`DEFAULT_STRATA_TOKEN_ENDPOINT`]) or a caller-managed stateless bearer token
/// ([`crate::ClientBuilder::bearer_token`]).
#[cfg(any(
    feature = "strata-operations",
    feature = "strata-setup",
    feature = "strata-objects",
    feature = "strata-security",
    feature = "strata-identity",
    feature = "strata-network",
    feature = "strata-incidents"
))]
#[derive(Clone)]
pub struct StrataClient {
    client: Client,
    region: String,
    tenant_id: Option<String>,
}

#[cfg(any(
    feature = "strata-operations",
    feature = "strata-setup",
    feature = "strata-objects",
    feature = "strata-security",
    feature = "strata-identity",
    feature = "strata-network",
    feature = "strata-incidents"
))]
impl std::fmt::Debug for StrataClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StrataClient")
            .field("endpoint", self.client.endpoint())
            .field("region", &self.region)
            .field("has_tenant_id", &self.tenant_id.is_some())
            .finish_non_exhaustive()
    }
}

#[cfg(any(
    feature = "strata-operations",
    feature = "strata-setup",
    feature = "strata-objects",
    feature = "strata-security",
    feature = "strata-identity",
    feature = "strata-network",
    feature = "strata-incidents"
))]
impl StrataClient {
    /// Construct a Strata Cloud Manager client bound to the caller's endpoint and auth.
    ///
    /// Automatically derives `tenant_id` from [`Client::oauth_context`] when OAuth2 is used.
    pub fn new(client: Client) -> Result<Self> {
        client.require_auth(crate::engine::AuthKind::Strata)?;
        let tenant_id = client.oauth_context().map(|ctx| ctx.tsg_id().to_owned());
        Ok(Self {
            client,
            region: DEFAULT_STRATA_REGION.to_owned(),
            tenant_id,
        })
    }

    /// Set the `X-PANW-Region` routing header used by Incidents requests (default: `"americas"`).
    pub fn with_region(mut self, region: impl Into<String>) -> Result<Self> {
        let region = region.into();
        crate::scm_config::validate_region(&region)?;
        self.region = region;
        Ok(self)
    }

    /// Override or supply the numeric TSG ID sent in `prisma-tenant` headers.
    pub fn with_tenant_id(mut self, tsg_id: impl Into<String>) -> Result<Self> {
        let tsg_id = tsg_id.into();
        crate::scm_config::validate_tenant_id(&tsg_id)?;
        self.tenant_id = Some(tsg_id);
        Ok(self)
    }

    /// Borrow the underlying Strata API client.
    pub fn client(&self) -> &Client {
        &self.client
    }

    /// Active `X-PANW-Region` header value.
    pub fn region(&self) -> &str {
        &self.region
    }

    /// Active numeric TSG ID used for `prisma-tenant` headers, if known.
    pub fn tenant_id(&self) -> Option<&str> {
        self.tenant_id.as_deref()
    }

    /// Access Strata commit and job status operations.
    #[cfg(feature = "strata-operations")]
    pub fn operations(&self) -> operations::OperationsClient {
        operations::OperationsClient::from_client(self.client.clone())
    }

    /// Push candidate configuration changes (`POST /config/operations/v1/config-versions/candidate:push`).
    ///
    /// Non-replayable mutation: ambiguous post-send failures retain [`crate::RemoteOutcome::Unknown`].
    #[cfg(feature = "strata-operations")]
    pub async fn commit(
        &self,
        request: &operations::models::candidate_push::CandidatePushRequestModel,
        options: Option<&crate::RequestOptions>,
    ) -> Result<operations::models::candidate_push::CandidatePushResponseModel> {
        self.operations().commit(request, options).await
    }

    /// Push candidate configuration changes and wait for the resulting job to reach `"FIN"`.
    #[cfg(feature = "strata-operations")]
    pub async fn commit_and_wait(
        &self,
        request: &operations::models::candidate_push::CandidatePushRequestModel,
        poll: &JobPollOptions,
        options: Option<&crate::RequestOptions>,
    ) -> Result<(
        operations::models::candidate_push::CandidatePushResponseModel,
        Option<operations::models::jobs::JobStatusResponse>,
    )> {
        self.operations()
            .commit_and_wait(request, poll, options)
            .await
    }

    /// List SCM configuration jobs (`GET /config/operations/v1/jobs`), optionally filtering by `parent_id`.
    #[cfg(feature = "strata-operations")]
    pub async fn list_jobs(
        &self,
        limit: Option<u32>,
        offset: Option<u32>,
        parent_id: Option<&str>,
        options: Option<&crate::RequestOptions>,
    ) -> Result<operations::models::jobs::JobListResponse> {
        self.operations()
            .list_jobs(limit, offset, parent_id, options)
            .await
    }

    /// Fetch the current status of an SCM job (`GET /config/operations/v1/jobs/{job_id}`).
    #[cfg(feature = "strata-operations")]
    pub async fn get_job_status(
        &self,
        job_id: &str,
        options: Option<&crate::RequestOptions>,
    ) -> Result<operations::models::jobs::JobStatusResponse> {
        self.operations().get_job_status(job_id, options).await
    }

    /// Poll an SCM job until `status_str == "FIN"`, respecting `poll` timeout and session cancellation.
    #[cfg(feature = "strata-operations")]
    pub async fn wait_for_job(
        &self,
        job_id: &str,
        poll: &JobPollOptions,
        options: Option<&crate::RequestOptions>,
    ) -> Result<operations::models::jobs::JobStatusResponse> {
        self.operations().wait_for_job(job_id, poll, options).await
    }

    /// Access Strata Local Config versions and bounded XML downloads (`/operations/v1/local-config`).
    #[cfg(feature = "strata-operations")]
    pub fn local_config(&self) -> operations::LocalConfigClient {
        operations::LocalConfigClient::from_client(self.client.clone())
    }

    /// Access Strata Device Operations jobs (`/operations/v1`).
    #[cfg(feature = "strata-operations")]
    pub fn device_operations(&self) -> operations::DeviceOperationsClient {
        operations::DeviceOperationsClient::from_client(self.client.clone())
    }

    /// Access Strata Setup Devices (`/config/setup/v1/devices`).
    #[cfg(feature = "strata-setup")]
    pub fn devices(&self) -> setup::DeviceClient {
        setup::DeviceClient::from_validated(self.client.clone())
    }

    /// Access Strata Setup Folders (`/config/setup/v1/folders`).
    #[cfg(feature = "strata-setup")]
    pub fn folders(&self) -> setup::FolderClient {
        setup::FolderClient::from_validated(self.client.clone())
    }

    /// Access Strata Setup Labels (`/config/setup/v1/labels`).
    #[cfg(feature = "strata-setup")]
    pub fn labels(&self) -> setup::LabelClient {
        setup::LabelClient::from_validated(self.client.clone())
    }

    /// Access Strata Setup Snippets (`/config/setup/v1/snippets`).
    #[cfg(feature = "strata-setup")]
    pub fn snippets(&self) -> setup::SnippetClient {
        setup::SnippetClient::from_validated(self.client.clone())
    }

    /// Access Strata Setup Variables (`/config/setup/v1/variables`).
    #[cfg(feature = "strata-setup")]
    pub fn variables(&self) -> setup::VariableClient {
        setup::VariableClient::from_validated(self.client.clone())
    }

    /// Access Strata Unified Incident Framework (`/incidents/v1`).
    #[cfg(feature = "strata-incidents")]
    pub fn incidents(&self) -> incidents::IncidentsClient {
        incidents::IncidentsClient::from_validated(
            self.client.clone(),
            self.region.clone(),
            self.tenant_id.clone(),
        )
    }
}
