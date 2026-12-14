//! Workspace-scoped AIRS management exception patterns client.
use super::{
    Scoped,
    exception_pattern_models::{CreateExceptionPatternRequest, ExceptionPattern},
};
use crate::{Client, RawRequest, RequestOptions, Result, engine::AuthKind};
use http::Method;

/// Workspace-scoped exception patterns client (`/v1/mgmt/exceptionpattern`).
#[derive(Clone, Debug)]
pub struct ExceptionPatternsClient {
    pub(super) client: Scoped,
}

impl ExceptionPatternsClient {
    pub fn new(client: Client) -> Result<Self> {
        client.require_auth(AuthKind::OAuth)?;
        Ok(Self {
            client: Scoped::new(client),
        })
    }
    /// Select the workspace sent as `x-workspace-id` on this client's requests.
    ///
    /// Without an explicit selection, requests send [`super::DEFAULT_WORKSPACE_ID`]
    /// (`"workspace_default"`).
    pub fn with_workspace(&self, workspace_id: &str) -> Result<Self> {
        Ok(Self {
            client: self.client.with_workspace(workspace_id)?,
        })
    }
    /// Reset this client's `x-workspace-id` header to [`super::DEFAULT_WORKSPACE_ID`]
    /// (`"workspace_default"`).
    pub fn with_default_workspace(&self) -> Self {
        Self {
            client: self.client.with_default_workspace(),
        }
    }
    /// The workspace identifier sent as `x-workspace-id` on this client's requests.
    pub fn workspace_id(&self) -> &str {
        self.client.workspace_id()
    }
    /// Create a new exception pattern (`POST /v1/mgmt/exceptionpattern`).
    ///
    /// This mutation is never automatically replayed; an ambiguous transport or
    /// post-send decode failure retains [`crate::RemoteOutcome::Unknown`].
    pub async fn create(
        &self,
        body: &CreateExceptionPatternRequest,
        options: Option<&RequestOptions>,
    ) -> Result<ExceptionPattern> {
        body.validate()?;
        let request = RawRequest::new(Method::POST, "/v1/mgmt/exceptionpattern")
            .named("airs.management.exception_patterns.create")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_json(request, options).await
    }
}
