//! Prisma Access Browser Management Console API (`/seb-api/v1/*`).
//!
//! Backed by pinned `PaloAltoNetworks/pan.dev` (`fdd6556`)
//! `PrismaAccess-Browser-Management-latest.yaml` covering all 79 paths / 126
//! management operations across Users, User Groups, Devices, Device Groups,
//! Applications (Read, Actions, Bulk, Categories, Plugins, Groups, Tags),
//! Assets (multipart upload), all 4 Policy planes (Access & Data,
//! Customization, Security, Sign-In), User Requests, Evidences, Integrations
//! (Cloud Storage & IDP Application Sync), and Configuration Management
//! (draft pending changes, publish, partial publish, discard, Terraform HCL export).

mod models_impl;

/// Default Prisma Access Browser endpoint (`https://api.sase.paloaltonetworks.com`).
pub const DEFAULT_PRISMA_BROWSER_ENDPOINT: &str = "https://api.sase.paloaltonetworks.com";

/// Typed contracts for Prisma Access Browser. Enabled by `models-prisma-browser`,
/// `prisma-browser`, or `models`.
pub mod models {
    pub use super::models_impl::{
        ApplicationGroupsListOptions, ApplicationTagsListOptions, ApplicationType,
        ApplicationsListOptions, BrowserApplication, BrowserApplicationGroup,
        BrowserApplicationTag, BrowserAssetUpload, BrowserCategoryList, BrowserDevice,
        BrowserDeviceGroup, BrowserPage, BrowserPendingChangesPage, BrowserPolicyItem,
        BrowserProviderList, BrowserResource, BrowserUser, BrowserUserGroup, BrowserUserRequest,
        BulkDeleteApplicationsRequest, ConfigurationMetadata, ConfigurationVersion,
        ConfigurationVersionRef, DeviceGroupsListOptions, DeviceIdsRequest, DevicesListOptions,
        EvidenceListOptions, PageInfo, PartialPublishDraftRequest, PendingChangesOptions,
        PolicyOverviewOptions, PublishDraftRequest, SortOrder, TerraformExportOptions,
        UserGroupMembersOptions, UserGroupsListOptions, UserIdsRequest, UserRequestActionRequest,
        UserRequestsListOptions, UsersListOptions,
    };
    pub use crate::models::BinaryFile;
}

#[cfg(feature = "prisma-browser")]
mod clients;

#[cfg(feature = "prisma-browser")]
pub use clients::{
    ApplicationGroupsClient, ApplicationTagsClient, ApplicationsClient, AssetsClient,
    ConfigurationClient, DeviceGroupsClient, DevicesClient, EvidencesClient, IntegrationsClient,
    PolicyClient, PolicyPlaneClient, PrismaBrowserClient, UserGroupsClient, UserRequestsClient,
    UsersClient,
};
#[cfg(feature = "prisma-browser")]
pub use models::*;
