//! Canonical SCM IAM scope and access-policy resources, independent of the AIRS product tree.
#[cfg(feature = "models-iam")]
mod access_policy_models;
/// Typed contracts of this family. Enabled by `models-iam`, by the product feature
/// and by `models`.
#[cfg(feature = "models-iam")]
pub mod models {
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
