//! Canonical SCM IAM scope and access-policy resources, independent of the AIRS product tree.
#[cfg(feature = "models-iam")]
mod access_policy_models;
/// Typed contracts of this family. Enabled by `models-iam`, by the product feature
/// and by `models`.
#[cfg(feature = "models-iam")]
pub mod models {
    pub use super::IamScopeResourceType;
    pub use super::access_policy_models::{
        IamAccessPolicy, IamAccessPolicyCreateRequest, IamAccessPolicyListOptions,
        IamAccessPolicyListResponse,
    };
    pub use crate::models::iam::*;
}
#[cfg(feature = "iam")]
mod access_policies;
#[cfg(feature = "iam")]
mod scopes;
#[cfg(feature = "iam")]
pub use crate::helpers::generate_workspace_scope_name;
#[cfg(feature = "iam")]
pub use access_policies::{
    IamAccessPoliciesClient, scope_resource_prn, tenant_resource_prn, validate_access_policy_id,
};
#[cfg(feature = "iam")]
pub use access_policy_models::{
    IamAccessPolicy, IamAccessPolicyCreateRequest, IamAccessPolicyListOptions,
    IamAccessPolicyListResponse,
};
#[cfg(feature = "iam")]
pub use scopes::{IamScopesClient, validate_scope_name};

/// Known and future SCM IAM scope resource types.
///
/// Ordinary `Debug` formatting is redacted so custom resource type values are
/// never printed implicitly. Use [`Self::as_str`] for explicit access.
#[cfg(feature = "models-iam")]
#[derive(Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum IamScopeResourceType {
    /// Prisma AIRS workspace (`"airs_workspace"`), identified by its Workspace Service UUID.
    AirsWorkspace,
    /// Any other or future SCM IAM scope resource type.
    Custom(String),
}
#[cfg(feature = "models-iam")]
crate::redaction::redacted_debug!(IamScopeResourceType);

#[cfg(feature = "models-iam")]
impl IamScopeResourceType {
    /// Wire `resource_type` string for Prisma AIRS workspaces (`"airs_workspace"`).
    pub const AIRS_WORKSPACE: &'static str = "airs_workspace";

    /// Parse a wire `resource_type` string into a typed variant without losing unknown values.
    pub fn from_wire(value: impl Into<String>) -> Self {
        let value = value.into();
        if value == Self::AIRS_WORKSPACE {
            Self::AirsWorkspace
        } else {
            Self::Custom(value)
        }
    }

    /// Return the wire `resource_type` string.
    pub fn as_str(&self) -> &str {
        match self {
            Self::AirsWorkspace => Self::AIRS_WORKSPACE,
            Self::Custom(value) => value.as_str(),
        }
    }
}

#[cfg(feature = "models-iam")]
impl AsRef<str> for IamScopeResourceType {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

#[cfg(feature = "models-iam")]
impl From<&str> for IamScopeResourceType {
    fn from(value: &str) -> Self {
        Self::from_wire(value)
    }
}

#[cfg(feature = "models-iam")]
impl From<String> for IamScopeResourceType {
    fn from(value: String) -> Self {
        Self::from_wire(value)
    }
}

#[cfg(feature = "models-iam")]
pub(super) fn check_tsg_id(tsg_id: &str) -> crate::Result<()> {
    if tsg_id.is_empty() || tsg_id.len() > 32 || !tsg_id.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(crate::Error::new(crate::ErrorKind::Validation));
    }
    Ok(())
}

#[cfg(feature = "models-iam")]
pub(super) fn check_scope_name(name: &str) -> crate::Result<()> {
    let mut bytes = name.bytes();
    if !bytes
        .next()
        .is_some_and(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        || !bytes.all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.' | b'-'))
    {
        return Err(crate::Error::new(crate::ErrorKind::Validation));
    }
    crate::config::encode_segment(name).map(|_| ())
}

#[cfg(feature = "models-iam")]
pub(super) fn format_tenant_resource_prn(tsg_id: &str) -> crate::Result<String> {
    check_tsg_id(tsg_id)?;
    Ok(format!("prn:{tsg_id}::::"))
}

#[cfg(feature = "models-iam")]
pub(super) fn format_scope_resource_prn(tsg_id: &str, scope_name: &str) -> crate::Result<String> {
    check_tsg_id(tsg_id)?;
    check_scope_name(scope_name)?;
    Ok(format!("prn:{tsg_id}::::{scope_name}"))
}
