use super::{common, models::official::*};
use crate::{
    Client, Endpoint, Error, ErrorKind, RawRequest, RequestOptions, Result, vendor_contract::Pairs,
};
use http::Method;
const PATH: &str = "/workspaces";

/// Production Prisma AIRS Workspace Service base URL.
pub const DEFAULT_WORKSPACE_SERVICE_ENDPOINT: &str =
    "https://api.sase.paloaltonetworks.com/airs/workspace/v1";

/// Paging and name filters for workspace listing. Omitted values are not sent.
#[derive(Clone, Default)]
#[non_exhaustive]
pub struct WorkspaceServiceListOptions {
    /// 1 to 100; the service default is 20.
    pub limit: Option<u32>,
    pub offset: Option<u64>,
    /// Substring match on the workspace name.
    pub name: Option<String>,
    /// Exact match on the workspace name.
    pub exact_name: Option<String>,
}
crate::redaction::redacted_debug!(WorkspaceServiceListOptions);

/// The Prisma AIRS Workspace Service.
///
/// This service has its own host (`api.sase.paloaltonetworks.com/airs/workspace/v1`
/// in production) and its own workspace shape. It is separate from
/// [`AIGatewayWorkspacesClient`](super::AIGatewayWorkspacesClient), which serves
/// the gateway's control and admin planes. Workspace identifiers returned here
/// are the `workspace_id` values the gateway control plane expects.
#[derive(Clone, Debug)]
pub struct WorkspaceServiceClient {
    pub(super) client: Client,
    pub(super) iam: Option<crate::shared::iam::IamScopesClient>,
    pub(super) iam_access_policies: Option<crate::shared::iam::IamAccessPoliciesClient>,
}
impl WorkspaceServiceClient {
    /// Use an OAuth client whose endpoint is the Workspace Service base.
    ///
    /// ```no_run
    /// use scm_sdk::{Client, Result, airs::gateway::{WorkspaceServiceClient,
    ///     WorkspaceServiceListOptions}};
    /// async fn first_page(workspace_service: Client) -> Result<()> {
    ///     let workspaces = WorkspaceServiceClient::new(workspace_service)?;
    ///     let _page = workspaces.list(&WorkspaceServiceListOptions::default(), None).await?;
    ///     Ok(())
    /// }
    /// ```
    pub fn new(client: Client) -> Result<Self> {
        client.require_auth(crate::engine::AuthKind::OAuth)?;
        Ok(Self {
            client: client.with_tsg_header(false)?,
            iam: None,
            iam_access_policies: None,
        })
    }
    /// Admit an IAM endpoint while preserving this client's identity, destination policy,
    /// and session so [`Self::provision`] can orchestrate IAM scopes, workspace creation,
    /// scope binding, and optional access-policy assignments.
    pub fn with_iam_endpoint(mut self, endpoint: Endpoint) -> Result<Self> {
        let iam_client = self.client.with_endpoint(endpoint)?;
        self.iam = Some(crate::shared::iam::IamScopesClient::new(
            iam_client.clone(),
        )?);
        self.iam_access_policies = Some(crate::shared::iam::IamAccessPoliciesClient::new(
            iam_client,
        )?);
        Ok(self)
    }
    /// Borrow the Workspace Service client and its shared session.
    pub fn client(&self) -> &Client {
        &self.client
    }
    /// List workspaces (`GET /workspaces`).
    pub async fn list(
        &self,
        query: &WorkspaceServiceListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<ListWorkspacesResponse> {
        let mut pairs = Pairs::new();
        pairs.number("limit", query.limit.map(u64::from))?;
        pairs.number("offset", query.offset)?;
        pairs.text("name", query.name.as_deref())?;
        pairs.text("exact_name", query.exact_name.as_deref())?;
        self.client
            .send_contract(
                RawRequest::read(PATH)
                    .query(common::official_query("listWorkspaces", pairs.finish())?)
                    .named("airs.gateway.workspace_service.list"),
                official_root!("listWorkspaces", "response"),
                options,
            )
            .await
    }
    /// Create a workspace (`POST /workspaces`). Provisioning is asynchronous;
    /// read the workspace again to observe its `status`.
    pub async fn create(
        &self,
        body: &CreateWorkspaceRequest,
        options: Option<&RequestOptions>,
    ) -> Result<Workspace> {
        self.client
            .send_model(
                RawRequest::new(Method::POST, PATH).named("airs.gateway.workspace_service.create"),
                body,
                official_root!("createWorkspace", "body"),
                official_root!("createWorkspace", "response"),
                options,
            )
            .await
    }
    /// Read one workspace (`GET /workspaces/{id}`).
    pub async fn get(&self, id: &str, options: Option<&RequestOptions>) -> Result<Workspace> {
        if !crate::data::is_uuid(id) {
            return Err(Error::new(ErrorKind::Validation));
        }
        self.client
            .send_contract(
                RawRequest::read(PATH)
                    .segment(id)?
                    .named("airs.gateway.workspace_service.get"),
                official_root!("getWorkspace", "response"),
                options,
            )
            .await
    }
    /// Replace a workspace's name and description (`PUT /workspaces/{id}`).
    pub async fn update(
        &self,
        id: &str,
        body: &UpdateWorkspaceRequest,
        options: Option<&RequestOptions>,
    ) -> Result<Workspace> {
        if !crate::data::is_uuid(id) {
            return Err(Error::new(ErrorKind::Validation));
        }
        self.client
            .send_model(
                RawRequest::new(Method::PUT, PATH)
                    .segment(id)?
                    .named("airs.gateway.workspace_service.update"),
                body,
                official_root!("updateWorkspace", "body"),
                official_root!("updateWorkspace", "response"),
                options,
            )
            .await
    }
}
