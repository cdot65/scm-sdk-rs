//! Canonical DLP resources, authenticated with an explicit SCM OAuth client.
/// Typed contracts of this family. Enabled by `models-dlp`, by the product feature
/// and by `models`.
#[cfg(feature = "models-dlp")]
pub mod models {
    pub use crate::models::dlp::*;
    /// Exact current incident schemas (`/v4/api/incidents`).
    pub use crate::models::dlp_api_v1 as api_v1;
    /// Exact current schemas of the resource families added after the 0.34.0 baseline.
    pub use crate::models::dlp_api_v2 as api_v2;
}
/// Root of one pinned v2 operation contract, or of one named v2 schema.
#[cfg(feature = "dlp")]
macro_rules! v2_root {
    ($operation:literal, $part:literal) => {
        concat!("vendor:dlp-v2:5c22b41:", $operation, ":", $part)
    };
    ($schema:literal) => {
        concat!("vendor:dlp-v2:5c22b41:", $schema)
    };
}
/// Root of one pinned v1 (incidents) operation contract.
#[cfg(feature = "dlp")]
macro_rules! v1_root {
    ($operation:literal, $part:literal) => {
        concat!("vendor:dlp-v1:5c22b41:", $operation, ":", $part)
    };
}
#[cfg(feature = "dlp")]
mod common;
#[cfg(feature = "dlp")]
mod data_patterns;
#[cfg(feature = "dlp")]
mod data_profiles;
#[cfg(feature = "dlp")]
mod dictionaries;
#[cfg(feature = "dlp")]
mod document_types;
#[cfg(feature = "dlp")]
mod edm_datasets;
#[cfg(feature = "dlp")]
mod endpoint_policies;
#[cfg(feature = "dlp")]
mod filtering_profiles;
#[cfg(feature = "dlp")]
mod incidents;
#[cfg(feature = "dlp")]
mod legacy_incidents;
#[cfg(feature = "dlp")]
mod ocr;
#[cfg(feature = "dlp")]
mod peripherals;
#[cfg(feature = "dlp")]
mod reports;
#[cfg(feature = "dlp")]
pub use common::{
    DataFilteringProfileListParams, DataPatternListParams, DataProfileListParams,
    DictionaryListParams, DocumentTypeListParams, EdmDatasetListParams, EndpointPolicyListParams,
    FilteringStatus, PeripheralListParams, SpringListParams,
};
#[cfg(feature = "dlp")]
pub use data_patterns::DataPatternsClient;
#[cfg(feature = "dlp")]
pub use data_profiles::DataProfilesClient;
#[cfg(feature = "dlp")]
pub use dictionaries::{DictionariesClient, DictionaryUpload};
#[cfg(feature = "dlp")]
pub use document_types::{DocumentTypeUpload, DocumentTypesClient};
#[cfg(feature = "dlp")]
pub use edm_datasets::EdmDatasetsClient;
#[cfg(feature = "dlp")]
pub use endpoint_policies::EndpointPoliciesClient;
#[cfg(feature = "dlp")]
pub use filtering_profiles::DataFilteringProfilesClient;
#[cfg(feature = "dlp")]
pub use incidents::{IncidentResultsParams, IncidentsClient};
#[cfg(feature = "dlp")]
pub use legacy_incidents::{LegacyIncidentListParams, LegacyIncidentsClient};
#[cfg(feature = "dlp")]
pub use ocr::OcrEnablementClient;
#[cfg(feature = "dlp")]
pub use peripherals::PeripheralsClient;
#[cfg(feature = "dlp")]
pub use reports::ReportsClient;

/// DLP facade using the caller's endpoint, OAuth identity and transport policy.
#[cfg(feature = "dlp")]
#[derive(Clone, Debug)]
pub struct DlpClient {
    client: crate::Client,
}
#[cfg(feature = "dlp")]
impl DlpClient {
    /// Create canonical DLP resources from an OAuth client with an explicit DLP base.
    ///
    /// Enable `dlp`. The endpoint belongs to DLP and is not inferred from an AIRS
    /// management base. The caller retains runtime, transport and credential ownership.
    ///
    /// ```no_run
    /// use scm_sdk::{Client, Result, dlp::{DataPatternListParams, DlpClient}};
    /// async fn pattern_page(oauth: Client) -> Result<()> {
    ///     let dlp = DlpClient::new(oauth)?;
    ///     let query = DataPatternListParams::new().page(0).size(20);
    ///     let _page = dlp.data_patterns().list(&query, None).await?;
    ///     Ok(())
    /// }
    /// ```
    pub fn new(client: crate::Client) -> crate::Result<Self> {
        client.require_auth(crate::engine::AuthKind::OAuth)?;
        Ok(Self { client })
    }
    /// Borrow the configured DLP client and its shared session.
    pub fn client(&self) -> &crate::Client {
        &self.client
    }
    /// Access data pattern definitions.
    pub fn data_patterns(&self) -> DataPatternsClient {
        DataPatternsClient {
            client: self.client.clone(),
        }
    }
    /// Access DLP data profiles.
    pub fn data_profiles(&self) -> DataProfilesClient {
        DataProfilesClient {
            client: self.client.clone(),
        }
    }
    /// Access dictionaries, including explicit bounded file uploads.
    pub fn dictionaries(&self) -> DictionariesClient {
        DictionariesClient {
            client: self.client.clone(),
        }
    }
    /// Access data filtering profiles.
    pub fn data_filtering_profiles(&self) -> DataFilteringProfilesClient {
        DataFilteringProfilesClient {
            client: self.client.clone(),
        }
    }
    /// Access peripheral devices used by endpoint policies.
    pub fn peripherals(&self) -> PeripheralsClient {
        PeripheralsClient {
            client: self.client.clone(),
        }
    }
    /// Access OCR enablement per target service.
    pub fn ocr(&self) -> OcrEnablementClient {
        OcrEnablementClient {
            client: self.client.clone(),
        }
    }
    /// Access endpoint DLP policies.
    pub fn endpoint_policies(&self) -> EndpointPoliciesClient {
        EndpointPoliciesClient {
            client: self.client.clone(),
        }
    }
    /// Access document types, including explicit bounded file uploads.
    pub fn document_types(&self) -> DocumentTypesClient {
        DocumentTypesClient {
            client: self.client.clone(),
        }
    }
    /// Access exact data matching datasets.
    pub fn edm_datasets(&self) -> EdmDatasetsClient {
        EdmDatasetsClient {
            client: self.client.clone(),
        }
    }
    /// Access scan reports.
    pub fn reports(&self) -> ReportsClient {
        ReportsClient {
            client: self.client.clone(),
        }
    }
    /// Access incident inventory, detail, export and bulk update.
    pub fn incidents(&self) -> IncidentsClient {
        IncidentsClient {
            client: self.client.clone(),
        }
    }
    /// Access the incident routes upstream marks as deprecated.
    pub fn legacy_incidents(&self) -> LegacyIncidentsClient {
        LegacyIncidentsClient {
            client: self.client.clone(),
        }
    }
}
