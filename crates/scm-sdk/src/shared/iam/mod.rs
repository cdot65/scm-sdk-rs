//! Canonical SCM IAM scope resources, independent of the AIRS product tree.
/// Typed contracts of this family. Enabled by `models-iam`, by the product feature
/// and by `models`.
#[cfg(feature = "models-iam")]
pub mod models {
    pub use crate::models::iam::*;
}
#[cfg(feature = "iam")]
mod scopes;
#[cfg(feature = "iam")]
pub use crate::helpers::generate_workspace_scope_name;
#[cfg(feature = "iam")]
pub use scopes::{IamScopesClient, validate_scope_name};
