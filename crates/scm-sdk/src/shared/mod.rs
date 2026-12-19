//! Reusable SCM contracts shared by product families.
pub mod models {
    pub use crate::models::shared::*;
}
pub mod iam;
#[cfg(feature = "models-subscription")]
pub mod subscription;
#[cfg(feature = "models-tenancy")]
pub mod tenancy;
