//! Native typed product and shared model namespaces.
mod generated;
mod support;
pub use support::BinaryFile;
pub use support::{Extensions, OpenValue, TypedMap};
#[cfg(feature = "models-agentguard")]
pub mod agentguard;
#[cfg(feature = "models-dlp")]
pub mod dlp;
/// Current Enterprise DLP API v1 (incidents) model contracts.
#[cfg(feature = "models-dlp")]
pub mod dlp_api_v1;
/// Current Enterprise DLP API v2 model contracts.
#[cfg(feature = "models-dlp")]
pub mod dlp_api_v2;
#[cfg(feature = "models-gateway")]
pub mod gateway;
/// Current official Prisma AIRS AI Gateway model contracts.
#[cfg(feature = "models-gateway")]
pub mod gateway_official;
#[cfg(feature = "models-iam")]
pub mod iam;
#[cfg(feature = "models-management")]
pub mod management;
#[cfg(feature = "models-model-security")]
pub mod model_security;
/// Current Model Security data plane model contracts.
#[cfg(feature = "models-model-security")]
pub mod model_security_data_plane;
/// Current Model Security management plane model contracts.
#[cfg(feature = "models-model-security")]
pub mod model_security_management;
/// Pinned `pan-scm-sdk 0.15.1` Prisma Access deployment model contracts.
#[cfg(feature = "models-prisma-access-deployment")]
pub mod prisma_access_deployment;
/// Pinned `pan-scm-sdk 0.15.1` Prisma Access insights model contracts.
#[cfg(feature = "models-prisma-access-insights")]
pub mod prisma_access_insights;
/// Pinned `pan-scm-sdk 0.15.1` Prisma Access mobile agent model contracts.
#[cfg(feature = "models-prisma-access-mobile-agent")]
pub mod prisma_access_mobile_agent;
/// OpenAPI Prisma Access Mobile Users locations and enablement model contracts.
#[cfg(feature = "models-prisma-access-mobile-agent")]
pub mod prisma_access_mobile_users;
/// OpenAPI Prisma Access shared infrastructure settings model contracts.
#[cfg(feature = "models-prisma-access-deployment")]
pub mod prisma_access_shared_infrastructure;
#[cfg(feature = "models-red-team")]
pub mod red_team;
/// Current vendor dataplane model contracts.
#[cfg(feature = "models-red-team")]
pub mod red_team_data_plane;
/// Additive current management model contracts.
#[cfg(feature = "models-red-team")]
pub mod red_team_management;
#[cfg(feature = "models-scan")]
pub mod scan;
pub mod shared;
/// Pinned `pan-scm-sdk 0.15.1` Strata identity model contracts.
#[cfg(feature = "models-strata-identity")]
pub mod strata_identity;
/// Pinned `pan-scm-sdk 0.15.1` Strata incidents model contracts.
#[cfg(feature = "models-strata-incidents")]
pub mod strata_incidents;
/// Pinned `pan-scm-sdk 0.15.1` Strata network model contracts.
#[cfg(feature = "models-strata-network")]
pub mod strata_network;
/// Pinned `pan-scm-sdk 0.15.1` Strata objects model contracts.
#[cfg(feature = "models-strata-objects")]
pub mod strata_objects;
/// Pinned `pan-scm-sdk 0.15.1` Strata operations model contracts.
#[cfg(feature = "models-strata-operations")]
pub mod strata_operations;
/// Pinned `pan-scm-sdk 0.15.1` Strata security model contracts.
#[cfg(feature = "models-strata-security")]
pub mod strata_security;
/// Pinned `pan-scm-sdk 0.15.1` Strata setup model contracts.
#[cfg(feature = "models-strata-setup")]
pub mod strata_setup;
#[cfg(test)]
mod tests;
