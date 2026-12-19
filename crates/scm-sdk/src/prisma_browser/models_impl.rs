//! Redacted lossless models and query options for Prisma Access Browser Management Console API (`/seb-api/v1/*`).

use crate::data::{Extensions, JsonValue, Optional, Patch};
#[cfg(feature = "prisma-browser")]
use crate::{Error, ErrorKind, Result};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value;

#[cfg(feature = "prisma-browser")]
pub(super) fn validate_nonblank(value: &str) -> Result<()> {
    if value.is_empty() || value.trim() != value || value.chars().any(char::is_control) {
        return Err(Error::new(ErrorKind::Validation));
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Core enums, pagination & dynamic lossless resource wrapper
// ---------------------------------------------------------------------------

/// Configuration version selector (`draft` or `active`).
#[derive(Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ConfigurationVersion {
    Draft,
    Active,
    Custom(String),
}
crate::redaction::redacted_debug!(ConfigurationVersion);

impl ConfigurationVersion {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Draft => "draft",
            Self::Active => "active",
            Self::Custom(v) => v.as_str(),
        }
    }
}

/// Sort direction (`asc` or `desc`).
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SortOrder {
    Asc,
    Desc,
}
crate::redaction::redacted_debug!(SortOrder);

impl SortOrder {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Asc => "asc",
            Self::Desc => "desc",
        }
    }
}

/// Application category/type path and filter enum.
#[derive(Clone, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ApplicationType {
    Custom,
    Private,
    NonWeb,
    LocalDesktopCustom,
    Saas,
    Remote,
    Other(String),
}
crate::redaction::redacted_debug!(ApplicationType);

impl ApplicationType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Custom => "custom",
            Self::Private => "private",
            Self::NonWeb => "non-web",
            Self::LocalDesktopCustom => "localdesktopcustom",
            Self::Saas => "saas",
            Self::Remote => "remote",
            Self::Other(v) => v.as_str(),
        }
    }
}

/// Configuration version metadata returned alongside paginated collections.
#[derive(Clone, Default, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct ConfigurationVersionRef {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub number: Patch<i64>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub status: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(ConfigurationVersionRef);

/// Envelope metadata (`metadata.configurationVersion`).
#[derive(Clone, Default, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct ConfigurationMetadata {
    #[serde(
        default,
        rename = "configurationVersion",
        skip_serializing_if = "Patch::is_unset"
    )]
    pub configuration_version: Patch<ConfigurationVersionRef>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(ConfigurationMetadata);

/// Cursor pagination footer (`pageInfo`).
#[derive(Clone, Default, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct PageInfo {
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub cursor: Patch<String>,
    #[serde(
        default,
        rename = "hasNextPage",
        skip_serializing_if = "Patch::is_unset"
    )]
    pub has_next_page: Patch<bool>,
    #[serde(
        default,
        rename = "totalCount",
        skip_serializing_if = "Patch::is_unset"
    )]
    pub total_count: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(PageInfo);

/// Standard Prisma Access Browser paginated list envelope (`{data, metadata, pageInfo}`).
#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[serde(bound(deserialize = "T: Deserialize<'de>"))]
#[non_exhaustive]
pub struct BrowserPage<T> {
    #[serde(default)]
    pub data: Vec<T>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub metadata: Patch<ConfigurationMetadata>,
    #[serde(default, rename = "pageInfo", skip_serializing_if = "Patch::is_unset")]
    pub page_info: Patch<PageInfo>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}

impl<T> std::fmt::Debug for BrowserPage<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BrowserPage")
            .field("len", &self.data.len())
            .finish_non_exhaustive()
    }
}

/// Redacted lossless JSON payload wrapper for flexible Prisma Browser request and response bodies.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct BrowserResource {
    pub body: JsonValue,
}
crate::redaction::redacted_debug!(BrowserResource);

impl BrowserResource {
    pub fn new(body: JsonValue) -> Self {
        Self { body }
    }

    pub fn as_value(&self) -> &Value {
        self.body.as_value()
    }

    pub fn deserialize_as<T: serde::de::DeserializeOwned>(&self) -> crate::Result<T> {
        crate::json_decode::from_value(self.body.as_value().clone())
            .map_err(|_| crate::Error::new(crate::ErrorKind::Decode))
    }
}

impl<'de> Deserialize<'de> for BrowserResource {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        Ok(Self {
            body: JsonValue::new(Value::deserialize(deserializer)?),
        })
    }
}

impl Serialize for BrowserResource {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        self.body.serialize(serializer)
    }
}

// ---------------------------------------------------------------------------
// Core typed resource models
// ---------------------------------------------------------------------------

/// User record returned by `/seb-api/v1/users`.
#[derive(Clone, Default, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct BrowserUser {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub name: Patch<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub email: Patch<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub status: Patch<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub provider: Patch<String>,
    #[serde(
        default,
        rename = "externalId",
        skip_serializing_if = "Patch::is_unset"
    )]
    pub external_id: Patch<String>,
    #[serde(default, rename = "firstSeen", skip_serializing_if = "Patch::is_unset")]
    pub first_seen: Patch<String>,
    #[serde(default, rename = "lastSeen", skip_serializing_if = "Patch::is_unset")]
    pub last_seen: Patch<String>,
    #[serde(
        default,
        rename = "deletedTime",
        skip_serializing_if = "Patch::is_unset"
    )]
    pub deleted_time: Patch<String>,
    #[serde(default, rename = "deviceIds", skip_serializing_if = "Patch::is_unset")]
    pub device_ids: Patch<Vec<String>>,
    #[serde(
        default,
        rename = "userGroups",
        skip_serializing_if = "Patch::is_unset"
    )]
    pub user_groups: Patch<Vec<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(BrowserUser);

/// User Group record returned by `/seb-api/v1/user-groups`.
#[derive(Clone, Default, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct BrowserUserGroup {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub name: Patch<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub description: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(BrowserUserGroup);

/// Device record returned by `/seb-api/v1/devices`.
#[derive(Clone, Default, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct BrowserDevice {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub hostname: Patch<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub status: Patch<String>,
    #[serde(default, rename = "osType", skip_serializing_if = "Patch::is_unset")]
    pub os_type: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(BrowserDevice);

/// Device Group record returned by `/seb-api/v1/device-groups`.
#[derive(Clone, Default, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct BrowserDeviceGroup {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub name: Patch<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub description: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(BrowserDeviceGroup);

/// Application record returned by `/seb-api/v1/applications`.
#[derive(Clone, Default, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct BrowserApplication {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub name: Patch<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub description: Patch<String>,
    #[serde(default, rename = "type", skip_serializing_if = "Patch::is_unset")]
    pub application_type: Patch<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub category: Patch<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub classification: Patch<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub catalog_name: Patch<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub urls: Patch<Vec<JsonValue>>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub tags: Patch<Vec<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(BrowserApplication);

/// Application Categories response (`GET /seb-api/v1/applications/categories`).
#[derive(Clone, Default, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct BrowserCategoryList {
    #[serde(default)]
    pub data: Vec<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(BrowserCategoryList);

/// Application Group record returned by `/seb-api/v1/application-groups`.
#[derive(Clone, Default, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct BrowserApplicationGroup {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub name: Patch<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub description: Patch<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub applications: Patch<Vec<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(BrowserApplicationGroup);

/// Application Tag record returned by `/seb-api/v1/applications/tags`.
#[derive(Clone, Default, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct BrowserApplicationTag {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub name: Patch<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub description: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(BrowserApplicationTag);

/// Asset upload response returned by `POST /seb-api/v1/assets/*`.
///
/// Each asset endpoint returns an endpoint-specific ID key (`backgroundImageId`,
/// `browserIconId`, `companyLogoId`, `eulaId`, `pacFileId`, or `webAppIconId`).
/// Use [`Self::asset_id`] to read whichever ID field the server populated.
#[derive(Clone, Default, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct BrowserAssetUpload {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub id: Optional<String>,
    #[serde(
        default,
        rename = "backgroundImageId",
        skip_serializing_if = "Optional::is_unset"
    )]
    pub background_image_id: Optional<String>,
    #[serde(
        default,
        rename = "browserIconId",
        skip_serializing_if = "Optional::is_unset"
    )]
    pub browser_icon_id: Optional<String>,
    #[serde(
        default,
        rename = "companyLogoId",
        skip_serializing_if = "Optional::is_unset"
    )]
    pub company_logo_id: Optional<String>,
    #[serde(default, rename = "eulaId", skip_serializing_if = "Optional::is_unset")]
    pub eula_id: Optional<String>,
    #[serde(
        default,
        rename = "pacFileId",
        skip_serializing_if = "Optional::is_unset"
    )]
    pub pac_file_id: Optional<String>,
    #[serde(
        default,
        rename = "webAppIconId",
        skip_serializing_if = "Optional::is_unset"
    )]
    pub web_app_icon_id: Optional<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub url: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(BrowserAssetUpload);

impl BrowserAssetUpload {
    /// Return the uploaded asset identifier regardless of which endpoint-specific
    /// JSON key (`pacFileId`, `companyLogoId`, `backgroundImageId`, `browserIconId`,
    /// `eulaId`, `webAppIconId`, or `id`) the server returned.
    pub fn asset_id(&self) -> Option<&str> {
        [
            &self.id,
            &self.background_image_id,
            &self.browser_icon_id,
            &self.company_logo_id,
            &self.eula_id,
            &self.pac_file_id,
            &self.web_app_icon_id,
        ]
        .into_iter()
        .find_map(|field| field.as_ref().into_option().map(String::as_str))
    }
}

/// Policy overview item (section or rule) across all 4 Prisma Browser policy planes.
#[derive(Clone, Default, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct BrowserPolicyItem {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub name: Patch<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub description: Patch<String>,
    #[serde(default, rename = "type", skip_serializing_if = "Patch::is_unset")]
    pub item_type: Patch<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub mode: Patch<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub position: Patch<i64>,
    #[serde(
        default,
        rename = "evaluationOrder",
        skip_serializing_if = "Patch::is_unset"
    )]
    pub evaluation_order: Patch<i64>,
    #[serde(
        default,
        rename = "isBaseline",
        skip_serializing_if = "Patch::is_unset"
    )]
    pub is_baseline: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(BrowserPolicyItem);

/// User Request record returned by `/seb-api/v1/user-requests`.
#[derive(Clone, Default, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct BrowserUserRequest {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub status: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(BrowserUserRequest);

/// Integrations provider list (`{"providers": [...]}`).
#[derive(Clone, Default, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct BrowserProviderList {
    #[serde(default)]
    pub providers: Vec<JsonValue>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(BrowserProviderList);

/// Pending draft changes collection (`GET /seb-api/v1/configuration-management/draft/pending-changes`).
#[derive(Clone, Default, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct BrowserPendingChangesPage {
    #[serde(default)]
    pub data: Vec<JsonValue>,
    #[serde(
        default,
        rename = "draftUpdateTime",
        skip_serializing_if = "Patch::is_unset"
    )]
    pub draft_update_time: Patch<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub metadata: Patch<ConfigurationMetadata>,
    #[serde(default, rename = "pageInfo", skip_serializing_if = "Patch::is_unset")]
    pub page_info: Patch<PageInfo>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(BrowserPendingChangesPage);

// ---------------------------------------------------------------------------
// Action & Configuration Request Types
// ---------------------------------------------------------------------------

/// Bulk user action request (`force-reauth`, `resume`, `suspend`).
#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct UserIdsRequest {
    #[serde(rename = "userIds")]
    pub user_ids: Vec<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(UserIdsRequest);

impl UserIdsRequest {
    pub fn new(user_ids: Vec<String>) -> Self {
        Self {
            user_ids,
            extensions: Extensions::new(),
        }
    }

    #[cfg(feature = "prisma-browser")]
    pub(super) fn validate(&self) -> Result<()> {
        if self.user_ids.is_empty() {
            return Err(Error::new(ErrorKind::Validation));
        }
        for id in &self.user_ids {
            validate_nonblank(id)?;
        }
        Ok(())
    }
}

/// Bulk device action request (`archive`, `delete`, `force-reauth`, `restore`, `resume`, `suspend`).
#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct DeviceIdsRequest {
    #[serde(rename = "deviceIds")]
    pub device_ids: Vec<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(DeviceIdsRequest);

impl DeviceIdsRequest {
    pub fn new(device_ids: Vec<String>) -> Self {
        Self {
            device_ids,
            extensions: Extensions::new(),
        }
    }

    #[cfg(feature = "prisma-browser")]
    pub(super) fn validate(&self) -> Result<()> {
        if self.device_ids.is_empty() {
            return Err(Error::new(ErrorKind::Validation));
        }
        for id in &self.device_ids {
            validate_nonblank(id)?;
        }
        Ok(())
    }
}

/// Bulk application delete request (`POST /seb-api/v1/applications/bulk-delete`).
#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct BulkDeleteApplicationsRequest {
    #[serde(rename = "appIds", alias = "ids")]
    pub ids: Vec<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(BulkDeleteApplicationsRequest);

impl BulkDeleteApplicationsRequest {
    pub fn new(ids: Vec<String>) -> Self {
        Self {
            ids,
            extensions: Extensions::new(),
        }
    }

    #[cfg(feature = "prisma-browser")]
    pub(super) fn validate(&self) -> Result<()> {
        if self.ids.is_empty() {
            return Err(Error::new(ErrorKind::Validation));
        }
        for id in &self.ids {
            validate_nonblank(id)?;
        }
        Ok(())
    }
}

/// Action body for `POST /seb-api/v1/user-requests/{id}/action`.
#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct UserRequestActionRequest {
    pub action: String,
    #[serde(
        default,
        rename = "adminComment",
        skip_serializing_if = "Optional::is_unset"
    )]
    pub admin_comment: Optional<String>,
    #[serde(
        default,
        rename = "adminBypassTimeframe",
        skip_serializing_if = "Optional::is_unset"
    )]
    pub admin_bypass_timeframe: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub reason: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(UserRequestActionRequest);

impl UserRequestActionRequest {
    pub fn new(action: impl Into<String>) -> Self {
        Self {
            action: action.into(),
            admin_comment: Optional::Unset,
            admin_bypass_timeframe: Optional::Unset,
            reason: Optional::Unset,
            extensions: Extensions::new(),
        }
    }

    pub fn with_admin_comment(mut self, comment: impl Into<String>) -> Self {
        self.admin_comment = Optional::Value(comment.into());
        self
    }

    pub fn with_admin_bypass_timeframe(mut self, timeframe: impl Into<String>) -> Self {
        self.admin_bypass_timeframe = Optional::Value(timeframe.into());
        self
    }

    pub fn with_reason(mut self, reason: impl Into<String>) -> Self {
        self.reason = Optional::Value(reason.into());
        self
    }

    #[cfg(feature = "prisma-browser")]
    pub(super) fn validate(&self) -> Result<()> {
        validate_nonblank(&self.action)
    }
}

/// Request body for `POST /seb-api/v1/configuration-management/draft/publish`.
#[derive(Clone, Default, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct PublishDraftRequest {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub description: Optional<String>,
    #[serde(
        default,
        rename = "draftUpdateTime",
        skip_serializing_if = "Optional::is_unset"
    )]
    pub draft_update_time: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(PublishDraftRequest);

impl PublishDraftRequest {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Optional::Value(description.into());
        self
    }

    pub fn with_draft_update_time(mut self, draft_update_time: impl Into<String>) -> Self {
        self.draft_update_time = Optional::Value(draft_update_time.into());
        self
    }
}

/// Request body for `POST /seb-api/v1/configuration-management/draft/partial-publish`.
#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct PartialPublishDraftRequest {
    #[serde(rename = "entityIds")]
    pub entity_ids: Vec<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub description: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(PartialPublishDraftRequest);

impl PartialPublishDraftRequest {
    pub fn new(entity_ids: Vec<String>) -> Self {
        Self {
            entity_ids,
            description: Optional::Unset,
            extensions: Extensions::new(),
        }
    }

    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Optional::Value(description.into());
        self
    }

    #[cfg(feature = "prisma-browser")]
    pub(super) fn validate(&self) -> Result<()> {
        if self.entity_ids.is_empty() {
            return Err(Error::new(ErrorKind::Validation));
        }
        for id in &self.entity_ids {
            validate_nonblank(id)?;
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Query option builders (all redacted in Debug; support multi-value filters)
// ---------------------------------------------------------------------------

#[derive(Clone, Default, PartialEq, Eq)]
struct QueryPairs(Vec<(String, String)>);

impl QueryPairs {
    fn push(&mut self, key: impl Into<String>, value: impl Into<String>) {
        self.0.push((key.into(), value.into()));
    }

    #[cfg(feature = "prisma-browser")]
    fn validate_and_clone(&self) -> Result<Vec<(String, String)>> {
        for (k, v) in &self.0 {
            validate_nonblank(k)?;
            validate_nonblank(v)?;
        }
        Ok(self.0.clone())
    }
}

macro_rules! query_options_struct {
    ($name:ident, $doc:literal) => {
        #[doc = $doc]
        #[derive(Clone, Default, PartialEq, Eq)]
        #[non_exhaustive]
        pub struct $name {
            pairs: QueryPairs,
        }
        crate::redaction::redacted_debug!($name);

        impl $name {
            pub fn new() -> Self {
                Self::default()
            }

            pub fn with_param(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
                self.pairs.push(key, value);
                self
            }

            pub fn with_limit(mut self, limit: u32) -> Self {
                self.pairs.push("limit", limit.to_string());
                self
            }

            pub fn with_cursor(mut self, cursor: impl Into<String>) -> Self {
                self.pairs.push("cursor", cursor);
                self
            }

            pub fn with_include_total_count(mut self, include: bool) -> Self {
                self.pairs.push("includeTotalCount", include.to_string());
                self
            }

            pub fn with_sort(mut self, sort: impl Into<String>) -> Self {
                self.pairs.push("sort", sort);
                self
            }

            pub fn with_order(mut self, order: SortOrder) -> Self {
                self.pairs.push("order", order.as_str());
                self
            }

            pub fn with_configuration_version(mut self, version: ConfigurationVersion) -> Self {
                self.pairs.push("configurationVersion", version.as_str());
                self
            }

            #[cfg(feature = "prisma-browser")]
            pub(super) fn to_query(&self) -> Result<Vec<(String, String)>> {
                self.pairs.validate_and_clone()
            }
        }
    };
}

query_options_struct!(
    UsersListOptions,
    "Query filters for `GET /seb-api/v1/users`."
);
impl UsersListOptions {
    pub fn with_include_deleted(self, include: bool) -> Self {
        self.with_param("includeDeleted", include.to_string())
    }
    pub fn with_user_name(self, name: impl Into<String>) -> Self {
        self.with_param("user.name", name)
    }
    pub fn with_user_email(self, email: impl Into<String>) -> Self {
        self.with_param("user.email", email)
    }
    pub fn with_user_status(self, status: impl Into<String>) -> Self {
        self.with_param("user.status", status)
    }
    pub fn with_group_id(self, group_id: impl Into<String>) -> Self {
        self.with_param("groupId", group_id)
    }
}

query_options_struct!(
    UserGroupsListOptions,
    "Query filters for `GET /seb-api/v1/user-groups`."
);
query_options_struct!(
    UserGroupMembersOptions,
    "Query filters for `GET /seb-api/v1/user-groups/{id}/members`."
);

query_options_struct!(
    DevicesListOptions,
    "Query filters for `GET /seb-api/v1/devices`."
);
impl DevicesListOptions {
    pub fn with_hostname(self, hostname: impl Into<String>) -> Self {
        self.with_param("device.hostname", hostname)
    }
    pub fn with_os_type(self, os_type: impl Into<String>) -> Self {
        self.with_param("device.os_type", os_type)
    }
    pub fn with_user_name(self, name: impl Into<String>) -> Self {
        self.with_param("user.name", name)
    }
}

query_options_struct!(
    DeviceGroupsListOptions,
    "Query filters for `GET /seb-api/v1/device-groups`."
);
impl DeviceGroupsListOptions {
    pub fn with_name(self, name: impl Into<String>) -> Self {
        self.with_param("deviceGroup.name", name)
    }
    pub fn with_platform(self, platform: impl Into<String>) -> Self {
        self.with_param("deviceGroup.platform", platform)
    }
}

query_options_struct!(
    ApplicationsListOptions,
    "Query filters for `GET /seb-api/v1/applications` and `/applications/type/{type}`."
);
impl ApplicationsListOptions {
    pub fn with_type(self, app_type: ApplicationType) -> Self {
        self.with_param("type", app_type.as_str())
    }
    pub fn with_name(self, name: impl Into<String>) -> Self {
        self.with_param("name", name)
    }
    pub fn with_url(self, url: impl Into<String>) -> Self {
        self.with_param("url", url)
    }
    pub fn with_tag_id(self, tag_id: impl Into<String>) -> Self {
        self.with_param("tagId", tag_id)
    }
    pub fn with_tag_name(self, tag_name: impl Into<String>) -> Self {
        self.with_param("tagName", tag_name)
    }
    pub fn with_include_catalog_attributes(self, include: bool) -> Self {
        self.with_param("includeCatalogAttributes", include.to_string())
    }
}

query_options_struct!(
    ApplicationGroupsListOptions,
    "Query filters for `GET /seb-api/v1/application-groups`."
);
impl ApplicationGroupsListOptions {
    pub fn with_name(self, name: impl Into<String>) -> Self {
        self.with_param("name", name)
    }
}

query_options_struct!(
    ApplicationTagsListOptions,
    "Query filters for `GET /seb-api/v1/applications/tags`."
);
impl ApplicationTagsListOptions {
    pub fn with_name(self, name: impl Into<String>) -> Self {
        self.with_param("name", name)
    }
}

query_options_struct!(
    PolicyOverviewOptions,
    "Query filters for `GET /seb-api/v1/policy/{access-and-data,customization,security,sign-in}`."
);
impl PolicyOverviewOptions {
    pub fn with_name(self, name: impl Into<String>) -> Self {
        self.with_param("name", name)
    }
    pub fn with_id(self, id: impl Into<String>) -> Self {
        self.with_param("id", id)
    }
    pub fn with_mode(self, mode: impl Into<String>) -> Self {
        self.with_param("mode", mode)
    }
    pub fn with_control(self, control: impl Into<String>) -> Self {
        self.with_param("control", control)
    }
    pub fn with_user(self, user_id: impl Into<String>) -> Self {
        self.with_param("user", user_id)
    }
    pub fn with_user_group(self, group_id: impl Into<String>) -> Self {
        self.with_param("userGroup", group_id)
    }
    pub fn with_device_group(self, group_id: impl Into<String>) -> Self {
        self.with_param("deviceGroup", group_id)
    }
    pub fn with_application(self, app_id: impl Into<String>) -> Self {
        self.with_param("application", app_id)
    }
    pub fn with_application_group(self, group_id: impl Into<String>) -> Self {
        self.with_param("applicationGroup", group_id)
    }
}

query_options_struct!(
    UserRequestsListOptions,
    "Query filters for `GET /seb-api/v1/user-requests`."
);
impl UserRequestsListOptions {
    pub fn with_status(self, status: impl Into<String>) -> Self {
        self.with_param("request.status", status)
    }
    pub fn with_request_type(self, req_type: impl Into<String>) -> Self {
        self.with_param("request.type", req_type)
    }
    pub fn with_user_id(self, user_id: impl Into<String>) -> Self {
        self.with_param("request.user_id", user_id)
    }
}

/// Required & optional query parameters for `GET /seb-api/v1/evidences/{recordings,screenshots}`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct EvidenceListOptions {
    pub user_id: String,
    pub start_time: String,
    pub end_time: String,
    pub limit: Option<u32>,
    pub cursor: Option<String>,
}
crate::redaction::redacted_debug!(EvidenceListOptions);

impl EvidenceListOptions {
    pub fn new(
        user_id: impl Into<String>,
        start_time: impl Into<String>,
        end_time: impl Into<String>,
    ) -> Self {
        Self {
            user_id: user_id.into(),
            start_time: start_time.into(),
            end_time: end_time.into(),
            limit: None,
            cursor: None,
        }
    }

    pub fn with_limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    pub fn with_cursor(mut self, cursor: impl Into<String>) -> Self {
        self.cursor = Some(cursor.into());
        self
    }

    #[cfg(feature = "prisma-browser")]
    pub(super) fn to_query(&self) -> Result<Vec<(String, String)>> {
        validate_nonblank(&self.user_id)?;
        validate_nonblank(&self.start_time)?;
        validate_nonblank(&self.end_time)?;
        let mut pairs = vec![
            ("userId".into(), self.user_id.clone()),
            ("startTime".into(), self.start_time.clone()),
            ("endTime".into(), self.end_time.clone()),
        ];
        if let Some(limit) = self.limit {
            pairs.push(("limit".into(), limit.to_string()));
        }
        if let Some(cursor) = &self.cursor {
            validate_nonblank(cursor)?;
            pairs.push(("cursor".into(), cursor.clone()));
        }
        Ok(pairs)
    }
}

query_options_struct!(
    PendingChangesOptions,
    "Query filters for `GET /seb-api/v1/configuration-management/draft/pending-changes`."
);
impl PendingChangesOptions {
    pub fn with_entity_type(self, entity_type: impl Into<String>) -> Self {
        self.with_param("entityTypes", entity_type)
    }
    pub fn with_last_updated_by(self, actor: impl Into<String>) -> Self {
        self.with_param("lastUpdatedBy", actor)
    }
}

/// Query options for `GET /seb-api/v1/configuration-management/export-to-terraform`.
#[derive(Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct TerraformExportOptions {
    pub resource_types: Vec<String>,
    pub include_baseline_rules: Option<bool>,
}
crate::redaction::redacted_debug!(TerraformExportOptions);

impl TerraformExportOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_resource_type(mut self, resource_type: impl Into<String>) -> Self {
        self.resource_types.push(resource_type.into());
        self
    }

    pub fn with_include_baseline_rules(mut self, include: bool) -> Self {
        self.include_baseline_rules = Some(include);
        self
    }

    #[cfg(feature = "prisma-browser")]
    pub(super) fn to_query(&self) -> Result<Vec<(String, String)>> {
        let mut pairs = Vec::new();
        for rt in &self.resource_types {
            validate_nonblank(rt)?;
            pairs.push(("resourceType".into(), rt.clone()));
        }
        if let Some(include) = self.include_baseline_rules {
            pairs.push(("includeBaselineRules".into(), include.to_string()));
        }
        Ok(pairs)
    }
}
