//! Bounded workspace provisioning with explicit recovery after uncertain writes.
use super::{AIGatewayWorkspacesClient, WorkspaceServiceClient, models::*};
use crate::shared::iam::{
    IamAccessPolicy, IamAccessPolicyCreateRequest, IamScopeResourceType,
    models::{IamScope, IamScopeCreateInput, IamScopeCreateRequest},
    validate_scope_name,
};
use crate::{
    Error, ErrorKind, RemoteOutcome, RequestOptions,
    data::{Optional, Patch},
};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Workspace creation fields with an optional IAM scope name.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GatewayWorkspaceProvisionRequest {
    pub name: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub scope_name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub icon: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub defaults: Optional<GatewayDefaultsInput>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub users: Optional<Vec<String>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub usage_limits: Optional<Vec<GatewayUsageLimitInput>>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rate_limits: Optional<Vec<GatewayRateLimitInput>>,
}
impl GatewayWorkspaceProvisionRequest {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            scope_name: Optional::Unset,
            description: Optional::Unset,
            icon: Optional::Unset,
            defaults: Optional::Unset,
            users: Optional::Unset,
            usage_limits: Optional::Unset,
            rate_limits: Optional::Unset,
        }
    }
}
#[derive(Clone, Copy, Default)]
pub struct AIGatewayWorkspaceProvisionOptions {
    /// Reuse a caller-owned scope. An explicit scope name is required.
    pub existing_scope: bool,
}
#[derive(Clone)]
pub struct GatewayWorkspaceProvisionResult {
    pub scope: IamScope,
    pub workspace: GatewayWorkspaceCreateResponse,
    pub scope_created: bool,
}
/// The operation that failed; completed resources are retained for recovery.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProvisionStage {
    Preflight,
    CreateScope,
    CreateWorkspace,
    BindWorkspace,
    AssignAccessPolicies,
}
/// Scope ownership and creation certainty, independent of workspace certainty.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProvisionScopeState {
    NotCreated,
    Existing,
    Created,
    Unknown,
    Deleted,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProvisionCleanup {
    NotNeeded,
    Retained,
    Deleted,
    Failed,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProvisionWorkspaceState {
    NotCreated,
    Unknown,
    Created,
}
/// Explicit recovery data. Ordinary formatting never prints identifiers or bodies.
#[derive(Clone)]
pub struct ProvisionRecovery {
    pub stage: ProvisionStage,
    pub scope_name: Option<String>,
    pub scope_state: ProvisionScopeState,
    /// Present only when workspace creation failed; creation certainty is separate.
    pub workspace_outcome: Option<RemoteOutcome>,
    pub workspace_state: ProvisionWorkspaceState,
    pub workspace: Option<GatewayWorkspaceCreateResponse>,
    pub cleanup: ProvisionCleanup,
    pub cleanup_error: Option<Error>,
}
/// A safe underlying failure together with bounded facts for manual reconciliation.
#[derive(Clone)]
pub struct ProvisionError {
    error: Error,
    recovery: Box<ProvisionRecovery>,
}
impl ProvisionError {
    pub fn error(&self) -> &Error {
        &self.error
    }
    pub fn recovery(&self) -> &ProvisionRecovery {
        &self.recovery
    }
    pub fn into_parts(self) -> (Error, ProvisionRecovery) {
        (self.error, *self.recovery)
    }
}
impl fmt::Debug for ProvisionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ProvisionError")
            .field("error", &self.error)
            .field("stage", &self.recovery.stage)
            .field("scope_state", &self.recovery.scope_state)
            .field("workspace_outcome", &self.recovery.workspace_outcome)
            .field("workspace_state", &self.recovery.workspace_state)
            .field("cleanup", &self.recovery.cleanup)
            .finish()
    }
}
impl fmt::Display for ProvisionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Gateway provisioning failed at {:?}: {}",
            self.recovery.stage, self.error
        )
    }
}
impl std::error::Error for ProvisionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.error)
    }
}
crate::redaction::redacted_debug!(
    GatewayWorkspaceProvisionRequest,
    AIGatewayWorkspaceProvisionOptions,
    GatewayWorkspaceProvisionResult,
    ProvisionRecovery
);

impl AIGatewayWorkspacesClient {
    /// Create/reuse an IAM scope, create a workspace, then add its IAM binding.
    /// All steps and any safe cleanup share one absolute deadline/cancellation.
    /// An uncertain workspace creation retains the scope for reconciliation.
    pub async fn provision(
        &self,
        request: &GatewayWorkspaceProvisionRequest,
        params: &AIGatewayWorkspaceProvisionOptions,
        options: Option<&RequestOptions>,
    ) -> std::result::Result<GatewayWorkspaceProvisionResult, ProvisionError> {
        let mut recovery = ProvisionRecovery {
            stage: ProvisionStage::Preflight,
            scope_name: None,
            scope_state: ProvisionScopeState::NotCreated,
            workspace_outcome: None,
            workspace_state: ProvisionWorkspaceState::NotCreated,
            workspace: None,
            cleanup: ProvisionCleanup::NotNeeded,
            cleanup_error: None,
        };
        let preflight = async {
            let iam = self
                .iam
                .as_ref()
                .ok_or_else(|| Error::new(ErrorKind::Configuration))?;
            let options = self.admin.operation_options(options)?;
            options
                .run(&self.admin.session(), async {
                    crate::engine::serialize_bounded(request, self.admin.limits().max_request_bytes)
                        .map(|_| ())
                })
                .await?;
            let scope_name = match &request.scope_name {
                Optional::Value(name) => name.clone(),
                Optional::Unset if params.existing_scope => {
                    return Err(Error::new(ErrorKind::Validation));
                }
                Optional::Unset => crate::helpers::generate_workspace_scope_name(&request.name)?,
            };
            validate_scope_name(&scope_name)?;
            let body = GatewayWorkspaceCreateRequest {
                name: request.name.clone(),
                scope_name: scope_name.clone(),
                description: request.description.clone(),
                icon: request.icon.clone(),
                defaults: request.defaults.clone(),
                users: request.users.clone(),
                usage_limits: request.usage_limits.clone(),
                rate_limits: request.rate_limits.clone(),
                extensions: Default::default(),
            };
            // Validate the entire eventual write before creating any scope.
            self.admin
                .validated_json(&body, "GatewayWorkspaceCreateRequestSchema", &options)
                .await?;
            let description = request
                .description
                .clone()
                .into_option()
                .unwrap_or_default();
            let scope_body = IamScopeCreateRequest {
                name: scope_name,
                description,
                resources: Vec::new(),
                extensions: Default::default(),
            };
            iam.client()
                .validated_json(&scope_body, "IamScopeCreateRequestSchema", &options)
                .await?;
            Ok((iam, options, body, scope_body))
        }
        .await;
        let (iam, options, body, scope_body) = preflight.map_err(|error| ProvisionError {
            error,
            recovery: Box::new(recovery.clone()),
        })?;
        recovery.scope_name = Some(body.scope_name.clone());
        recovery.scope_state = if params.existing_scope {
            ProvisionScopeState::Existing
        } else {
            ProvisionScopeState::NotCreated
        };
        if !params.existing_scope {
            recovery.stage = ProvisionStage::CreateScope;
            let input = IamScopeCreateInput {
                name: scope_body.name,
                description: Optional::Value(scope_body.description),
                resources: Optional::Value(Vec::new()),
                extensions: Default::default(),
            };
            match iam.create(&input, Some(&options)).await {
                Ok(scope) if scope.name == body.scope_name => {}
                Ok(_) => {
                    recovery.scope_state = ProvisionScopeState::Unknown;
                    return Err(ProvisionError {
                        error: Error::new(ErrorKind::Protocol).with_outcome(RemoteOutcome::Unknown),
                        recovery: Box::new(recovery),
                    });
                }
                Err(error) => {
                    recovery.scope_state = if error.remote_outcome() == RemoteOutcome::Unknown {
                        ProvisionScopeState::Unknown
                    } else {
                        ProvisionScopeState::NotCreated
                    };
                    return Err(ProvisionError {
                        error,
                        recovery: Box::new(recovery),
                    });
                }
            }
            recovery.scope_state = ProvisionScopeState::Created;
        }
        recovery.stage = ProvisionStage::CreateWorkspace;
        let workspace = match self.create(&body, Some(&options)).await {
            Ok(workspace) if workspace.scope_name == body.scope_name => workspace,
            Ok(workspace) => {
                recovery.workspace = Some(workspace);
                recovery.workspace_state = ProvisionWorkspaceState::Unknown;
                recovery.workspace_outcome = Some(RemoteOutcome::Unknown);
                recovery.cleanup = ProvisionCleanup::Retained;
                return Err(ProvisionError {
                    error: Error::new(ErrorKind::Protocol).with_outcome(RemoteOutcome::Unknown),
                    recovery: Box::new(recovery),
                });
            }
            Err(error) => {
                recovery.workspace_outcome = Some(error.remote_outcome());
                recovery.workspace_state = if error.remote_outcome() == RemoteOutcome::Unknown {
                    ProvisionWorkspaceState::Unknown
                } else {
                    ProvisionWorkspaceState::NotCreated
                };
                // Never delete a possibly referenced scope after an ambiguous
                // create. Existing scopes are never owned by this workflow.
                if !params.existing_scope && error.remote_outcome() != RemoteOutcome::Unknown {
                    match iam.delete(&body.scope_name, Some(&options)).await {
                        Ok(()) => {
                            recovery.scope_state = ProvisionScopeState::Deleted;
                            recovery.cleanup = ProvisionCleanup::Deleted;
                        }
                        Err(cleanup_error) => {
                            recovery.cleanup = ProvisionCleanup::Failed;
                            if cleanup_error.remote_outcome() == RemoteOutcome::Unknown {
                                recovery.scope_state = ProvisionScopeState::Unknown;
                            }
                            recovery.cleanup_error = Some(cleanup_error);
                        }
                    }
                } else {
                    recovery.cleanup = ProvisionCleanup::Retained;
                }
                return Err(ProvisionError {
                    error,
                    recovery: Box::new(recovery),
                });
            }
        };
        recovery.workspace_outcome = None;
        recovery.workspace_state = ProvisionWorkspaceState::Created;
        recovery.workspace = Some(workspace.clone());
        recovery.stage = ProvisionStage::BindWorkspace;
        recovery.cleanup = ProvisionCleanup::Retained;
        let scope = iam
            .bind_workspace(&body.scope_name, &workspace.id, Some(&options))
            .await
            .map_err(|error| ProvisionError {
                error,
                recovery: Box::new(recovery.clone()),
            })?;
        let bound = scope.name == body.scope_name
            && scope.resources.iter().any(|resource| {
                resource.resource_type == IamScopeResourceType::AIRS_WORKSPACE
                    && resource.resource_id == workspace.id
            });
        if !bound {
            return Err(ProvisionError {
                error: Error::new(ErrorKind::Protocol).with_outcome(RemoteOutcome::Unknown),
                recovery: Box::new(recovery),
            });
        }
        Ok(GatewayWorkspaceProvisionResult {
            scope,
            workspace,
            scope_created: !params.existing_scope,
        })
    }
}

/// Principal-to-role binding to apply to the provisioned IAM scope via `POST /iam/v1/access_policies`.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkspaceScopeRoleAssignment {
    /// User email or service account principal identifier.
    pub principal: String,
    /// Built-in or custom IAM role slug (for example `"superuser"` or `"view_only_admin"`).
    pub role: String,
}
impl WorkspaceScopeRoleAssignment {
    pub fn new(principal: impl Into<String>, role: impl Into<String>) -> Self {
        Self {
            principal: principal.into(),
            role: role.into(),
        }
    }
}

/// Inputs for end-to-end Workspace Service provisioning:
/// 1. Create (or reuse) an IAM scope (`POST /iam/v1/scopes`)
/// 2. Create a workspace via Workspace Service (`POST /airs/workspace/v1/workspaces`)
/// 3. Bind the workspace UUID to the IAM scope (`PUT /iam/v1/scopes/{name}`, `resource_type: "airs_workspace"`)
/// 4. Optionally assign principals/roles to the scope (`POST /iam/v1/access_policies`)
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkspaceProvisionRequest {
    pub name: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub scope_name: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub role_assignments: Vec<WorkspaceScopeRoleAssignment>,
}
impl WorkspaceProvisionRequest {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            scope_name: Optional::Unset,
            description: Optional::Unset,
            role_assignments: Vec::new(),
        }
    }
    pub fn with_scope_name(mut self, scope_name: impl Into<String>) -> Self {
        self.scope_name = Optional::Value(scope_name.into());
        self
    }
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Optional::Value(description.into());
        self
    }
    pub fn with_role_assignment(
        mut self,
        principal: impl Into<String>,
        role: impl Into<String>,
    ) -> Self {
        self.role_assignments
            .push(WorkspaceScopeRoleAssignment::new(principal, role));
        self
    }
    pub fn with_role_assignments(
        mut self,
        assignments: impl IntoIterator<Item = WorkspaceScopeRoleAssignment>,
    ) -> Self {
        self.role_assignments.extend(assignments);
        self
    }
}

/// Options governing [`WorkspaceServiceClient::provision`].
#[derive(Clone, Copy, Default)]
#[non_exhaustive]
pub struct WorkspaceProvisionOptions {
    /// Reuse a caller-owned IAM scope instead of creating one.
    /// An explicit `scope_name` on [`WorkspaceProvisionRequest`] is required.
    pub existing_scope: bool,
}
impl WorkspaceProvisionOptions {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn with_existing_scope(mut self, existing_scope: bool) -> Self {
        self.existing_scope = existing_scope;
        self
    }
}

/// Confirmed receipts returned by [`WorkspaceServiceClient::provision`].
#[derive(Clone)]
#[non_exhaustive]
pub struct WorkspaceProvisionResult {
    pub scope: IamScope,
    pub workspace: official::Workspace,
    pub scope_created: bool,
    pub access_policies: Vec<IamAccessPolicy>,
}

/// Explicit recovery facts for [`WorkspaceServiceClient::provision`].
/// Ordinary formatting never prints identifiers, principals, or bodies.
#[derive(Clone)]
#[non_exhaustive]
pub struct WorkspaceProvisionRecovery {
    pub stage: ProvisionStage,
    pub scope_name: Option<String>,
    pub scope_state: ProvisionScopeState,
    /// Present only when workspace creation failed; creation certainty is separate.
    pub workspace_outcome: Option<RemoteOutcome>,
    pub workspace_state: ProvisionWorkspaceState,
    pub workspace: Option<official::Workspace>,
    /// Present when scope binding succeeded before a subsequent access-policy assignment failed.
    pub scope: Option<IamScope>,
    /// Confirmed access policies created before a later assignment failed (retained; never auto-deleted).
    pub access_policies: Vec<IamAccessPolicy>,
    /// Zero-based index of the `role_assignments` entry that failed when `stage == AssignAccessPolicies`.
    pub failed_assignment_index: Option<usize>,
    pub cleanup: ProvisionCleanup,
    pub cleanup_error: Option<Error>,
}

/// Safe failure from [`WorkspaceServiceClient::provision`] with bounded recovery facts.
#[derive(Clone)]
pub struct WorkspaceProvisionError {
    error: Error,
    recovery: Box<WorkspaceProvisionRecovery>,
}
impl WorkspaceProvisionError {
    pub fn error(&self) -> &Error {
        &self.error
    }
    pub fn recovery(&self) -> &WorkspaceProvisionRecovery {
        &self.recovery
    }
    pub fn into_parts(self) -> (Error, WorkspaceProvisionRecovery) {
        (self.error, *self.recovery)
    }
}
impl fmt::Debug for WorkspaceProvisionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WorkspaceProvisionError")
            .field("error", &self.error)
            .field("stage", &self.recovery.stage)
            .field("scope_state", &self.recovery.scope_state)
            .field("workspace_outcome", &self.recovery.workspace_outcome)
            .field("workspace_state", &self.recovery.workspace_state)
            .field("assigned_policies", &self.recovery.access_policies.len())
            .field(
                "failed_assignment_index",
                &self.recovery.failed_assignment_index,
            )
            .field("cleanup", &self.recovery.cleanup)
            .finish()
    }
}
impl fmt::Display for WorkspaceProvisionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Workspace Service provisioning failed at {:?}: {}",
            self.recovery.stage, self.error
        )
    }
}
impl std::error::Error for WorkspaceProvisionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.error)
    }
}
crate::redaction::redacted_debug!(
    WorkspaceScopeRoleAssignment,
    WorkspaceProvisionRequest,
    WorkspaceProvisionOptions,
    WorkspaceProvisionResult,
    WorkspaceProvisionRecovery
);

impl WorkspaceServiceClient {
    /// Provision an AIRS workspace end-to-end across IAM and the Workspace Service:
    ///
    /// 1. Create an IAM scope (`POST /iam/v1/scopes`), or reuse an existing one when
    ///    `params.existing_scope` is `true`.
    /// 2. Create the workspace via Workspace Service (`POST /airs/workspace/v1/workspaces`).
    /// 3. Bind the created workspace UUID to the IAM scope (`PUT /iam/v1/scopes/{name}` with
    ///    `resource_type: "airs_workspace"`) and verify the returned binding.
    /// 4. Create each requested scope role assignment (`POST /iam/v1/access_policies`).
    ///
    /// All steps and any safe cleanup share one absolute deadline and cancellation token.
    /// No write step is ever automatically replayed. A newly created IAM scope is cleaned up
    /// only if workspace creation is definitely rejected or never sent; once workspace creation
    /// is ambiguous or confirmed, the scope and any created resources are retained in
    /// [`WorkspaceProvisionRecovery`] for explicit reconciliation (the Workspace Service API
    /// does not expose workspace deletion).
    pub async fn provision(
        &self,
        request: &WorkspaceProvisionRequest,
        params: &WorkspaceProvisionOptions,
        options: Option<&RequestOptions>,
    ) -> std::result::Result<WorkspaceProvisionResult, WorkspaceProvisionError> {
        let mut recovery = WorkspaceProvisionRecovery {
            stage: ProvisionStage::Preflight,
            scope_name: None,
            scope_state: ProvisionScopeState::NotCreated,
            workspace_outcome: None,
            workspace_state: ProvisionWorkspaceState::NotCreated,
            workspace: None,
            scope: None,
            access_policies: Vec::new(),
            failed_assignment_index: None,
            cleanup: ProvisionCleanup::NotNeeded,
            cleanup_error: None,
        };
        let preflight = async {
            let iam = self
                .iam
                .as_ref()
                .ok_or_else(|| Error::new(ErrorKind::Configuration))?;
            let iam_policies = if request.role_assignments.is_empty() {
                None
            } else {
                Some(
                    self.iam_access_policies
                        .as_ref()
                        .ok_or_else(|| Error::new(ErrorKind::Configuration))?,
                )
            };
            let options = self.client.operation_options(options)?;
            options
                .run(&self.client.session(), async {
                    crate::engine::serialize_bounded(
                        request,
                        self.client.limits().max_request_bytes,
                    )
                    .map(|_| ())
                })
                .await?;
            let scope_name = match &request.scope_name {
                Optional::Value(name) => name.clone(),
                Optional::Unset if params.existing_scope => {
                    return Err(Error::new(ErrorKind::Validation));
                }
                Optional::Unset => crate::helpers::generate_workspace_scope_name(&request.name)?,
            };
            validate_scope_name(&scope_name)?;
            let ws_body = official::CreateWorkspaceRequest {
                name: request.name.clone(),
                description: match &request.description {
                    Optional::Value(description) => Patch::Value(description.clone()),
                    Optional::Unset => Patch::Unset,
                },
                scope_name: scope_name.clone(),
                extensions: Default::default(),
            };
            // Validate every planned write locally before creating any remote state.
            self.client
                .validated_json(
                    &ws_body,
                    official_root!("createWorkspace", "body"),
                    &options,
                )
                .await?;
            let description = request
                .description
                .clone()
                .into_option()
                .unwrap_or_default();
            let scope_body = IamScopeCreateRequest {
                name: scope_name.clone(),
                description,
                resources: Vec::new(),
                extensions: Default::default(),
            };
            iam.client()
                .validated_json(&scope_body, "IamScopeCreateRequestSchema", &options)
                .await?;
            let mut policy_requests = Vec::with_capacity(request.role_assignments.len());
            if let Some(policies) = iam_policies {
                let tsg_id = policies
                    .client()
                    .oauth_context()
                    .ok_or_else(|| Error::new(ErrorKind::Configuration))?
                    .tsg_id();
                for assignment in &request.role_assignments {
                    let policy_req = IamAccessPolicyCreateRequest::for_scope(
                        tsg_id,
                        &scope_name,
                        &assignment.principal,
                        &assignment.role,
                    )?;
                    policy_req.validate()?;
                    options
                        .run(&policies.client().session(), async {
                            crate::engine::serialize_bounded(
                                &policy_req,
                                policies.client().limits().max_request_bytes,
                            )
                            .map(|_| ())
                        })
                        .await?;
                    policy_requests.push(policy_req);
                }
            }
            Ok((
                iam,
                iam_policies,
                options,
                ws_body,
                scope_body,
                policy_requests,
            ))
        }
        .await;
        let (iam, iam_policies, options, ws_body, scope_body, policy_requests) = preflight
            .map_err(|error| WorkspaceProvisionError {
                error,
                recovery: Box::new(recovery.clone()),
            })?;
        recovery.scope_name = Some(ws_body.scope_name.clone());
        recovery.scope_state = if params.existing_scope {
            ProvisionScopeState::Existing
        } else {
            ProvisionScopeState::NotCreated
        };

        // Step 1: Create IAM scope (unless reusing an existing caller-owned scope).
        if !params.existing_scope {
            recovery.stage = ProvisionStage::CreateScope;
            let input = IamScopeCreateInput {
                name: scope_body.name,
                description: Optional::Value(scope_body.description),
                resources: Optional::Value(Vec::new()),
                extensions: Default::default(),
            };
            match iam.create(&input, Some(&options)).await {
                Ok(scope) if scope.name == ws_body.scope_name => {}
                Ok(_) => {
                    recovery.scope_state = ProvisionScopeState::Unknown;
                    return Err(WorkspaceProvisionError {
                        error: Error::new(ErrorKind::Protocol).with_outcome(RemoteOutcome::Unknown),
                        recovery: Box::new(recovery),
                    });
                }
                Err(error) => {
                    recovery.scope_state = if error.remote_outcome() == RemoteOutcome::Unknown {
                        ProvisionScopeState::Unknown
                    } else {
                        ProvisionScopeState::NotCreated
                    };
                    return Err(WorkspaceProvisionError {
                        error,
                        recovery: Box::new(recovery),
                    });
                }
            }
            recovery.scope_state = ProvisionScopeState::Created;
        }

        // Step 2: Create workspace via Workspace Service.
        recovery.stage = ProvisionStage::CreateWorkspace;
        let workspace = match self.create(&ws_body, Some(&options)).await {
            Ok(workspace)
                if workspace.scope_name == ws_body.scope_name
                    && crate::data::is_uuid(&workspace.id) =>
            {
                workspace
            }
            Ok(workspace) => {
                recovery.workspace = Some(workspace);
                recovery.workspace_state = ProvisionWorkspaceState::Unknown;
                recovery.workspace_outcome = Some(RemoteOutcome::Unknown);
                recovery.cleanup = ProvisionCleanup::Retained;
                return Err(WorkspaceProvisionError {
                    error: Error::new(ErrorKind::Protocol).with_outcome(RemoteOutcome::Unknown),
                    recovery: Box::new(recovery),
                });
            }
            Err(error) => {
                recovery.workspace_outcome = Some(error.remote_outcome());
                recovery.workspace_state = if error.remote_outcome() == RemoteOutcome::Unknown {
                    ProvisionWorkspaceState::Unknown
                } else {
                    ProvisionWorkspaceState::NotCreated
                };
                if !params.existing_scope && error.remote_outcome() != RemoteOutcome::Unknown {
                    match iam.delete(&ws_body.scope_name, Some(&options)).await {
                        Ok(()) => {
                            recovery.scope_state = ProvisionScopeState::Deleted;
                            recovery.cleanup = ProvisionCleanup::Deleted;
                        }
                        Err(cleanup_error) => {
                            recovery.cleanup = ProvisionCleanup::Failed;
                            if cleanup_error.remote_outcome() == RemoteOutcome::Unknown {
                                recovery.scope_state = ProvisionScopeState::Unknown;
                            }
                            recovery.cleanup_error = Some(cleanup_error);
                        }
                    }
                } else {
                    recovery.cleanup = ProvisionCleanup::Retained;
                }
                return Err(WorkspaceProvisionError {
                    error,
                    recovery: Box::new(recovery),
                });
            }
        };
        recovery.workspace_outcome = None;
        recovery.workspace_state = ProvisionWorkspaceState::Created;
        recovery.workspace = Some(workspace.clone());

        // Step 3: Bind workspace UUID to IAM scope (`airs_workspace`) and verify receipt.
        recovery.stage = ProvisionStage::BindWorkspace;
        recovery.cleanup = ProvisionCleanup::Retained;
        let scope = iam
            .bind_workspace(&ws_body.scope_name, &workspace.id, Some(&options))
            .await
            .map_err(|error| WorkspaceProvisionError {
                error,
                recovery: Box::new(recovery.clone()),
            })?;
        let bound = scope.name == ws_body.scope_name
            && scope.resources.iter().any(|resource| {
                resource.resource_type == IamScopeResourceType::AIRS_WORKSPACE
                    && resource.resource_id == workspace.id
            });
        if !bound {
            return Err(WorkspaceProvisionError {
                error: Error::new(ErrorKind::Protocol).with_outcome(RemoteOutcome::Unknown),
                recovery: Box::new(recovery),
            });
        }
        recovery.scope = Some(scope.clone());

        // Step 4: Optionally assign requested principals/roles to the scope.
        if let Some(policies) = iam_policies {
            recovery.stage = ProvisionStage::AssignAccessPolicies;
            for (index, policy_req) in policy_requests.iter().enumerate() {
                match policies.create(policy_req, Some(&options)).await {
                    Ok(policy) => recovery.access_policies.push(policy),
                    Err(error) => {
                        recovery.failed_assignment_index = Some(index);
                        return Err(WorkspaceProvisionError {
                            error,
                            recovery: Box::new(recovery),
                        });
                    }
                }
            }
        }

        Ok(WorkspaceProvisionResult {
            scope,
            workspace,
            scope_created: !params.existing_scope,
            access_policies: recovery.access_policies,
        })
    }
}
