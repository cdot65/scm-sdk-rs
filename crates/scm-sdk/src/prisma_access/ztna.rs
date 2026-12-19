//! Prisma Access ZTNA Connector v2.0 (`/sse/connector/v2.0/api/*`).
//!
//! Backed by pinned `PaloAltoNetworks/pan.dev` (`fdd6556`)
//! `latest_ztna_connector-v1.1.yaml` (all 37 endpoints across tenant onboarding,
//! connector groups, connectors, scheduled upgrades, quiesce, diagnostics/pcaps,
//! connector images, applications, subnets, wildcards, and discovered applications).

use crate::data::{Extensions, JsonValue, Optional, Patch};
#[cfg(feature = "prisma-access-ztna")]
use crate::{Client, Error, ErrorKind, RawRequest, RequestOptions, Result};
#[cfg(feature = "prisma-access-ztna")]
use bytes::Bytes;
#[cfg(feature = "prisma-access-ztna")]
use http::Method;
use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::DeserializeOwned,
    ser::{Error as _, SerializeMap},
};
use serde_json::{Map, Value};

/// Typed contracts for Prisma Access ZTNA Connector v2.0.
pub mod models {
    pub use super::{
        ZtnaApplication, ZtnaApplicationCreate, ZtnaConnector, ZtnaConnectorCreate,
        ZtnaConnectorGroup, ZtnaConnectorGroupCreate, ZtnaConnectorQuiesce,
        ZtnaConnectorScheduledUpgrade, ZtnaDiagnosticFileList, ZtnaDiscoveredApplication,
        ZtnaFilterOptions, ZtnaGroupScheduledUpgrade, ZtnaLicenseInfo, ZtnaListOptions,
        ZtnaPacketCapture, ZtnaPacketCaptureCreate, ZtnaPage, ZtnaResource, ZtnaSubnet,
        ZtnaSubnetCreate, ZtnaTenantStatus, ZtnaWildcard, ZtnaWildcardCreate,
    };
}

fn take_optional<T: DeserializeOwned>(raw: &mut Map<String, Value>, key: &str) -> Optional<T> {
    let Some(value) = raw.remove(key) else {
        return Optional::Unset;
    };
    match crate::json_decode::from_value::<Optional<T>>(value.clone()) {
        Ok(parsed) => parsed,
        Err(_) => {
            raw.insert(key.into(), value);
            Optional::Unset
        }
    }
}

fn take_patch<T: DeserializeOwned>(raw: &mut Map<String, Value>, key: &str) -> Patch<T> {
    let Some(value) = raw.remove(key) else {
        return Patch::Unset;
    };
    match crate::json_decode::from_value::<Patch<T>>(value.clone()) {
        Ok(parsed) => parsed,
        Err(_) => {
            raw.insert(key.into(), value);
            Patch::Unset
        }
    }
}

fn remaining_extensions(raw: Map<String, Value>) -> Extensions<JsonValue> {
    raw.into_iter()
        .map(|(k, v)| (k, JsonValue::new(v)))
        .collect()
}

fn check_collisions<S: Serializer>(
    present: &[(&str, bool)],
    extensions: &Extensions<JsonValue>,
) -> std::result::Result<(), S::Error> {
    if present
        .iter()
        .any(|(key, is_set)| *is_set && extensions.get(key).is_some())
    {
        return Err(S::Error::custom(
            "extension collides with a known model field",
        ));
    }
    Ok(())
}

#[cfg(feature = "prisma-access-ztna")]
fn validate_nonblank(value: &str) -> Result<()> {
    if value.is_empty() || value.trim() != value || value.chars().any(char::is_control) {
        return Err(Error::new(ErrorKind::Validation));
    }
    Ok(())
}

#[cfg(feature = "prisma-access-ztna")]
fn validate_id(value: &str) -> Result<()> {
    let mut bytes = value.bytes();
    if !bytes
        .next()
        .is_some_and(|b| b.is_ascii_alphanumeric() || b == b'_')
        || !bytes.all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-'))
    {
        return Err(Error::new(ErrorKind::Validation));
    }
    crate::config::encode_segment(value).map(|_| ())
}

// ---------------------------------------------------------------------------
// Common query, pagination & lossless dynamic payload types
// ---------------------------------------------------------------------------

/// Pagination, sort, search, and filter options for ZTNA list endpoints.
#[derive(Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct ZtnaListOptions {
    pub offset: Option<u32>,
    pub limit: Option<u32>,
    pub sort: Option<String>,
    pub search: Option<String>,
    pub filters: Option<String>,
}
crate::redaction::redacted_debug!(ZtnaListOptions);

impl ZtnaListOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_offset(mut self, offset: u32) -> Self {
        self.offset = Some(offset);
        self
    }

    pub fn with_limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    pub fn with_sort(mut self, sort: impl Into<String>) -> Self {
        self.sort = Some(sort.into());
        self
    }

    pub fn with_search(mut self, search: impl Into<String>) -> Self {
        self.search = Some(search.into());
        self
    }

    pub fn with_filters(mut self, filters: impl Into<String>) -> Self {
        self.filters = Some(filters.into());
        self
    }

    #[cfg(feature = "prisma-access-ztna")]
    fn to_query(&self) -> Result<Vec<(String, String)>> {
        let mut pairs = Vec::new();
        if let Some(offset) = self.offset {
            pairs.push(("offset".into(), offset.to_string()));
        }
        if let Some(limit) = self.limit {
            pairs.push(("limit".into(), limit.to_string()));
        }
        if let Some(sort) = &self.sort {
            validate_nonblank(sort)?;
            pairs.push(("sort".into(), sort.clone()));
        }
        if let Some(search) = &self.search {
            validate_nonblank(search)?;
            pairs.push(("search".into(), search.clone()));
        }
        if let Some(filters) = &self.filters {
            validate_nonblank(filters)?;
            pairs.push(("filters".into(), filters.clone()));
        }
        Ok(pairs)
    }
}

/// Query options for ZTNA `/filters` endpoints.
#[derive(Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct ZtnaFilterOptions {
    pub field: Option<String>,
    pub search: Option<String>,
}
crate::redaction::redacted_debug!(ZtnaFilterOptions);

impl ZtnaFilterOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_field(mut self, field: impl Into<String>) -> Self {
        self.field = Some(field.into());
        self
    }

    pub fn with_search(mut self, search: impl Into<String>) -> Self {
        self.search = Some(search.into());
        self
    }

    #[cfg(feature = "prisma-access-ztna")]
    fn to_query(&self) -> Result<Vec<(String, String)>> {
        let mut pairs = Vec::new();
        if let Some(field) = &self.field {
            validate_nonblank(field)?;
            pairs.push(("field".into(), field.clone()));
        }
        if let Some(search) = &self.search {
            validate_nonblank(search)?;
            pairs.push(("search".into(), search.clone()));
        }
        Ok(pairs)
    }
}

/// Paginated ZTNA collection response (`{data, total, limit, offset}`).
#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct ZtnaPage<T> {
    #[serde(default)]
    pub data: Vec<T>,
    #[serde(default)]
    pub total: Optional<i64>,
    #[serde(default)]
    pub limit: Optional<i64>,
    #[serde(default)]
    pub offset: Optional<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}

impl<T> std::fmt::Debug for ZtnaPage<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ZtnaPage")
            .field("len", &self.data.len())
            .finish_non_exhaustive()
    }
}

/// Redacted lossless JSON payload for dynamic ZTNA status, image, and action responses.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct ZtnaResource {
    pub body: JsonValue,
}
crate::redaction::redacted_debug!(ZtnaResource);

impl ZtnaResource {
    pub fn as_value(&self) -> &Value {
        self.body.as_value()
    }
}

impl<'de> Deserialize<'de> for ZtnaResource {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        Ok(Self {
            body: JsonValue::new(Value::deserialize(deserializer)?),
        })
    }
}

impl Serialize for ZtnaResource {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        self.body.serialize(serializer)
    }
}

// ---------------------------------------------------------------------------
// Core ZTNA resource models (all redacted in Debug; lossless extensions)
// ---------------------------------------------------------------------------

/// Response from `GET /sse/connector/v2.0/api/license`.
#[derive(Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct ZtnaLicenseInfo {
    pub license_name: Patch<String>,
    pub max_applications: Patch<i64>,
    pub max_connectors: Patch<i64>,
    pub applications: Patch<i64>,
    pub connectors: Patch<i64>,
    pub expiry: Patch<String>,
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(ZtnaLicenseInfo);

impl<'de> Deserialize<'de> for ZtnaLicenseInfo {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let mut raw = Map::<String, Value>::deserialize(deserializer)?;
        let license_name = take_patch(&mut raw, "license_name");
        let max_applications = take_patch(&mut raw, "max_applications");
        let max_connectors = take_patch(&mut raw, "max_connectors");
        let applications = take_patch(&mut raw, "applications");
        let connectors = take_patch(&mut raw, "connectors");
        let expiry = take_patch(&mut raw, "expiry");
        Ok(Self {
            license_name,
            max_applications,
            max_connectors,
            applications,
            connectors,
            expiry,
            extensions: remaining_extensions(raw),
        })
    }
}

impl Serialize for ZtnaLicenseInfo {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        check_collisions::<S>(
            &[
                ("license_name", !self.license_name.is_unset()),
                ("max_applications", !self.max_applications.is_unset()),
                ("max_connectors", !self.max_connectors.is_unset()),
                ("applications", !self.applications.is_unset()),
                ("connectors", !self.connectors.is_unset()),
                ("expiry", !self.expiry.is_unset()),
            ],
            &self.extensions,
        )?;
        let mut map = serializer.serialize_map(None)?;
        if !self.license_name.is_unset() {
            map.serialize_entry("license_name", &self.license_name)?;
        }
        if !self.max_applications.is_unset() {
            map.serialize_entry("max_applications", &self.max_applications)?;
        }
        if !self.max_connectors.is_unset() {
            map.serialize_entry("max_connectors", &self.max_connectors)?;
        }
        if !self.applications.is_unset() {
            map.serialize_entry("applications", &self.applications)?;
        }
        if !self.connectors.is_unset() {
            map.serialize_entry("connectors", &self.connectors)?;
        }
        if !self.expiry.is_unset() {
            map.serialize_entry("expiry", &self.expiry)?;
        }
        for (k, v) in self.extensions.iter() {
            map.serialize_entry(k, v)?;
        }
        map.end()
    }
}

/// Response from `GET /sse/connector/v2.0/api/tenant:status`.
#[derive(Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct ZtnaTenantStatus {
    pub status: Optional<String>,
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(ZtnaTenantStatus);

impl<'de> Deserialize<'de> for ZtnaTenantStatus {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let mut raw = Map::<String, Value>::deserialize(deserializer)?;
        let status = take_optional(&mut raw, "status");
        Ok(Self {
            status,
            extensions: remaining_extensions(raw),
        })
    }
}

impl Serialize for ZtnaTenantStatus {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        check_collisions::<S>(&[("status", !self.status.is_unset())], &self.extensions)?;
        let mut map = serializer.serialize_map(None)?;
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        for (k, v) in self.extensions.iter() {
            map.serialize_entry(k, v)?;
        }
        map.end()
    }
}

/// ZTNA Connector Group (`connector_group-existing`).
///
/// Embedded `status` (which may contain `token_secret`) is preserved in
/// `extensions` and fully redacted in `Debug`.
#[derive(Clone, Default, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct ZtnaConnectorGroup {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub oid: Optional<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub name: Patch<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub description: Patch<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub is_autoscale: Patch<bool>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub preserve_user_id: Patch<bool>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub is_ngfw: Patch<bool>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub pba_project_name: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(ZtnaConnectorGroup);

/// Request body for `POST /sse/connector/v2.0/api/connector-groups`.
#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct ZtnaConnectorGroupCreate {
    pub name: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub is_autoscale: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub preserve_user_id: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub is_ngfw: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub pba_project_name: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(ZtnaConnectorGroupCreate);

impl ZtnaConnectorGroupCreate {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: Optional::Unset,
            is_autoscale: Optional::Unset,
            preserve_user_id: Optional::Unset,
            is_ngfw: Optional::Unset,
            pba_project_name: Optional::Unset,
            extensions: Extensions::new(),
        }
    }

    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Optional::Value(description.into());
        self
    }
}

/// Connector group scheduled upgrade specification.
#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct ZtnaGroupScheduledUpgrade {
    pub image_id: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub scheduled_download: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub scheduled_upgrade: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub rolling_upgrade: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub drain_timeout: Optional<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(ZtnaGroupScheduledUpgrade);

impl ZtnaGroupScheduledUpgrade {
    pub fn new(image_id: impl Into<String>) -> Self {
        Self {
            image_id: image_id.into(),
            scheduled_download: Optional::Unset,
            scheduled_upgrade: Optional::Unset,
            rolling_upgrade: Optional::Unset,
            drain_timeout: Optional::Unset,
            extensions: Extensions::new(),
        }
    }

    pub fn with_rolling_upgrade(mut self, enabled: bool) -> Self {
        self.rolling_upgrade = Optional::Value(enabled);
        self
    }
}

/// ZTNA Connector (`connector-existing`).
#[derive(Clone, Default, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct ZtnaConnector {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub oid: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub description: Patch<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub group: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(ZtnaConnector);

/// Request body for `POST /sse/connector/v2.0/api/connectors`.
#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct ZtnaConnectorCreate {
    pub name: String,
    pub group: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub description: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(ZtnaConnectorCreate);

impl ZtnaConnectorCreate {
    pub fn new(name: impl Into<String>, group: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            group: group.into(),
            description: Optional::Unset,
            extensions: Extensions::new(),
        }
    }

    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Optional::Value(description.into());
        self
    }
}

/// Connector quiesce state (`GET`/`PUT /connectors/{oid}/quiesce`).
#[derive(Clone, Default, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct ZtnaConnectorQuiesce {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub mode: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(ZtnaConnectorQuiesce);

impl ZtnaConnectorQuiesce {
    pub fn new(mode: impl Into<String>) -> Self {
        Self {
            mode: Optional::Value(mode.into()),
            extensions: Extensions::new(),
        }
    }
}

/// Connector scheduled upgrade specification.
#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct ZtnaConnectorScheduledUpgrade {
    pub image_id: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub scheduled_download: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub scheduled_upgrade: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(ZtnaConnectorScheduledUpgrade);

impl ZtnaConnectorScheduledUpgrade {
    pub fn new(image_id: impl Into<String>) -> Self {
        Self {
            image_id: image_id.into(),
            scheduled_download: Optional::Unset,
            scheduled_upgrade: Optional::Unset,
            extensions: Extensions::new(),
        }
    }
}

/// Request body for `POST /sse/connector/v2.0/api/connectors/{oid}/pcaps`.
#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct ZtnaPacketCaptureCreate {
    pub interface: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub host: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub port: Optional<u16>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub protocol: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(ZtnaPacketCaptureCreate);

impl ZtnaPacketCaptureCreate {
    pub fn new(interface: impl Into<String>) -> Self {
        Self {
            interface: interface.into(),
            host: Optional::Unset,
            port: Optional::Unset,
            protocol: Optional::Unset,
            extensions: Extensions::new(),
        }
    }
}

/// Packet capture response (`POST /pcaps`, `POST /pcaps/{id}:stop`).
#[derive(Clone, Default, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct ZtnaPacketCapture {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub status: Patch<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub message: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(ZtnaPacketCapture);

/// List of diagnostic files (pcaps or tech-support bundles).
#[derive(Clone, Default, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct ZtnaDiagnosticFileList {
    #[serde(default)]
    pub data: Vec<JsonValue>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(ZtnaDiagnosticFileList);

/// ZTNA Application / FQDN Rule (`fqdn_rule-existing`).
#[derive(Clone, Default, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct ZtnaApplication {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub oid: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub description: Patch<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub group: Optional<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub spec: Patch<JsonValue>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub app_enabled: Patch<bool>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub icmp_allowed: Patch<bool>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub use_dc_ip: Patch<bool>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub anycast_ip: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(ZtnaApplication);

/// Request body for `POST /sse/connector/v2.0/api/applications`.
#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct ZtnaApplicationCreate {
    pub name: String,
    pub group: String,
    pub spec: JsonValue,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub app_enabled: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub icmp_allowed: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub use_dc_ip: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(ZtnaApplicationCreate);

impl ZtnaApplicationCreate {
    pub fn new(name: impl Into<String>, group: impl Into<String>, spec: JsonValue) -> Self {
        Self {
            name: name.into(),
            group: group.into(),
            spec,
            description: Optional::Unset,
            app_enabled: Optional::Unset,
            icmp_allowed: Optional::Unset,
            use_dc_ip: Optional::Unset,
            extensions: Extensions::new(),
        }
    }
}

/// ZTNA Subnet Rule (`subnet_rule-existing`).
#[derive(Clone, Default, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct ZtnaSubnet {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub oid: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub description: Patch<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub group: Optional<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub ip_subnets: Patch<Vec<String>>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub app_enabled: Patch<bool>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub icmp_allowed: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(ZtnaSubnet);

/// Request body for `POST /sse/connector/v2.0/api/subnets`.
#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct ZtnaSubnetCreate {
    pub name: String,
    pub group: String,
    pub ip_subnets: Vec<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub app_enabled: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub icmp_allowed: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(ZtnaSubnetCreate);

impl ZtnaSubnetCreate {
    pub fn new(name: impl Into<String>, group: impl Into<String>, ip_subnets: Vec<String>) -> Self {
        Self {
            name: name.into(),
            group: group.into(),
            ip_subnets,
            description: Optional::Unset,
            app_enabled: Optional::Unset,
            icmp_allowed: Optional::Unset,
            extensions: Extensions::new(),
        }
    }
}

/// ZTNA Wildcard Rule (`wildcard-existing`).
#[derive(Clone, Default, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct ZtnaWildcard {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub id: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub description: Patch<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub group: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub fqdn: Optional<String>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub app_enabled: Patch<bool>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub icmp_allowed: Patch<bool>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub enable_policy: Patch<bool>,
    #[serde(default, skip_serializing_if = "Patch::is_unset")]
    pub use_dc_ip: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(ZtnaWildcard);

/// Request body for `POST /sse/connector/v2.0/api/wildcards`.
#[derive(Clone, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct ZtnaWildcardCreate {
    pub name: String,
    pub group: String,
    pub fqdn: String,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub description: Optional<String>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub app_enabled: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub icmp_allowed: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub enable_policy: Optional<bool>,
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub use_dc_ip: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(ZtnaWildcardCreate);

impl ZtnaWildcardCreate {
    pub fn new(name: impl Into<String>, group: impl Into<String>, fqdn: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            group: group.into(),
            fqdn: fqdn.into(),
            description: Optional::Unset,
            app_enabled: Optional::Unset,
            icmp_allowed: Optional::Unset,
            enable_policy: Optional::Unset,
            use_dc_ip: Optional::Unset,
            extensions: Extensions::new(),
        }
    }
}

/// Discovered ZTNA application entry (`discovered_application.list`).
#[derive(Clone, Default, PartialEq, Deserialize, Serialize)]
#[non_exhaustive]
pub struct ZtnaDiscoveredApplication {
    #[serde(default, skip_serializing_if = "Optional::is_unset")]
    pub name: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
crate::redaction::redacted_debug!(ZtnaDiscoveredApplication);

// ---------------------------------------------------------------------------
// ZTNA Clients (all 37 endpoints)
// ---------------------------------------------------------------------------

#[cfg(feature = "prisma-access-ztna")]
#[derive(Clone)]
struct ZtnaInner {
    client: Client,
    region: Option<String>,
}

#[cfg(feature = "prisma-access-ztna")]
impl ZtnaInner {
    fn attach_region(&self, request: RawRequest) -> Result<RawRequest> {
        if let Some(region) = &self.region {
            request.header("x-panw-region", region)
        } else {
            Ok(request)
        }
    }
}

/// Prisma Access ZTNA Connector v2.0 facade (`/sse/connector/v2.0/api`).
#[cfg(feature = "prisma-access-ztna")]
#[derive(Clone)]
pub struct ZtnaClient {
    inner: ZtnaInner,
}

#[cfg(feature = "prisma-access-ztna")]
impl std::fmt::Debug for ZtnaClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ZtnaClient")
            .field("endpoint", self.inner.client.endpoint())
            .field("has_region", &self.inner.region.is_some())
            .finish_non_exhaustive()
    }
}

#[cfg(feature = "prisma-access-ztna")]
impl ZtnaClient {
    pub fn new(client: Client) -> Result<Self> {
        client.require_auth(crate::engine::AuthKind::Strata)?;
        Ok(Self {
            inner: ZtnaInner {
                client,
                region: None,
            },
        })
    }

    pub(super) fn from_validated(client: Client, region: Option<String>) -> Self {
        Self {
            inner: ZtnaInner { client, region },
        }
    }

    pub fn with_region(mut self, region: impl Into<String>) -> Result<Self> {
        let region = region.into();
        crate::scm_config::validate_region(&region)?;
        self.inner.region = Some(region);
        Ok(self)
    }

    pub fn client(&self) -> &Client {
        &self.inner.client
    }

    pub fn tenant(&self) -> ZtnaTenantClient {
        ZtnaTenantClient {
            inner: self.inner.clone(),
        }
    }

    pub fn connector_groups(&self) -> ZtnaConnectorGroupsClient {
        ZtnaConnectorGroupsClient {
            inner: self.inner.clone(),
        }
    }

    pub fn connectors(&self) -> ZtnaConnectorsClient {
        ZtnaConnectorsClient {
            inner: self.inner.clone(),
        }
    }

    pub fn connector_images(&self) -> ZtnaConnectorImagesClient {
        ZtnaConnectorImagesClient {
            inner: self.inner.clone(),
        }
    }

    pub fn applications(&self) -> ZtnaApplicationsClient {
        ZtnaApplicationsClient {
            inner: self.inner.clone(),
        }
    }

    pub fn subnets(&self) -> ZtnaSubnetsClient {
        ZtnaSubnetsClient {
            inner: self.inner.clone(),
        }
    }

    pub fn wildcards(&self) -> ZtnaWildcardsClient {
        ZtnaWildcardsClient {
            inner: self.inner.clone(),
        }
    }

    pub fn discovered_applications(&self) -> ZtnaDiscoveredApplicationsClient {
        ZtnaDiscoveredApplicationsClient {
            inner: self.inner.clone(),
        }
    }
}

/// ZTNA tenant license, status, onboarding, and offboarding operations.
#[cfg(feature = "prisma-access-ztna")]
#[derive(Clone)]
pub struct ZtnaTenantClient {
    inner: ZtnaInner,
}
#[cfg(feature = "prisma-access-ztna")]
crate::redaction::redacted_debug!(ZtnaTenantClient);

#[cfg(feature = "prisma-access-ztna")]
impl ZtnaTenantClient {
    pub async fn license(&self, options: Option<&RequestOptions>) -> Result<ZtnaLicenseInfo> {
        let req = self.inner.attach_region(
            RawRequest::read("/sse/connector/v2.0/api/license").named("prisma_access.ztna.license"),
        )?;
        self.inner.client.send_json(req, options).await
    }

    pub async fn status(&self, options: Option<&RequestOptions>) -> Result<ZtnaTenantStatus> {
        let req = self.inner.attach_region(
            RawRequest::read("/sse/connector/v2.0/api/tenant:status")
                .named("prisma_access.ztna.tenant.status"),
        )?;
        self.inner.client.send_json(req, options).await
    }

    /// Non-replayable onboarding trigger (`POST /sse/connector/v2.0/api/tenant:start-onboarding`).
    pub async fn start_onboarding(&self, options: Option<&RequestOptions>) -> Result<()> {
        let req = self.inner.attach_region(
            RawRequest::new(
                Method::POST,
                "/sse/connector/v2.0/api/tenant:start-onboarding",
            )
            .named("prisma_access.ztna.tenant.start_onboarding"),
        )?;
        self.inner.client.send_empty(req, options).await
    }

    /// Non-replayable offboarding trigger (`POST /sse/connector/v2.0/api/tenant:start-offboarding`).
    pub async fn start_offboarding(
        &self,
        options: Option<&RequestOptions>,
    ) -> Result<ZtnaResource> {
        let req = self.inner.attach_region(
            RawRequest::new(
                Method::POST,
                "/sse/connector/v2.0/api/tenant:start-offboarding",
            )
            .named("prisma_access.ztna.tenant.start_offboarding"),
        )?;
        self.inner.client.send_json(req, options).await
    }
}

/// ZTNA connector groups client (`/sse/connector/v2.0/api/connector-groups`).
#[cfg(feature = "prisma-access-ztna")]
#[derive(Clone)]
pub struct ZtnaConnectorGroupsClient {
    inner: ZtnaInner,
}
#[cfg(feature = "prisma-access-ztna")]
crate::redaction::redacted_debug!(ZtnaConnectorGroupsClient);

#[cfg(feature = "prisma-access-ztna")]
impl ZtnaConnectorGroupsClient {
    const BASE: &'static str = "/sse/connector/v2.0/api/connector-groups";

    pub async fn list(
        &self,
        query: &ZtnaListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<ZtnaPage<ZtnaConnectorGroup>> {
        let params = query.to_query()?;
        let mut req = self
            .inner
            .attach_region(RawRequest::read(Self::BASE).named("prisma_access.ztna.groups.list"))?;
        if !params.is_empty() {
            req = req.query(params);
        }
        self.inner.client.send_json(req, options).await
    }

    pub async fn create(
        &self,
        body: &ZtnaConnectorGroupCreate,
        options: Option<&RequestOptions>,
    ) -> Result<()> {
        validate_nonblank(&body.name)?;
        let req = self
            .inner
            .attach_region(
                RawRequest::new(Method::POST, Self::BASE).named("prisma_access.ztna.groups.create"),
            )?
            .json(body, self.inner.client.limits().max_request_bytes)?;
        self.inner.client.send_empty(req, options).await
    }

    pub async fn get(
        &self,
        oid: &str,
        options: Option<&RequestOptions>,
    ) -> Result<ZtnaConnectorGroup> {
        validate_id(oid)?;
        let req = self.inner.attach_region(
            RawRequest::read(Self::BASE)
                .segment(oid)?
                .named("prisma_access.ztna.groups.get"),
        )?;
        self.inner.client.send_json(req, options).await
    }

    pub async fn update(
        &self,
        oid: &str,
        body: &ZtnaConnectorGroup,
        options: Option<&RequestOptions>,
    ) -> Result<()> {
        validate_id(oid)?;
        let req = self
            .inner
            .attach_region(
                RawRequest::new(Method::PUT, Self::BASE)
                    .segment(oid)?
                    .named("prisma_access.ztna.groups.update"),
            )?
            .json(body, self.inner.client.limits().max_request_bytes)?;
        self.inner.client.send_empty(req, options).await
    }

    pub async fn delete(&self, oid: &str, options: Option<&RequestOptions>) -> Result<()> {
        validate_id(oid)?;
        let req = self.inner.attach_region(
            RawRequest::new(Method::DELETE, Self::BASE)
                .segment(oid)?
                .named("prisma_access.ztna.groups.delete"),
        )?;
        self.inner.client.send_empty(req, options).await
    }

    pub async fn filters(
        &self,
        query: &ZtnaFilterOptions,
        options: Option<&RequestOptions>,
    ) -> Result<Vec<JsonValue>> {
        let params = query.to_query()?;
        let mut req = self.inner.attach_region(
            RawRequest::read(Self::BASE)
                .segment("filters")?
                .named("prisma_access.ztna.groups.filters"),
        )?;
        if !params.is_empty() {
            req = req.query(params);
        }
        self.inner.client.send_json(req, options).await
    }

    async fn list_child(
        &self,
        oid: &str,
        child: &'static str,
        name: &'static str,
        query: &ZtnaListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<ZtnaResource> {
        validate_id(oid)?;
        let params = query.to_query()?;
        let mut req = self.inner.attach_region(
            RawRequest::read(Self::BASE)
                .segment(oid)?
                .segment(child)?
                .named(name),
        )?;
        if !params.is_empty() {
            req = req.query(params);
        }
        self.inner.client.send_json(req, options).await
    }

    pub async fn list_connectors(
        &self,
        oid: &str,
        query: &ZtnaListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<ZtnaResource> {
        self.list_child(
            oid,
            "connectors",
            "prisma_access.ztna.groups.connectors",
            query,
            options,
        )
        .await
    }

    pub async fn list_applications(
        &self,
        oid: &str,
        query: &ZtnaListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<ZtnaResource> {
        self.list_child(
            oid,
            "applications",
            "prisma_access.ztna.groups.applications",
            query,
            options,
        )
        .await
    }

    pub async fn list_subnets(
        &self,
        oid: &str,
        query: &ZtnaListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<ZtnaResource> {
        self.list_child(
            oid,
            "subnets",
            "prisma_access.ztna.groups.subnets",
            query,
            options,
        )
        .await
    }

    pub async fn list_wildcards(
        &self,
        oid: &str,
        query: &ZtnaListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<ZtnaResource> {
        self.list_child(
            oid,
            "wildcards",
            "prisma_access.ztna.groups.wildcards",
            query,
            options,
        )
        .await
    }

    pub async fn create_scheduled_upgrade(
        &self,
        oid: &str,
        body: &ZtnaGroupScheduledUpgrade,
        options: Option<&RequestOptions>,
    ) -> Result<()> {
        validate_id(oid)?;
        validate_nonblank(&body.image_id)?;
        let req = RawRequest::new(Method::POST, Self::BASE)
            .segment(oid)?
            .segment("scheduled-upgrade")?
            .named("prisma_access.ztna.groups.upgrade.create")
            .json(body, self.inner.client.limits().max_request_bytes)?;
        self.inner.client.send_empty(req, options).await
    }

    pub async fn get_scheduled_upgrade(
        &self,
        oid: &str,
        options: Option<&RequestOptions>,
    ) -> Result<ZtnaGroupScheduledUpgrade> {
        validate_id(oid)?;
        let req = RawRequest::read(Self::BASE)
            .segment(oid)?
            .segment("scheduled-upgrade")?
            .named("prisma_access.ztna.groups.upgrade.get");
        self.inner.client.send_json(req, options).await
    }

    pub async fn update_scheduled_upgrade(
        &self,
        oid: &str,
        body: &ZtnaGroupScheduledUpgrade,
        options: Option<&RequestOptions>,
    ) -> Result<()> {
        validate_id(oid)?;
        validate_nonblank(&body.image_id)?;
        let req = RawRequest::new(Method::PUT, Self::BASE)
            .segment(oid)?
            .segment("scheduled-upgrade")?
            .named("prisma_access.ztna.groups.upgrade.update")
            .json(body, self.inner.client.limits().max_request_bytes)?;
        self.inner.client.send_empty(req, options).await
    }

    pub async fn delete_scheduled_upgrade(
        &self,
        oid: &str,
        options: Option<&RequestOptions>,
    ) -> Result<()> {
        validate_id(oid)?;
        let req = RawRequest::new(Method::DELETE, Self::BASE)
            .segment(oid)?
            .segment("scheduled-upgrade")?
            .named("prisma_access.ztna.groups.upgrade.delete");
        self.inner.client.send_empty(req, options).await
    }

    pub async fn scheduled_upgrade_status(
        &self,
        oid: &str,
        options: Option<&RequestOptions>,
    ) -> Result<ZtnaResource> {
        validate_id(oid)?;
        let req = self.inner.attach_region(
            RawRequest::read(Self::BASE)
                .segment(oid)?
                .segment("scheduled-upgrade-status")?
                .named("prisma_access.ztna.groups.upgrade.status"),
        )?;
        self.inner.client.send_json(req, options).await
    }
}

/// ZTNA connectors client (`/sse/connector/v2.0/api/connectors`).
#[cfg(feature = "prisma-access-ztna")]
#[derive(Clone)]
pub struct ZtnaConnectorsClient {
    inner: ZtnaInner,
}
#[cfg(feature = "prisma-access-ztna")]
crate::redaction::redacted_debug!(ZtnaConnectorsClient);

#[cfg(feature = "prisma-access-ztna")]
impl ZtnaConnectorsClient {
    const BASE: &'static str = "/sse/connector/v2.0/api/connectors";

    pub async fn list(
        &self,
        query: &ZtnaListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<ZtnaPage<ZtnaConnector>> {
        let params = query.to_query()?;
        let mut req = self.inner.attach_region(
            RawRequest::read(Self::BASE).named("prisma_access.ztna.connectors.list"),
        )?;
        if !params.is_empty() {
            req = req.query(params);
        }
        self.inner.client.send_json(req, options).await
    }

    pub async fn create(
        &self,
        body: &ZtnaConnectorCreate,
        options: Option<&RequestOptions>,
    ) -> Result<()> {
        validate_nonblank(&body.name)?;
        validate_nonblank(&body.group)?;
        let req = self
            .inner
            .attach_region(
                RawRequest::new(Method::POST, Self::BASE)
                    .named("prisma_access.ztna.connectors.create"),
            )?
            .json(body, self.inner.client.limits().max_request_bytes)?;
        self.inner.client.send_empty(req, options).await
    }

    pub async fn get(&self, oid: &str, options: Option<&RequestOptions>) -> Result<ZtnaConnector> {
        validate_id(oid)?;
        let req = self.inner.attach_region(
            RawRequest::read(Self::BASE)
                .segment(oid)?
                .named("prisma_access.ztna.connectors.get"),
        )?;
        self.inner.client.send_json(req, options).await
    }

    pub async fn update(
        &self,
        oid: &str,
        body: &ZtnaConnector,
        options: Option<&RequestOptions>,
    ) -> Result<()> {
        validate_id(oid)?;
        let req = self
            .inner
            .attach_region(
                RawRequest::new(Method::PUT, Self::BASE)
                    .segment(oid)?
                    .named("prisma_access.ztna.connectors.update"),
            )?
            .json(body, self.inner.client.limits().max_request_bytes)?;
        self.inner.client.send_empty(req, options).await
    }

    pub async fn delete(&self, oid: &str, options: Option<&RequestOptions>) -> Result<()> {
        validate_id(oid)?;
        let req = self.inner.attach_region(
            RawRequest::new(Method::DELETE, Self::BASE)
                .segment(oid)?
                .named("prisma_access.ztna.connectors.delete"),
        )?;
        self.inner.client.send_empty(req, options).await
    }

    pub async fn filters(
        &self,
        query: &ZtnaFilterOptions,
        options: Option<&RequestOptions>,
    ) -> Result<Vec<JsonValue>> {
        let params = query.to_query()?;
        let mut req = self.inner.attach_region(
            RawRequest::read(Self::BASE)
                .segment("filters")?
                .named("prisma_access.ztna.connectors.filters"),
        )?;
        if !params.is_empty() {
            req = req.query(params);
        }
        self.inner.client.send_json(req, options).await
    }

    pub async fn get_quiesce(
        &self,
        oid: &str,
        options: Option<&RequestOptions>,
    ) -> Result<ZtnaConnectorQuiesce> {
        validate_id(oid)?;
        let req = self.inner.attach_region(
            RawRequest::read(Self::BASE)
                .segment(oid)?
                .segment("quiesce")?
                .named("prisma_access.ztna.connectors.quiesce.get"),
        )?;
        self.inner.client.send_json(req, options).await
    }

    pub async fn set_quiesce(
        &self,
        oid: &str,
        body: &ZtnaConnectorQuiesce,
        options: Option<&RequestOptions>,
    ) -> Result<()> {
        validate_id(oid)?;
        let req = self
            .inner
            .attach_region(
                RawRequest::new(Method::PUT, Self::BASE)
                    .segment(oid)?
                    .segment("quiesce")?
                    .named("prisma_access.ztna.connectors.quiesce.set"),
            )?
            .json(body, self.inner.client.limits().max_request_bytes)?;
        self.inner.client.send_empty(req, options).await
    }

    pub async fn create_scheduled_upgrade(
        &self,
        oid: &str,
        body: &ZtnaConnectorScheduledUpgrade,
        options: Option<&RequestOptions>,
    ) -> Result<()> {
        validate_id(oid)?;
        validate_nonblank(&body.image_id)?;
        let req = RawRequest::new(Method::POST, Self::BASE)
            .segment(oid)?
            .segment("scheduled-upgrade")?
            .named("prisma_access.ztna.connectors.upgrade.create")
            .json(body, self.inner.client.limits().max_request_bytes)?;
        self.inner.client.send_empty(req, options).await
    }

    pub async fn get_scheduled_upgrade(
        &self,
        oid: &str,
        options: Option<&RequestOptions>,
    ) -> Result<ZtnaConnectorScheduledUpgrade> {
        validate_id(oid)?;
        let req = RawRequest::read(Self::BASE)
            .segment(oid)?
            .segment("scheduled-upgrade")?
            .named("prisma_access.ztna.connectors.upgrade.get");
        self.inner.client.send_json(req, options).await
    }

    pub async fn update_scheduled_upgrade(
        &self,
        oid: &str,
        body: &ZtnaConnectorScheduledUpgrade,
        options: Option<&RequestOptions>,
    ) -> Result<()> {
        validate_id(oid)?;
        validate_nonblank(&body.image_id)?;
        let req = RawRequest::new(Method::PUT, Self::BASE)
            .segment(oid)?
            .segment("scheduled-upgrade")?
            .named("prisma_access.ztna.connectors.upgrade.update")
            .json(body, self.inner.client.limits().max_request_bytes)?;
        self.inner.client.send_empty(req, options).await
    }

    pub async fn delete_scheduled_upgrade(
        &self,
        oid: &str,
        options: Option<&RequestOptions>,
    ) -> Result<()> {
        validate_id(oid)?;
        let req = RawRequest::new(Method::DELETE, Self::BASE)
            .segment(oid)?
            .segment("scheduled-upgrade")?
            .named("prisma_access.ztna.connectors.upgrade.delete");
        self.inner.client.send_empty(req, options).await
    }

    pub async fn scheduled_upgrade_status(
        &self,
        oid: &str,
        options: Option<&RequestOptions>,
    ) -> Result<ZtnaResource> {
        validate_id(oid)?;
        let req = self.inner.attach_region(
            RawRequest::read(Self::BASE)
                .segment(oid)?
                .segment("scheduled-upgrade-status")?
                .named("prisma_access.ztna.connectors.upgrade.status"),
        )?;
        self.inner.client.send_json(req, options).await
    }

    pub async fn list_pcaps(
        &self,
        oid: &str,
        options: Option<&RequestOptions>,
    ) -> Result<ZtnaDiagnosticFileList> {
        validate_id(oid)?;
        let req = RawRequest::read(Self::BASE)
            .segment(oid)?
            .segment("pcaps")?
            .named("prisma_access.ztna.connectors.pcaps.list");
        self.inner.client.send_json(req, options).await
    }

    pub async fn create_pcap(
        &self,
        oid: &str,
        body: &ZtnaPacketCaptureCreate,
        options: Option<&RequestOptions>,
    ) -> Result<ZtnaPacketCapture> {
        validate_id(oid)?;
        validate_nonblank(&body.interface)?;
        let req = RawRequest::new(Method::POST, Self::BASE)
            .segment(oid)?
            .segment("pcaps")?
            .named("prisma_access.ztna.connectors.pcaps.create")
            .json(body, self.inner.client.limits().max_request_bytes)?;
        self.inner.client.send_json(req, options).await
    }

    pub async fn stop_pcap(
        &self,
        oid: &str,
        id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<ZtnaPacketCapture> {
        validate_id(oid)?;
        validate_id(id)?;
        let path = format!("{}/{oid}/pcaps/{id}:stop", Self::BASE);
        let req =
            RawRequest::new(Method::POST, path).named("prisma_access.ztna.connectors.pcaps.stop");
        self.inner.client.send_json(req, options).await
    }

    /// Bounded packet capture download (`GET /connectors/{oid}/pcaps/{id}:download`).
    pub async fn download_pcap(
        &self,
        oid: &str,
        id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<Bytes> {
        validate_id(oid)?;
        validate_id(id)?;
        let path = format!("{}/{oid}/pcaps/{id}:download", Self::BASE);
        let req = RawRequest::read(path).named("prisma_access.ztna.connectors.pcaps.download");
        self.inner.client.send_bytes(req, options).await
    }

    pub async fn list_tech_support_files(
        &self,
        oid: &str,
        options: Option<&RequestOptions>,
    ) -> Result<ZtnaDiagnosticFileList> {
        validate_id(oid)?;
        let req = RawRequest::read(Self::BASE)
            .segment(oid)?
            .segment("tech-support-files")?
            .named("prisma_access.ztna.connectors.tsf.list");
        self.inner.client.send_json(req, options).await
    }

    pub async fn create_tech_support_file(
        &self,
        oid: &str,
        options: Option<&RequestOptions>,
    ) -> Result<()> {
        validate_id(oid)?;
        let req = RawRequest::new(Method::POST, Self::BASE)
            .segment(oid)?
            .segment("tech-support-files")?
            .named("prisma_access.ztna.connectors.tsf.create");
        self.inner.client.send_empty(req, options).await
    }

    pub async fn stop_tech_support_file(
        &self,
        oid: &str,
        id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<()> {
        validate_id(oid)?;
        validate_id(id)?;
        let path = format!("{}/{oid}/tech-support-files/{id}:stop", Self::BASE);
        let req =
            RawRequest::new(Method::POST, path).named("prisma_access.ztna.connectors.tsf.stop");
        self.inner.client.send_empty(req, options).await
    }

    /// Bounded tech-support bundle download (`GET /connectors/{oid}/tech-support-files/{id}:download`).
    pub async fn download_tech_support_file(
        &self,
        oid: &str,
        id: &str,
        options: Option<&RequestOptions>,
    ) -> Result<Bytes> {
        validate_id(oid)?;
        validate_id(id)?;
        let path = format!("{}/{oid}/tech-support-files/{id}:download", Self::BASE);
        let req = RawRequest::read(path).named("prisma_access.ztna.connectors.tsf.download");
        self.inner.client.send_bytes(req, options).await
    }
}

/// ZTNA connector images client (`GET /sse/connector/v2.0/api/connector-images`).
#[cfg(feature = "prisma-access-ztna")]
#[derive(Clone)]
pub struct ZtnaConnectorImagesClient {
    inner: ZtnaInner,
}
#[cfg(feature = "prisma-access-ztna")]
crate::redaction::redacted_debug!(ZtnaConnectorImagesClient);

#[cfg(feature = "prisma-access-ztna")]
impl ZtnaConnectorImagesClient {
    pub async fn list(&self, options: Option<&RequestOptions>) -> Result<ZtnaResource> {
        let req = RawRequest::read("/sse/connector/v2.0/api/connector-images")
            .named("prisma_access.ztna.images.list");
        self.inner.client.send_json(req, options).await
    }
}

#[cfg(feature = "prisma-access-ztna")]
macro_rules! ztna_crud_client {
    ($client_name:ident, $doc:literal, $base:literal, $op_prefix:literal, $existing:ty, $create:ty, $validate_create:expr) => {
        #[doc = $doc]
        #[derive(Clone)]
        pub struct $client_name {
            inner: ZtnaInner,
        }
        crate::redaction::redacted_debug!($client_name);

        impl $client_name {
            pub async fn list(
                &self,
                query: &ZtnaListOptions,
                options: Option<&RequestOptions>,
            ) -> Result<ZtnaPage<$existing>> {
                let params = query.to_query()?;
                let mut req = self
                    .inner
                    .attach_region(RawRequest::read($base).named(concat!($op_prefix, ".list")))?;
                if !params.is_empty() {
                    req = req.query(params);
                }
                self.inner.client.send_json(req, options).await
            }

            pub async fn create(
                &self,
                body: &$create,
                options: Option<&RequestOptions>,
            ) -> Result<()> {
                let check: fn(&$create) -> Result<()> = $validate_create;
                check(body)?;
                let req = self
                    .inner
                    .attach_region(
                        RawRequest::new(Method::POST, $base).named(concat!($op_prefix, ".create")),
                    )?
                    .json(body, self.inner.client.limits().max_request_bytes)?;
                self.inner.client.send_empty(req, options).await
            }

            pub async fn get(
                &self,
                oid: &str,
                options: Option<&RequestOptions>,
            ) -> Result<$existing> {
                validate_id(oid)?;
                let req = self.inner.attach_region(
                    RawRequest::read($base)
                        .segment(oid)?
                        .named(concat!($op_prefix, ".get")),
                )?;
                self.inner.client.send_json(req, options).await
            }

            pub async fn update(
                &self,
                oid: &str,
                body: &$existing,
                options: Option<&RequestOptions>,
            ) -> Result<()> {
                validate_id(oid)?;
                let req = self
                    .inner
                    .attach_region(
                        RawRequest::new(Method::PUT, $base)
                            .segment(oid)?
                            .named(concat!($op_prefix, ".update")),
                    )?
                    .json(body, self.inner.client.limits().max_request_bytes)?;
                self.inner.client.send_empty(req, options).await
            }

            pub async fn delete(&self, oid: &str, options: Option<&RequestOptions>) -> Result<()> {
                validate_id(oid)?;
                let req = self.inner.attach_region(
                    RawRequest::new(Method::DELETE, $base)
                        .segment(oid)?
                        .named(concat!($op_prefix, ".delete")),
                )?;
                self.inner.client.send_empty(req, options).await
            }

            pub async fn filters(
                &self,
                query: &ZtnaFilterOptions,
                options: Option<&RequestOptions>,
            ) -> Result<Vec<JsonValue>> {
                let params = query.to_query()?;
                let mut req = self.inner.attach_region(
                    RawRequest::read($base)
                        .segment("filters")?
                        .named(concat!($op_prefix, ".filters")),
                )?;
                if !params.is_empty() {
                    req = req.query(params);
                }
                self.inner.client.send_json(req, options).await
            }
        }
    };
}

#[cfg(feature = "prisma-access-ztna")]
ztna_crud_client!(
    ZtnaApplicationsClient,
    "ZTNA applications / FQDN rules client (`/sse/connector/v2.0/api/applications`).",
    "/sse/connector/v2.0/api/applications",
    "prisma_access.ztna.applications",
    ZtnaApplication,
    ZtnaApplicationCreate,
    |b: &ZtnaApplicationCreate| {
        validate_nonblank(&b.name)?;
        validate_nonblank(&b.group)
    }
);

#[cfg(feature = "prisma-access-ztna")]
ztna_crud_client!(
    ZtnaSubnetsClient,
    "ZTNA subnet rules client (`/sse/connector/v2.0/api/subnets`).",
    "/sse/connector/v2.0/api/subnets",
    "prisma_access.ztna.subnets",
    ZtnaSubnet,
    ZtnaSubnetCreate,
    |b: &ZtnaSubnetCreate| {
        validate_nonblank(&b.name)?;
        validate_nonblank(&b.group)?;
        if b.ip_subnets.is_empty() {
            return Err(Error::new(ErrorKind::Validation));
        }
        Ok(())
    }
);

#[cfg(feature = "prisma-access-ztna")]
ztna_crud_client!(
    ZtnaWildcardsClient,
    "ZTNA wildcard rules client (`/sse/connector/v2.0/api/wildcards`).",
    "/sse/connector/v2.0/api/wildcards",
    "prisma_access.ztna.wildcards",
    ZtnaWildcard,
    ZtnaWildcardCreate,
    |b: &ZtnaWildcardCreate| {
        validate_nonblank(&b.name)?;
        validate_nonblank(&b.group)?;
        validate_nonblank(&b.fqdn)
    }
);

/// ZTNA discovered applications client (`/sse/connector/v2.0/api/discovered-applications`).
#[cfg(feature = "prisma-access-ztna")]
#[derive(Clone)]
pub struct ZtnaDiscoveredApplicationsClient {
    inner: ZtnaInner,
}
#[cfg(feature = "prisma-access-ztna")]
crate::redaction::redacted_debug!(ZtnaDiscoveredApplicationsClient);

#[cfg(feature = "prisma-access-ztna")]
impl ZtnaDiscoveredApplicationsClient {
    const BASE: &'static str = "/sse/connector/v2.0/api/discovered-applications";

    pub async fn list(
        &self,
        query: &ZtnaListOptions,
        options: Option<&RequestOptions>,
    ) -> Result<ZtnaPage<ZtnaDiscoveredApplication>> {
        let params = query.to_query()?;
        let mut req = self.inner.attach_region(
            RawRequest::read(Self::BASE).named("prisma_access.ztna.discovered.list"),
        )?;
        if !params.is_empty() {
            req = req.query(params);
        }
        self.inner.client.send_json(req, options).await
    }

    pub async fn filters(
        &self,
        query: &ZtnaFilterOptions,
        options: Option<&RequestOptions>,
    ) -> Result<Vec<JsonValue>> {
        let params = query.to_query()?;
        let mut req = self.inner.attach_region(
            RawRequest::read(Self::BASE)
                .segment("filters")?
                .named("prisma_access.ztna.discovered.filters"),
        )?;
        if !params.is_empty() {
            req = req.query(params);
        }
        self.inner.client.send_json(req, options).await
    }
}
