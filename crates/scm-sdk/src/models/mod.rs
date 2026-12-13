//! Native typed product and shared model namespaces.
mod generated;
mod support;
pub use support::BinaryFile;
pub use support::{Extensions, TypedMap};
pub mod agentguard;
pub mod dlp;
/// Current Enterprise DLP API v1 (incidents) model contracts.
pub mod dlp_api_v1;
/// Current Enterprise DLP API v2 model contracts.
pub mod dlp_api_v2;
pub mod gateway;
/// Current official Prisma AIRS AI Gateway model contracts.
pub mod gateway_official;
pub mod iam;
pub mod management;
pub mod model_security;
/// Current Model Security data plane model contracts.
pub mod model_security_data_plane;
/// Current Model Security management plane model contracts.
pub mod model_security_management;
pub mod red_team;
/// Current vendor dataplane model contracts.
pub mod red_team_data_plane;
/// Additive current management model contracts.
pub mod red_team_management;
pub mod scan;
pub mod shared;
#[cfg(test)]
mod tests;
