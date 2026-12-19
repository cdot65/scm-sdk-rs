//! Extended SCM IAM clients (`service_accounts`, `sso_users`, `roles`, `custom_roles`,
//! `permissions`, `permission_sets`), OAuth `userinfo`, and unified [`IamClient`] facade.

use super::access_policies::IamAccessPoliciesClient;
use super::extended_models::{
    IamCustomRole, IamCustomRoleCreateRequest, IamCustomRoleListResponse,
    IamCustomRoleUpdateRequest, IamPermission, IamPermissionListOptions, IamPermissionListResponse,
    IamPermissionSet, IamPermissionSetListResponse, IamRole, IamRoleListResponse,
    IamServiceAccount, IamServiceAccountCreateRequest, IamServiceAccountListResponse,
    IamServiceAccountUpdateRequest, IamSsoUser, IamSsoUserCreateRequest, IamSsoUserStatus,
    OAuthUserInfo, validate_nonblank,
};
use super::scopes::IamScopesClient;
use crate::{Client, Endpoint, Error, ErrorKind, RawRequest, RequestOptions, Result};
use http::Method;

/// Format a custom role identifier (`<name>:<tsg_id>`) for use as the `role` field in
/// [`super::IamAccessPolicyCreateRequest`].
///
/// Validates both `name` and `tsg_id` locally; errors never echo supplied values.
pub fn custom_role_id(name: &str, tsg_id: &str) -> Result<String> {
    super::check_scope_name(name)?;
    super::check_tsg_id(tsg_id)?;
    Ok(format!("{name}:{tsg_id}"))
}

fn validate_path_identifier(value: &str) -> Result<()> {
    let mut bytes = value.bytes();
    if !bytes
        .next()
        .is_some_and(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        || !bytes
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.' | b'-' | b':'))
    {
        return Err(Error::new(ErrorKind::Validation));
    }
    crate::config::encode_segment(value).map(|_| ())
}

/// Unified SCM IAM client facade covering all `/iam/v1/*` services.
///
/// Configure the underlying [`Client`] with an explicit `/iam/v1` base endpoint
/// (for example `https://api.apps.paloaltonetworks.com/iam/v1` or
/// [`super::DEFAULT_SASE_IAM_ENDPOINT`]). Accepts either SCM OAuth2 (deriving
/// `x-tsg-id` from immutable OAuth context) or a caller-managed bearer token.
#[derive(Clone, Debug)]
pub struct IamClient {
    client: Client,
}

impl IamClient {
    pub fn new(client: Client) -> Result<Self> {
        Ok(Self {
            client: super::scope_iam_client(client)?,
        })
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    pub fn scopes(&self) -> IamScopesClient {
        IamScopesClient::from_scoped(self.client.clone())
    }

    pub fn access_policies(&self) -> IamAccessPoliciesClient {
        IamAccessPoliciesClient::from_scoped(self.client.clone())
    }

    pub fn service_accounts(&self) -> IamServiceAccountsClient {
        IamServiceAccountsClient {
            client: self.client.clone(),
        }
    }

    pub fn users(&self) -> IamUsersClient {
        IamUsersClient {
            client: self.client.clone(),
        }
    }

    pub fn roles(&self) -> IamRolesClient {
        IamRolesClient {
            client: self.client.clone(),
        }
    }

    pub fn custom_roles(&self) -> IamCustomRolesClient {
        IamCustomRolesClient {
            client: self.client.clone(),
        }
    }

    pub fn permissions(&self) -> IamPermissionsClient {
        IamPermissionsClient {
            client: self.client.clone(),
        }
    }

    pub fn permission_sets(&self) -> IamPermissionSetsClient {
        IamPermissionSetsClient {
            client: self.client.clone(),
        }
    }

    /// Access OAuth2 `userinfo` at an explicitly admitted auth endpoint
    /// (for example [`super::DEFAULT_AUTH_ENDPOINT`]), preserving caller
    /// [`crate::config::DestinationPolicy`].
    pub fn userinfo(&self, auth_endpoint: Endpoint) -> Result<OAuthUserInfoClient> {
        let scoped = self.client.with_endpoint(auth_endpoint)?;
        OAuthUserInfoClient::new(scoped)
    }
}

/// SCM IAM service accounts client (`/service_accounts`).
#[derive(Clone, Debug)]
pub struct IamServiceAccountsClient {
    client: Client,
}

impl IamServiceAccountsClient {
    pub fn new(client: Client) -> Result<Self> {
        Ok(Self {
            client: super::scope_iam_client(client)?,
        })
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    /// List service accounts (`GET /service_accounts`).
    pub async fn list(
        &self,
        options: Option<&RequestOptions>,
    ) -> Result<IamServiceAccountListResponse> {
        self.client
            .send_json(
                RawRequest::read("/service_accounts").named("shared.iam.service_accounts.list"),
                options,
            )
            .await
    }

    /// Fetch a service account by ID (`GET /service_accounts/{id}`).
    pub async fn get(
        &self,
        id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<IamServiceAccount> {
        validate_path_identifier(id)?;
        let request = RawRequest::read("/service_accounts")
            .segment(id)?
            .named("shared.iam.service_accounts.get");
        self.client.send_json(request, options).await
    }

    /// Create a service account (`POST /service_accounts`).
    ///
    /// The returned [`IamServiceAccount::client_secret`] contains the one-time
    /// generated secret wrapped in [`crate::Secret`]. Non-replayable mutation.
    pub async fn create(
        &self,
        body: &IamServiceAccountCreateRequest,
        options: Option<&RequestOptions>,
    ) -> Result<IamServiceAccount> {
        body.validate()?;
        let request = RawRequest::new(Method::POST, "/service_accounts")
            .named("shared.iam.service_accounts.create")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_json(request, options).await
    }

    /// Update a service account (`PUT /service_accounts/{id}`). Non-replayable mutation.
    pub async fn update(
        &self,
        id: &str,
        body: &IamServiceAccountUpdateRequest,
        options: Option<&RequestOptions>,
    ) -> Result<IamServiceAccount> {
        validate_path_identifier(id)?;
        body.validate()?;
        let request = RawRequest::new(Method::PUT, "/service_accounts")
            .segment(id)?
            .named("shared.iam.service_accounts.update")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_json(request, options).await
    }

    /// Rotate a service account's client secret (`POST /service_accounts/{id}/operations/reset`).
    ///
    /// Non-replayable mutation: an ambiguous post-send failure retains
    /// [`crate::RemoteOutcome::Unknown`].
    pub async fn reset(
        &self,
        id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<IamServiceAccount> {
        validate_path_identifier(id)?;
        let request = RawRequest::new(Method::POST, "/service_accounts")
            .segment(id)?
            .segment("operations")?
            .segment("reset")?
            .named("shared.iam.service_accounts.reset");
        self.client.send_json(request, options).await
    }

    /// Delete a service account (`DELETE /service_accounts/{id}`). Non-replayable mutation.
    pub async fn delete(&self, id: &str, options: Option<&RequestOptions>) -> Result<()> {
        validate_path_identifier(id)?;
        let request = RawRequest::new(Method::DELETE, "/service_accounts")
            .segment(id)?
            .named("shared.iam.service_accounts.delete");
        self.client.send_empty(request, options).await
    }
}

/// SCM IAM SSO user accounts client (`/sso_users`).
#[derive(Clone, Debug)]
pub struct IamUsersClient {
    client: Client,
}

impl IamUsersClient {
    pub fn new(client: Client) -> Result<Self> {
        Ok(Self {
            client: super::scope_iam_client(client)?,
        })
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    /// Verify whether an email address has an existing Palo Alto Networks SSO
    /// login account (`GET /sso_users?email=...`).
    pub async fn verify(
        &self,
        email: &str,
        options: Option<&RequestOptions>,
    ) -> Result<IamSsoUserStatus> {
        validate_nonblank(email)?;
        let request = RawRequest::read("/sso_users")
            .query(vec![("email".into(), email.to_owned())])
            .named("shared.iam.users.verify");
        self.client.send_json(request, options).await
    }

    /// Register a new Palo Alto Networks SSO user account (`POST /sso_users`).
    ///
    /// Non-replayable mutation.
    pub async fn create(
        &self,
        body: &IamSsoUserCreateRequest,
        options: Option<&RequestOptions>,
    ) -> Result<IamSsoUser> {
        body.validate()?;
        let request = RawRequest::new(Method::POST, "/sso_users")
            .named("shared.iam.users.create")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_json(request, options).await
    }
}

/// SCM IAM built-in roles client (`/roles`).
#[derive(Clone, Debug)]
pub struct IamRolesClient {
    client: Client,
}

impl IamRolesClient {
    pub fn new(client: Client) -> Result<Self> {
        Ok(Self {
            client: super::scope_iam_client(client)?,
        })
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    /// List all built-in roles (`GET /roles`).
    pub async fn list(&self, options: Option<&RequestOptions>) -> Result<IamRoleListResponse> {
        self.client
            .send_json(
                RawRequest::read("/roles").named("shared.iam.roles.list"),
                options,
            )
            .await
    }

    /// Fetch a built-in role by slug name (`GET /roles/{name}`).
    pub async fn get(&self, name: &str, options: Option<&RequestOptions>) -> Result<IamRole> {
        validate_path_identifier(name)?;
        let request = RawRequest::read("/roles")
            .segment(name)?
            .named("shared.iam.roles.get");
        self.client.send_json(request, options).await
    }
}

/// SCM IAM custom roles client (`/custom_roles`).
#[derive(Clone, Debug)]
pub struct IamCustomRolesClient {
    client: Client,
}

impl IamCustomRolesClient {
    pub fn new(client: Client) -> Result<Self> {
        Ok(Self {
            client: super::scope_iam_client(client)?,
        })
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    /// List custom roles (`GET /custom_roles`).
    pub async fn list(
        &self,
        options: Option<&RequestOptions>,
    ) -> Result<IamCustomRoleListResponse> {
        self.client
            .send_json(
                RawRequest::read("/custom_roles").named("shared.iam.custom_roles.list"),
                options,
            )
            .await
    }

    /// Fetch a custom role by name (`GET /custom_roles/{name}`).
    pub async fn get(&self, name: &str, options: Option<&RequestOptions>) -> Result<IamCustomRole> {
        validate_path_identifier(name)?;
        let request = RawRequest::read("/custom_roles")
            .segment(name)?
            .named("shared.iam.custom_roles.get");
        self.client.send_json(request, options).await
    }

    /// Create a custom role (`POST /custom_roles`). Non-replayable mutation.
    pub async fn create(
        &self,
        body: &IamCustomRoleCreateRequest,
        options: Option<&RequestOptions>,
    ) -> Result<IamCustomRole> {
        body.validate()?;
        let request = RawRequest::new(Method::POST, "/custom_roles")
            .named("shared.iam.custom_roles.create")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_json(request, options).await
    }

    /// Update an existing custom role (`PUT /custom_roles/{name}`). Non-replayable mutation.
    pub async fn update(
        &self,
        name: &str,
        body: &IamCustomRoleUpdateRequest,
        options: Option<&RequestOptions>,
    ) -> Result<IamCustomRole> {
        validate_path_identifier(name)?;
        body.validate()?;
        let request = RawRequest::new(Method::PUT, "/custom_roles")
            .segment(name)?
            .named("shared.iam.custom_roles.update")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_json(request, options).await
    }

    /// Delete a custom role (`DELETE /custom_roles/{name}`). Non-replayable mutation.
    pub async fn delete(&self, name: &str, options: Option<&RequestOptions>) -> Result<()> {
        validate_path_identifier(name)?;
        let request = RawRequest::new(Method::DELETE, "/custom_roles")
            .segment(name)?
            .named("shared.iam.custom_roles.delete");
        self.client.send_empty(request, options).await
    }
}

/// SCM IAM permissions catalog client (`/permissions`).
#[derive(Clone, Debug)]
pub struct IamPermissionsClient {
    client: Client,
}

impl IamPermissionsClient {
    pub fn new(client: Client) -> Result<Self> {
        Ok(Self {
            client: super::scope_iam_client(client)?,
        })
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    /// List permissions (`GET /permissions`), optionally filtered by `service`, `resource`, or `action`.
    pub async fn list(
        &self,
        query: &IamPermissionListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<IamPermissionListResponse> {
        let params = query.to_query()?;
        let mut request = RawRequest::read("/permissions").named("shared.iam.permissions.list");
        if !params.is_empty() {
            request = request.query(params);
        }
        self.client.send_json(request, options).await
    }

    /// Fetch a single permission (`GET /permissions/{name}`, e.g. `"iam.role.list"`).
    pub async fn get(&self, name: &str, options: Option<&RequestOptions>) -> Result<IamPermission> {
        validate_path_identifier(name)?;
        let request = RawRequest::read("/permissions")
            .segment(name)?
            .named("shared.iam.permissions.get");
        self.client.send_json(request, options).await
    }
}

/// SCM IAM UI permission sets catalog client (`/permission_sets`).
#[derive(Clone, Debug)]
pub struct IamPermissionSetsClient {
    client: Client,
}

impl IamPermissionSetsClient {
    pub fn new(client: Client) -> Result<Self> {
        Ok(Self {
            client: super::scope_iam_client(client)?,
        })
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    /// List permission sets (`GET /permission_sets`).
    pub async fn list(
        &self,
        options: Option<&RequestOptions>,
    ) -> Result<IamPermissionSetListResponse> {
        self.client
            .send_json(
                RawRequest::read("/permission_sets").named("shared.iam.permission_sets.list"),
                options,
            )
            .await
    }

    /// Fetch a permission set by name (`GET /permission_sets/{name}`).
    pub async fn get(
        &self,
        name: &str,
        options: Option<&RequestOptions>,
    ) -> Result<IamPermissionSet> {
        validate_path_identifier(name)?;
        let request = RawRequest::read("/permission_sets")
            .segment(name)?
            .named("shared.iam.permission_sets.get");
        self.client.send_json(request, options).await
    }
}

/// Palo Alto Networks OAuth2 `userinfo` client (`GET /auth/v1/oauth2/userinfo`).
///
/// Configure the underlying [`Client`] with an explicit auth origin (for example
/// [`super::DEFAULT_AUTH_ENDPOINT`], `https://auth.apps.paloaltonetworks.com`).
#[derive(Clone, Debug)]
pub struct OAuthUserInfoClient {
    client: Client,
}

impl OAuthUserInfoClient {
    pub fn new(client: Client) -> Result<Self> {
        client.require_auth(crate::engine::AuthKind::Strata)?;
        let client = if client.oauth_context().is_some() {
            client.with_tsg_header(false)?
        } else {
            client
        };
        Ok(Self { client })
    }

    pub fn client(&self) -> &Client {
        &self.client
    }

    /// Fetch OAuth 2.0 claims for the authenticated principal (`GET /auth/v1/oauth2/userinfo`).
    pub async fn get(&self, options: Option<&RequestOptions>) -> Result<OAuthUserInfo> {
        self.client
            .send_json(
                RawRequest::read("/auth/v1/oauth2/userinfo").named("shared.iam.userinfo.get"),
                options,
            )
            .await
    }
}
