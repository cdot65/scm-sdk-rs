//! Prisma AIRS Model Security, with separate OAuth data and management planes.
/// Typed contracts of this family. Enabled by `models-model-security`, by the product feature
/// and by `models`.
#[cfg(feature = "models-model-security")]
pub mod models {
    pub use crate::models::model_security::*;
    /// Exact current data plane schemas, alongside the compatible existing models.
    pub use crate::models::model_security_data_plane as data_plane;
    /// Exact current management plane schemas, alongside the compatible existing models.
    pub use crate::models::model_security_management as management;
}
/// Root of one pinned data plane operation contract (`query`, `body` or `response`).
#[cfg(feature = "model-security")]
macro_rules! data_root {
    ($operation:literal, $part:literal) => {
        concat!("vendor:model-security-dp:5c22b41:", $operation, ":", $part)
    };
}
/// Root of one pinned management plane operation contract.
#[cfg(feature = "model-security")]
macro_rules! management_root {
    ($operation:literal, $part:literal) => {
        concat!(
            "vendor:model-security-mgmt:5c22b41:",
            $operation,
            ":",
            $part
        )
    };
}
#[cfg(feature = "model-security")]
mod artifact_overrides;
#[cfg(feature = "model-security")]
mod artifact_scans;
#[cfg(feature = "model-security")]
mod artifacts;
#[cfg(feature = "model-security")]
mod client;
#[cfg(feature = "model-security")]
mod custom_rules;
#[cfg(feature = "model-security")]
mod groups;
#[cfg(feature = "model-security")]
mod inventory;
#[cfg(feature = "model-security")]
mod query;
#[cfg(feature = "model-security")]
mod scans;
#[cfg(feature = "model-security")]
mod supply_chain_groups;
#[cfg(feature = "model-security")]
use crate::{
    Client, Error, ErrorKind, Result,
    data::{FiniteNumber, Patch},
    engine::AuthKind,
};
#[cfg(feature = "model-security")]
pub use artifact_overrides::{ArtifactOverrideListOptions, ModelSecurityArtifactOverridesClient};
#[cfg(feature = "model-security")]
pub use artifact_scans::{
    ArtifactScanEvaluationListOptions, ArtifactScanListOptions, ArtifactScanViolationListOptions,
    ModelSecurityArtifactScansClient,
};
#[cfg(feature = "model-security")]
pub use artifacts::{ArtifactListOptions, ModelSecurityArtifactsClient};
#[cfg(feature = "model-security")]
pub use client::ModelSecurityClient;
#[cfg(feature = "model-security")]
pub use custom_rules::ModelSecurityCustomRulesClient;
#[cfg(feature = "model-security")]
pub use groups::ModelSecurityGroupsClient;
#[cfg(feature = "model-security")]
pub use inventory::{ModelSecurityModelsClient, ModelSecurityRulesClient};
#[cfg(feature = "model-security")]
pub use query::*;
#[cfg(feature = "model-security")]
pub use scans::{ModelSecurityScansClient, ScanCursor};
#[cfg(feature = "model-security")]
pub use supply_chain_groups::{
    ModelSecuritySupplyChainGroupsClient, SupplyChainGroupListOptions,
    SupplyChainRuleInstanceListOptions,
};
#[cfg(feature = "model-security")]
fn oauth(client: Client) -> Result<Client> {
    client.require_auth(AuthKind::OAuth)?;
    client.with_tsg_header(false)
}
#[cfg(feature = "model-security")]
fn uuid(value: &str) -> Result<()> {
    if crate::data::is_uuid(value) {
        Ok(())
    } else {
        Err(Error::new(ErrorKind::Validation))
    }
}
#[cfg(feature = "model-security")]
fn integer(value: &FiniteNumber) -> Result<u64> {
    match value.as_f64() {
        Some(v) if v >= 0.0 && v.fract() == 0.0 && v <= 9_007_199_254_740_991.0 => Ok(v as u64),
        _ => Err(Error::new(ErrorKind::Decode)),
    }
}
#[cfg(feature = "model-security")]
fn total(value: &Patch<FiniteNumber>) -> Result<Option<u64>> {
    match value {
        Patch::Unset | Patch::Null => Ok(None),
        Patch::Value(value) => integer(value).map(Some),
    }
}
#[cfg(feature = "model-security")]
fn next_skip(skip: u64, count: usize, limit: u32, total: Option<u64>) -> Result<Option<u64>> {
    if count == 0 {
        return Ok(None);
    }
    let next = skip
        .checked_add(u64::try_from(count).map_err(|_| Error::new(ErrorKind::Limit))?)
        .filter(|v| *v <= 9_007_199_254_740_991)
        .ok_or_else(|| Error::new(ErrorKind::Limit))?;
    let more = total.map_or(count == limit as usize, |total| next < total);
    Ok(more.then_some(next))
}
/// Validate a data plane query against its pinned operation contract before auth.
#[cfg(feature = "model-security")]
fn data_query(operation: &str, query: Vec<(String, String)>) -> Result<Vec<(String, String)>> {
    static CONTRACTS: crate::vendor_contract::Contracts = std::sync::OnceLock::new();
    crate::vendor_contract::checked_query(
        &CONTRACTS,
        include_str!("data_contract.json"),
        operation,
        query,
    )
}
/// Validate a management plane query against its pinned operation contract before auth.
#[cfg(feature = "model-security")]
fn management_query(
    operation: &str,
    query: Vec<(String, String)>,
) -> Result<Vec<(String, String)>> {
    static CONTRACTS: crate::vendor_contract::Contracts = std::sync::OnceLock::new();
    crate::vendor_contract::checked_query(
        &CONTRACTS,
        include_str!("management_contract.json"),
        operation,
        query,
    )
}
/// The next offset of a skip/limit walk. A capped count is not a usable total.
#[cfg(feature = "model-security")]
fn next_offset(
    skip: u64,
    count: usize,
    limit: u32,
    reported: &Patch<FiniteNumber>,
    count_capped: bool,
) -> Result<Option<u64>> {
    let reported = if count_capped { None } else { total(reported)? };
    next_skip(skip, count, limit, reported)
}
