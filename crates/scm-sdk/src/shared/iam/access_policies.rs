//! Tenant IAM access policies client (`/access_policies`).
use super::access_policy_models::{
    IamAccessPolicy, IamAccessPolicyCreateRequest, IamAccessPolicyListOptions,
    IamAccessPolicyListResponse,
};
use crate::{Client, Error, ErrorKind, RawRequest, RequestOptions, Result};
use http::Method;

/// Format a tenant-root IAM resource PRN (`prn:<tsg_id>::::`).
///
/// Errors never echo the supplied tenant identifier.
pub fn tenant_resource_prn(tsg_id: &str) -> Result<String> {
    super::format_tenant_resource_prn(tsg_id)
}

/// Format a scope-targeted IAM resource PRN (`prn:<tsg_id>::::<scope_name>`).
///
/// Validates both `tsg_id` and `scope_name` locally; errors never echo supplied values.
pub fn scope_resource_prn(tsg_id: &str, scope_name: &str) -> Result<String> {
    super::format_scope_resource_prn(tsg_id, scope_name)
}

/// Validate an IAM access policy path identifier before dispatch.
///
/// Accepts UUIDs and ASCII identifier segments starting with an alphanumeric
/// character followed by `[A-Za-z0-9_.-]`. Errors never echo the supplied ID.
pub fn validate_access_policy_id(id: &str) -> Result<()> {
    let mut bytes = id.bytes();
    if !bytes
        .next()
        .is_some_and(|byte| byte.is_ascii_alphanumeric())
        || !bytes.all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.' | b'-'))
    {
        return Err(Error::new(ErrorKind::Validation));
    }
    crate::config::encode_segment(id).map(|_| ())
}

/// Tenant IAM access policies (`/access_policies`).
///
/// Configure the client endpoint explicitly, including `/iam/v1` (for example
/// `https://api.apps.paloaltonetworks.com/iam/v1`). Reads and writes retain the
/// caller's transport, destination policy, and session.
#[derive(Clone, Debug)]
pub struct IamAccessPoliciesClient {
    client: Client,
}

impl IamAccessPoliciesClient {
    /// Create an IAM access policies client and derive its tenant header from OAuth identity.
    ///
    /// Enable `iam` and supply the IAM base, including `/iam/v1`, on the client.
    /// No environment lookup or token exchange occurs during construction.
    ///
    /// ```no_run
    /// use scm_sdk::{Client, Result, shared::iam::IamAccessPoliciesClient};
    /// async fn assign_service_account(oauth: Client) -> Result<()> {
    ///     let policies = IamAccessPoliciesClient::new(oauth)?;
    ///     let _assigned = policies
    ///         .assign_scope(
    ///             "automation@123456789.iam.panserviceaccount.com",
    ///             "superuser",
    ///             "ws_example_a1b2c3",
    ///             None,
    ///         )
    ///         .await?;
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

    /// List access policies (`GET /access_policies`), optionally filtered by `role` or `principal`.
    pub async fn list(
        &self,
        query: &IamAccessPolicyListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<IamAccessPolicyListResponse> {
        let params = query.to_query()?;
        let mut request =
            RawRequest::read("/access_policies").named("shared.iam.access_policies.list");
        if !params.is_empty() {
            request = request.query(params);
        }
        self.client.send_json(request, options).await
    }

    /// Fetch a single access policy by identifier (`GET /access_policies/{id}`).
    pub async fn get(&self, id: &str, options: Option<&RequestOptions>) -> Result<IamAccessPolicy> {
        validate_access_policy_id(id)?;
        let request = RawRequest::read("/access_policies")
            .segment(id)?
            .named("shared.iam.access_policies.get");
        self.client.send_json(request, options).await
    }

    /// Assign an access policy (`POST /access_policies`).
    ///
    /// This mutation is never automatically replayed; an ambiguous transport or
    /// post-send decode failure retains [`crate::RemoteOutcome::Unknown`].
    pub async fn create(
        &self,
        body: &IamAccessPolicyCreateRequest,
        options: Option<&RequestOptions>,
    ) -> Result<IamAccessPolicy> {
        body.validate()?;
        let request = RawRequest::new(Method::POST, "/access_policies")
            .named("shared.iam.access_policies.create")
            .json(body, self.client.limits().max_request_bytes)?;
        self.client.send_json(request, options).await
    }

    /// Assign `role` to `principal` on `scope_name` within this client's OAuth tenant.
    ///
    /// Formats `resource` as `prn:<tsg_id>::::<scope_name>` from the immutable
    /// tenant ID on the OAuth provider context and sends `POST /access_policies`.
    /// This mutation is never automatically replayed.
    pub async fn assign_scope(
        &self,
        principal: &str,
        role: &str,
        scope_name: &str,
        options: Option<&RequestOptions>,
    ) -> Result<IamAccessPolicy> {
        let tsg_id = self
            .client
            .oauth_context()
            .ok_or_else(|| Error::new(ErrorKind::Configuration))?
            .tsg_id();
        let request = IamAccessPolicyCreateRequest::for_scope(tsg_id, scope_name, principal, role)?;
        self.create(&request, options).await
    }

    /// Assign `role` to `principal` on `scope_name` within an explicitly supplied `tsg_id`.
    ///
    /// Works with both OAuth2 and caller-managed bearer tokens. Formats `resource`
    /// as `prn:<tsg_id>::::<scope_name>` and sends `POST /access_policies`.
    /// This mutation is never automatically replayed.
    pub async fn assign_scope_for_tenant(
        &self,
        tsg_id: &str,
        principal: &str,
        role: &str,
        scope_name: &str,
        options: Option<&RequestOptions>,
    ) -> Result<IamAccessPolicy> {
        let request = IamAccessPolicyCreateRequest::for_scope(tsg_id, scope_name, principal, role)?;
        self.create(&request, options).await
    }

    /// Remove an access policy by identifier (`DELETE /access_policies/{id}`).
    ///
    /// This mutation is never automatically replayed.
    pub async fn delete(&self, id: &str, options: Option<&RequestOptions>) -> Result<()> {
        validate_access_policy_id(id)?;
        let request = RawRequest::new(Method::DELETE, "/access_policies")
            .segment(id)?
            .named("shared.iam.access_policies.delete");
        self.client.send_empty(request, options).await
    }
}
