use super::{common, models::official::*};
use crate::{Client, Error, ErrorKind, RawRequest, RequestOptions, Result, vendor_contract::Pairs};
use http::Method;
const PATH: &str = "/workspaces";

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
    client: Client,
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
        })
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
