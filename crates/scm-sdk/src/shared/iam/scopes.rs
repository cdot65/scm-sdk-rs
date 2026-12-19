use super::IamScopeResourceType;
use super::models::{
    IamScope, IamScopeCreateInput, IamScopeCreateRequest, IamScopeListResponse,
    IamScopeResourceInput, IamScopeUpdateInput, IamScopeUpdateRequest,
};
use crate::{Client, Error, ErrorKind, RawRequest, RequestOptions, Result, data::Optional};
use http::Method;

/// SCM's scope-name path grammar. Errors never echo the supplied name.
pub fn validate_scope_name(name: &str) -> Result<()> {
    super::check_scope_name(name)
}

/// Tenant IAM scopes. Configure the client endpoint explicitly, including `/iam/v1`.
/// Reads and writes retain the caller's transport, destination policy and session.
#[derive(Clone, Debug)]
pub struct IamScopesClient {
    client: Client,
}
impl IamScopesClient {
    /// Create an IAM scope client and derive its tenant header from OAuth identity.
    ///
    /// Enable `iam` and supply the IAM base, including `/iam/v1`, on the client.
    /// No environment lookup or token exchange occurs during construction.
    ///
    /// ```no_run
    /// use scm_sdk::{Client, Result, shared::iam::IamScopesClient};
    /// async fn tenant_scopes(oauth: Client) -> Result<()> {
    ///     let scopes = IamScopesClient::new(oauth)?;
    ///     let _response = scopes.list(None).await?;
    ///     Ok(())
    /// }
    /// ```
    pub fn new(client: Client) -> Result<Self> {
        Ok(Self {
            client: super::scope_iam_client(client)?,
        })
    }
    pub(super) fn from_scoped(client: Client) -> Self {
        Self { client }
    }
    /// Borrow the IAM client scoped to the immutable OAuth tenant.
    pub fn client(&self) -> &Client {
        &self.client
    }

    /// List scopes. The observed API is not paginated; count is retained verbatim.
    pub async fn list(&self, options: Option<&RequestOptions>) -> Result<IamScopeListResponse> {
        self.client
            .send_contract(
                RawRequest::read("/scopes").named("shared.iam.scopes.list"),
                "IamScopeListResponseSchema",
                options,
            )
            .await
    }
    /// Fetch by name; the display `name:tsg` ID is not a valid path key.
    pub async fn get(&self, name: &str, options: Option<&RequestOptions>) -> Result<IamScope> {
        validate_scope_name(name)?;
        self.client
            .send_contract(
                RawRequest::read("/scopes")
                    .segment(name)?
                    .named("shared.iam.scopes.get"),
                "IamScopeSchema",
                options,
            )
            .await
    }
    /// Create an unbound scope by omitting resources. Description defaults to empty.
    /// Resource `metadata` fields are preserved verbatim (unset remains omitted on wire).
    pub async fn create(
        &self,
        input: &IamScopeCreateInput,
        options: Option<&RequestOptions>,
    ) -> Result<IamScope> {
        let body = IamScopeCreateRequest {
            name: input.name.clone(),
            description: input.description.clone().into_option().unwrap_or_default(),
            resources: input.resources.clone().into_option().unwrap_or_default(),
            extensions: Default::default(),
        };
        self.client
            .send_model(
                RawRequest::new(Method::POST, "/scopes").named("shared.iam.scopes.create"),
                &body,
                "IamScopeCreateRequestSchema",
                "IamScopeSchema",
                options,
            )
            .await
    }
    /// Full replacement (`PUT /scopes/{name}`): omitted description/resources become `""`/`[]`.
    /// Resource `metadata` fields are preserved verbatim (unset remains omitted on wire).
    /// An ambiguous PUT is never automatically replayed.
    pub async fn update(
        &self,
        name: &str,
        input: &IamScopeUpdateInput,
        options: Option<&RequestOptions>,
    ) -> Result<IamScope> {
        validate_scope_name(name)?;
        let body = IamScopeUpdateRequest {
            name: name.into(),
            description: input.description.clone().into_option().unwrap_or_default(),
            resources: input.resources.clone().into_option().unwrap_or_default(),
            extensions: Default::default(),
        };
        self.client
            .send_model(
                RawRequest::new(Method::PUT, "/scopes")
                    .segment(name)?
                    .named("shared.iam.scopes.update"),
                &body,
                "IamScopeUpdateRequestSchema",
                "IamScopeSchema",
                options,
            )
            .await
    }
    /// Read, append a missing Prisma AIRS workspace binding (`resource_type: "airs_workspace"`),
    /// then replace the scope (`PUT /scopes/{name}`).
    ///
    /// `workspace_id` must be the workspace's UUID (for example `Workspace.id` from
    /// `WorkspaceServiceClient` or `GatewayWorkspaceCreateResponse.id`). Gateway slugs
    /// (`ws-...`) are rejected locally before authentication or dispatch.
    /// Existing bindings and metadata survive and duplicate bindings are not added.
    /// Concurrent writers can overwrite each other: the upstream API exposes no transaction.
    /// Both steps share one deadline and cancellation token; the PUT has no replay.
    pub async fn bind_workspace(
        &self,
        name: &str,
        workspace_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<IamScope> {
        self.bind_resource(
            name,
            IamScopeResourceType::AirsWorkspace,
            workspace_id,
            options,
        )
        .await
    }
    /// Read, append a missing resource binding of the given `resource_type`, then
    /// replace the scope (`PUT /scopes/{name}`).
    ///
    /// Pass [`IamScopeResourceType::AirsWorkspace`] (or `"airs_workspace"`) with a
    /// workspace UUID, or another resource type string for other SCM scope bindings.
    /// Existing bindings and metadata survive and duplicate `(resource_type, resource_id)`
    /// pairs are not added. Both steps share one deadline and cancellation token; the
    /// PUT is never automatically replayed.
    pub async fn bind_resource(
        &self,
        name: &str,
        resource_type: impl AsRef<str>,
        resource_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<IamScope> {
        let resource_type = resource_type.as_ref();
        validate_scope_name(name)?;
        validate_resource_binding(resource_type, resource_id)?;
        let options = self.client.operation_options(options)?;
        let current = self.get(name, Some(&options)).await?;
        let mut resources: Vec<_> = current
            .resources
            .into_iter()
            .map(|resource| IamScopeResourceInput {
                resource_type: resource.resource_type,
                resource_id: resource.resource_id,
                metadata: resource.metadata,
                extensions: Default::default(),
            })
            .collect();
        if !resources.iter().any(|resource| {
            resource.resource_type == resource_type && resource.resource_id == resource_id
        }) {
            resources.push(IamScopeResourceInput {
                resource_type: resource_type.into(),
                resource_id: resource_id.into(),
                metadata: Optional::Unset,
                extensions: Default::default(),
            });
        }
        let input = IamScopeUpdateInput {
            description: Optional::Value(current.description),
            resources: Optional::Value(resources),
            extensions: Default::default(),
        };
        self.update(name, &input, Some(&options)).await
    }
    /// Read, remove a Prisma AIRS workspace binding (`resource_type: "airs_workspace"`),
    /// then replace the scope (`PUT /scopes/{name}`).
    ///
    /// `workspace_id` must be a workspace UUID. Other bindings and metadata survive,
    /// and removing an absent binding is idempotent. Both steps share one deadline
    /// and cancellation token; the PUT is never automatically replayed.
    pub async fn unbind_workspace(
        &self,
        name: &str,
        workspace_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<IamScope> {
        self.unbind_resource(
            name,
            IamScopeResourceType::AirsWorkspace,
            workspace_id,
            options,
        )
        .await
    }
    /// Read, remove any binding matching `(resource_type, resource_id)`, then
    /// replace the scope (`PUT /scopes/{name}`).
    ///
    /// Other bindings and metadata survive, and removing an absent binding is
    /// idempotent. Both steps share one deadline and cancellation token; the PUT
    /// is never automatically replayed.
    pub async fn unbind_resource(
        &self,
        name: &str,
        resource_type: impl AsRef<str>,
        resource_id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<IamScope> {
        let resource_type = resource_type.as_ref();
        validate_scope_name(name)?;
        validate_resource_binding(resource_type, resource_id)?;
        let options = self.client.operation_options(options)?;
        let current = self.get(name, Some(&options)).await?;
        let resources: Vec<_> = current
            .resources
            .into_iter()
            .filter(|resource| {
                !(resource.resource_type == resource_type && resource.resource_id == resource_id)
            })
            .map(|resource| IamScopeResourceInput {
                resource_type: resource.resource_type,
                resource_id: resource.resource_id,
                metadata: resource.metadata,
                extensions: Default::default(),
            })
            .collect();
        let input = IamScopeUpdateInput {
            description: Optional::Value(current.description),
            resources: Optional::Value(resources),
            extensions: Default::default(),
        };
        self.update(name, &input, Some(&options)).await
    }
    /// Delete an IAM scope (`DELETE /scopes/{name}`).
    ///
    /// This mutation is never automatically replayed; an ambiguous transport or
    /// timeout failure retains [`crate::RemoteOutcome::Unknown`].
    pub async fn delete(&self, name: &str, options: Option<&RequestOptions>) -> Result<()> {
        validate_scope_name(name)?;
        self.client
            .send_empty(
                RawRequest::new(Method::DELETE, "/scopes")
                    .segment(name)?
                    .named("shared.iam.scopes.delete"),
                options,
            )
            .await
    }
}

fn validate_nonblank_token(value: &str) -> Result<()> {
    if value.is_empty() || value.trim() != value || value.chars().any(char::is_control) {
        return Err(Error::new(ErrorKind::Validation));
    }
    Ok(())
}

fn validate_resource_binding(resource_type: &str, resource_id: &str) -> Result<()> {
    validate_nonblank_token(resource_type)?;
    if resource_type == IamScopeResourceType::AIRS_WORKSPACE {
        if !crate::data::is_uuid(resource_id) {
            return Err(Error::new(ErrorKind::Validation));
        }
    } else {
        validate_nonblank_token(resource_id)?;
    }
    Ok(())
}
