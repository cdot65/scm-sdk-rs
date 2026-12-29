//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.setup.device`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.setup.device.DeviceBaseModel`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DeviceBaseModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device_only", default)]
    pub device_only: Patch<bool>,
    #[serde(rename = "display_name", default)]
    pub display_name: Patch<String>,
    #[serde(rename = "family", default)]
    pub family: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "hostname", default)]
    pub hostname: Patch<String>,
    #[serde(rename = "is_connected", default)]
    pub is_connected: Patch<bool>,
    #[serde(rename = "labels", default)]
    pub labels: Patch<Vec<String>>,
    #[serde(rename = "model", default)]
    pub model: Patch<String>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "serial_number", default)]
    pub serial_number: Patch<String>,
    #[serde(rename = "snippets", default)]
    pub snippets: Patch<Vec<String>>,
    #[serde(rename = "type", default)]
    pub r#type: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DeviceBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device_only",
            "display_name",
            "family",
            "folder",
            "hostname",
            "is_connected",
            "labels",
            "model",
            "name",
            "serial_number",
            "snippets",
            "type",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device_only.is_unset() {
            map.serialize_entry("device_only", &self.device_only)?;
        }
        if !self.display_name.is_unset() {
            map.serialize_entry("display_name", &self.display_name)?;
        }
        if !self.family.is_unset() {
            map.serialize_entry("family", &self.family)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.hostname.is_unset() {
            map.serialize_entry("hostname", &self.hostname)?;
        }
        if !self.is_connected.is_unset() {
            map.serialize_entry("is_connected", &self.is_connected)?;
        }
        if !self.labels.is_unset() {
            map.serialize_entry("labels", &self.labels)?;
        }
        if !self.model.is_unset() {
            map.serialize_entry("model", &self.model)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.serial_number.is_unset() {
            map.serialize_entry("serial_number", &self.serial_number)?;
        }
        if !self.snippets.is_unset() {
            map.serialize_entry("snippets", &self.snippets)?;
        }
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DeviceBaseModel {
    pub fn builder() -> DeviceBaseModelBuilder {
        <DeviceBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DeviceBaseModelBuilder {
    description: Patch<String>,
    device_only: Patch<bool>,
    display_name: Patch<String>,
    family: Patch<String>,
    folder: Patch<String>,
    hostname: Patch<String>,
    is_connected: Patch<bool>,
    labels: Patch<Vec<String>>,
    model: Patch<String>,
    name: Patch<String>,
    serial_number: Patch<String>,
    snippets: Patch<Vec<String>>,
    r#type: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl DeviceBaseModelBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn device_only(mut self, value: Patch<bool>) -> Self {
        self.device_only = value;
        self
    }
    pub fn display_name(mut self, value: Patch<String>) -> Self {
        self.display_name = value;
        self
    }
    pub fn family(mut self, value: Patch<String>) -> Self {
        self.family = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn hostname(mut self, value: Patch<String>) -> Self {
        self.hostname = value;
        self
    }
    pub fn is_connected(mut self, value: Patch<bool>) -> Self {
        self.is_connected = value;
        self
    }
    pub fn labels(mut self, value: Patch<Vec<String>>) -> Self {
        self.labels = value;
        self
    }
    pub fn model(mut self, value: Patch<String>) -> Self {
        self.model = value;
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn serial_number(mut self, value: Patch<String>) -> Self {
        self.serial_number = value;
        self
    }
    pub fn snippets(mut self, value: Patch<Vec<String>>) -> Self {
        self.snippets = value;
        self
    }
    pub fn r#type(mut self, value: Patch<String>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DeviceBaseModel> {
        Ok(DeviceBaseModel {
            description: self.description,
            device_only: self.device_only,
            display_name: self.display_name,
            family: self.family,
            folder: self.folder,
            hostname: self.hostname,
            is_connected: self.is_connected,
            labels: self.labels,
            model: self.model,
            name: self.name,
            serial_number: self.serial_number,
            snippets: self.snippets,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DeviceBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DeviceBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.setup.device.DeviceCreateModel`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DeviceCreateModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device_only", default)]
    pub device_only: Patch<bool>,
    #[serde(rename = "display_name", default)]
    pub display_name: Patch<String>,
    #[serde(rename = "family", default)]
    pub family: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "hostname", default)]
    pub hostname: Patch<String>,
    #[serde(rename = "is_connected", default)]
    pub is_connected: Patch<bool>,
    #[serde(rename = "labels", default)]
    pub labels: Patch<Vec<String>>,
    #[serde(rename = "model", default)]
    pub model: Patch<String>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "serial_number", default)]
    pub serial_number: Patch<String>,
    #[serde(rename = "snippets", default)]
    pub snippets: Patch<Vec<String>>,
    #[serde(rename = "type", default)]
    pub r#type: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DeviceCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device_only",
            "display_name",
            "family",
            "folder",
            "hostname",
            "is_connected",
            "labels",
            "model",
            "name",
            "serial_number",
            "snippets",
            "type",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device_only.is_unset() {
            map.serialize_entry("device_only", &self.device_only)?;
        }
        if !self.display_name.is_unset() {
            map.serialize_entry("display_name", &self.display_name)?;
        }
        if !self.family.is_unset() {
            map.serialize_entry("family", &self.family)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.hostname.is_unset() {
            map.serialize_entry("hostname", &self.hostname)?;
        }
        if !self.is_connected.is_unset() {
            map.serialize_entry("is_connected", &self.is_connected)?;
        }
        if !self.labels.is_unset() {
            map.serialize_entry("labels", &self.labels)?;
        }
        if !self.model.is_unset() {
            map.serialize_entry("model", &self.model)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.serial_number.is_unset() {
            map.serialize_entry("serial_number", &self.serial_number)?;
        }
        if !self.snippets.is_unset() {
            map.serialize_entry("snippets", &self.snippets)?;
        }
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DeviceCreateModel {
    pub fn builder() -> DeviceCreateModelBuilder {
        <DeviceCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DeviceCreateModelBuilder {
    description: Patch<String>,
    device_only: Patch<bool>,
    display_name: Patch<String>,
    family: Patch<String>,
    folder: Patch<String>,
    hostname: Patch<String>,
    is_connected: Patch<bool>,
    labels: Patch<Vec<String>>,
    model: Patch<String>,
    name: Patch<String>,
    serial_number: Patch<String>,
    snippets: Patch<Vec<String>>,
    r#type: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl DeviceCreateModelBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn device_only(mut self, value: Patch<bool>) -> Self {
        self.device_only = value;
        self
    }
    pub fn display_name(mut self, value: Patch<String>) -> Self {
        self.display_name = value;
        self
    }
    pub fn family(mut self, value: Patch<String>) -> Self {
        self.family = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn hostname(mut self, value: Patch<String>) -> Self {
        self.hostname = value;
        self
    }
    pub fn is_connected(mut self, value: Patch<bool>) -> Self {
        self.is_connected = value;
        self
    }
    pub fn labels(mut self, value: Patch<Vec<String>>) -> Self {
        self.labels = value;
        self
    }
    pub fn model(mut self, value: Patch<String>) -> Self {
        self.model = value;
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn serial_number(mut self, value: Patch<String>) -> Self {
        self.serial_number = value;
        self
    }
    pub fn snippets(mut self, value: Patch<Vec<String>>) -> Self {
        self.snippets = value;
        self
    }
    pub fn r#type(mut self, value: Patch<String>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DeviceCreateModel> {
        Ok(DeviceCreateModel {
            description: self.description,
            device_only: self.device_only,
            display_name: self.display_name,
            family: self.family,
            folder: self.folder,
            hostname: self.hostname,
            is_connected: self.is_connected,
            labels: self.labels,
            model: self.model,
            name: self.name,
            serial_number: self.serial_number,
            snippets: self.snippets,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DeviceCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DeviceCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.setup.device.DeviceLicenseModel`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DeviceLicenseModel {
    #[serde(rename = "authcode", default)]
    pub authcode: Patch<String>,
    #[serde(rename = "expired", default)]
    pub expired: Patch<String>,
    #[serde(rename = "expires", default)]
    pub expires: Patch<String>,
    #[serde(rename = "feature", default)]
    pub feature: Patch<String>,
    #[serde(rename = "issued", default)]
    pub issued: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DeviceLicenseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["authcode", "expired", "expires", "feature", "issued"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.authcode.is_unset() {
            map.serialize_entry("authcode", &self.authcode)?;
        }
        if !self.expired.is_unset() {
            map.serialize_entry("expired", &self.expired)?;
        }
        if !self.expires.is_unset() {
            map.serialize_entry("expires", &self.expires)?;
        }
        if !self.feature.is_unset() {
            map.serialize_entry("feature", &self.feature)?;
        }
        if !self.issued.is_unset() {
            map.serialize_entry("issued", &self.issued)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DeviceLicenseModel {
    pub fn builder() -> DeviceLicenseModelBuilder {
        <DeviceLicenseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DeviceLicenseModelBuilder {
    authcode: Patch<String>,
    expired: Patch<String>,
    expires: Patch<String>,
    feature: Patch<String>,
    issued: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl DeviceLicenseModelBuilder {
    pub fn authcode(mut self, value: Patch<String>) -> Self {
        self.authcode = value;
        self
    }
    pub fn expired(mut self, value: Patch<String>) -> Self {
        self.expired = value;
        self
    }
    pub fn expires(mut self, value: Patch<String>) -> Self {
        self.expires = value;
        self
    }
    pub fn feature(mut self, value: Patch<String>) -> Self {
        self.feature = value;
        self
    }
    pub fn issued(mut self, value: Patch<String>) -> Self {
        self.issued = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DeviceLicenseModel> {
        Ok(DeviceLicenseModel {
            authcode: self.authcode,
            expired: self.expired,
            expires: self.expires,
            feature: self.feature,
            issued: self.issued,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DeviceLicenseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceLicenseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DeviceLicenseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceLicenseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.setup.device.DeviceListResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DeviceListResponseModel {
    #[serde(rename = "data")]
    pub data: Vec<DeviceResponseModel>,
    #[serde(rename = "limit")]
    pub limit: i64,
    #[serde(rename = "offset")]
    pub offset: i64,
    #[serde(rename = "total")]
    pub total: i64,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DeviceListResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["data", "limit", "offset", "total"];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("data", &self.data)?;
        map.serialize_entry("limit", &self.limit)?;
        map.serialize_entry("offset", &self.offset)?;
        map.serialize_entry("total", &self.total)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DeviceListResponseModel {
    pub fn builder() -> DeviceListResponseModelBuilder {
        <DeviceListResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DeviceListResponseModelBuilder {
    data: Option<Vec<DeviceResponseModel>>,
    limit: Option<i64>,
    offset: Option<i64>,
    total: Option<i64>,
    extensions: Extensions<JsonValue>,
}
impl DeviceListResponseModelBuilder {
    pub fn data(mut self, value: Vec<DeviceResponseModel>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }
    pub fn offset(mut self, value: i64) -> Self {
        self.offset = Some(value);
        self
    }
    pub fn total(mut self, value: i64) -> Self {
        self.total = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DeviceListResponseModel> {
        Ok(DeviceListResponseModel {
            data: self
                .data
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            limit: self
                .limit
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            offset: self
                .offset
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total: self
                .total
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DeviceListResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceListResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DeviceListResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceListResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.setup.device.DeviceResponseModel`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DeviceResponseModel {
    #[serde(rename = "anti_virus_version", default)]
    pub anti_virus_version: Patch<String>,
    #[serde(rename = "app_release_date", default)]
    pub app_release_date: Patch<String>,
    #[serde(rename = "app_version", default)]
    pub app_version: Patch<String>,
    #[serde(rename = "av_release_date", default)]
    pub av_release_date: Patch<String>,
    #[serde(rename = "available_licensess", default)]
    pub available_licensess: Patch<Vec<DeviceLicenseModel>>,
    #[serde(rename = "connected_since", default)]
    pub connected_since: Patch<String>,
    #[serde(rename = "deactivate_wait_hrs", default)]
    pub deactivate_wait_hrs: Patch<i64>,
    #[serde(rename = "deactivated_by", default)]
    pub deactivated_by: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "dev_cert_detail", default)]
    pub dev_cert_detail: Patch<String>,
    #[serde(rename = "dev_cert_expiry_date", default)]
    pub dev_cert_expiry_date: Patch<String>,
    #[serde(rename = "device_only", default)]
    pub device_only: Patch<bool>,
    #[serde(rename = "display_name", default)]
    pub display_name: Patch<String>,
    #[serde(rename = "family", default)]
    pub family: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "gp_client_verion", default)]
    pub gp_client_verion: Patch<String>,
    #[serde(rename = "gp_data_version", default)]
    pub gp_data_version: Patch<String>,
    #[serde(rename = "ha_peer_serial", default)]
    pub ha_peer_serial: Patch<String>,
    #[serde(rename = "ha_peer_state", default)]
    pub ha_peer_state: Patch<String>,
    #[serde(rename = "ha_state", default)]
    pub ha_state: Patch<String>,
    #[serde(rename = "hostname", default)]
    pub hostname: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "installed_licenses", default)]
    pub installed_licenses: Patch<Vec<DeviceLicenseModel>>,
    #[serde(rename = "iot_release_date", default)]
    pub iot_release_date: Patch<String>,
    #[serde(rename = "iot_version", default)]
    pub iot_version: Patch<String>,
    #[serde(rename = "ipV6_address", default)]
    pub ip_v6_address: Patch<String>,
    #[serde(rename = "ip_address", default)]
    pub ip_address: Patch<String>,
    #[serde(rename = "is_connected", default)]
    pub is_connected: Patch<bool>,
    #[serde(rename = "labels", default)]
    pub labels: Patch<Vec<String>>,
    #[serde(rename = "last_das_update_time", default)]
    pub last_das_update_time: Patch<String>,
    #[serde(rename = "last_device_update_time", default)]
    pub last_device_update_time: Patch<String>,
    #[serde(rename = "last_disconnect_time", default)]
    pub last_disconnect_time: Patch<String>,
    #[serde(rename = "license_match", default)]
    pub license_match: Patch<bool>,
    #[serde(rename = "log_db_version", default)]
    pub log_db_version: Patch<String>,
    #[serde(rename = "mac_address", default)]
    pub mac_address: Patch<String>,
    #[serde(rename = "model", default)]
    pub model: Patch<String>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "serial_number", default)]
    pub serial_number: Patch<String>,
    #[serde(rename = "snippets", default)]
    pub snippets: Patch<Vec<String>>,
    #[serde(rename = "software_version", default)]
    pub software_version: Patch<String>,
    #[serde(rename = "threat_release_date", default)]
    pub threat_release_date: Patch<String>,
    #[serde(rename = "threat_version", default)]
    pub threat_version: Patch<String>,
    #[serde(rename = "to_be_deactivated_at", default)]
    pub to_be_deactivated_at: Patch<String>,
    #[serde(rename = "type", default)]
    pub r#type: Patch<String>,
    #[serde(rename = "uptime", default)]
    pub uptime: Patch<String>,
    #[serde(rename = "url_db_type", default)]
    pub url_db_type: Patch<String>,
    #[serde(rename = "url_db_ver", default)]
    pub url_db_ver: Patch<String>,
    #[serde(rename = "vm_state", default)]
    pub vm_state: Patch<String>,
    #[serde(rename = "wf_release_date", default)]
    pub wf_release_date: Patch<String>,
    #[serde(rename = "wf_ver", default)]
    pub wf_ver: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DeviceResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "anti_virus_version",
            "app_release_date",
            "app_version",
            "av_release_date",
            "available_licensess",
            "connected_since",
            "deactivate_wait_hrs",
            "deactivated_by",
            "description",
            "dev_cert_detail",
            "dev_cert_expiry_date",
            "device_only",
            "display_name",
            "family",
            "folder",
            "gp_client_verion",
            "gp_data_version",
            "ha_peer_serial",
            "ha_peer_state",
            "ha_state",
            "hostname",
            "id",
            "installed_licenses",
            "iot_release_date",
            "iot_version",
            "ipV6_address",
            "ip_address",
            "is_connected",
            "labels",
            "last_das_update_time",
            "last_device_update_time",
            "last_disconnect_time",
            "license_match",
            "log_db_version",
            "mac_address",
            "model",
            "name",
            "serial_number",
            "snippets",
            "software_version",
            "threat_release_date",
            "threat_version",
            "to_be_deactivated_at",
            "type",
            "uptime",
            "url_db_type",
            "url_db_ver",
            "vm_state",
            "wf_release_date",
            "wf_ver",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.anti_virus_version.is_unset() {
            map.serialize_entry("anti_virus_version", &self.anti_virus_version)?;
        }
        if !self.app_release_date.is_unset() {
            map.serialize_entry("app_release_date", &self.app_release_date)?;
        }
        if !self.app_version.is_unset() {
            map.serialize_entry("app_version", &self.app_version)?;
        }
        if !self.av_release_date.is_unset() {
            map.serialize_entry("av_release_date", &self.av_release_date)?;
        }
        if !self.available_licensess.is_unset() {
            map.serialize_entry("available_licensess", &self.available_licensess)?;
        }
        if !self.connected_since.is_unset() {
            map.serialize_entry("connected_since", &self.connected_since)?;
        }
        if !self.deactivate_wait_hrs.is_unset() {
            map.serialize_entry("deactivate_wait_hrs", &self.deactivate_wait_hrs)?;
        }
        if !self.deactivated_by.is_unset() {
            map.serialize_entry("deactivated_by", &self.deactivated_by)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.dev_cert_detail.is_unset() {
            map.serialize_entry("dev_cert_detail", &self.dev_cert_detail)?;
        }
        if !self.dev_cert_expiry_date.is_unset() {
            map.serialize_entry("dev_cert_expiry_date", &self.dev_cert_expiry_date)?;
        }
        if !self.device_only.is_unset() {
            map.serialize_entry("device_only", &self.device_only)?;
        }
        if !self.display_name.is_unset() {
            map.serialize_entry("display_name", &self.display_name)?;
        }
        if !self.family.is_unset() {
            map.serialize_entry("family", &self.family)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.gp_client_verion.is_unset() {
            map.serialize_entry("gp_client_verion", &self.gp_client_verion)?;
        }
        if !self.gp_data_version.is_unset() {
            map.serialize_entry("gp_data_version", &self.gp_data_version)?;
        }
        if !self.ha_peer_serial.is_unset() {
            map.serialize_entry("ha_peer_serial", &self.ha_peer_serial)?;
        }
        if !self.ha_peer_state.is_unset() {
            map.serialize_entry("ha_peer_state", &self.ha_peer_state)?;
        }
        if !self.ha_state.is_unset() {
            map.serialize_entry("ha_state", &self.ha_state)?;
        }
        if !self.hostname.is_unset() {
            map.serialize_entry("hostname", &self.hostname)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.installed_licenses.is_unset() {
            map.serialize_entry("installed_licenses", &self.installed_licenses)?;
        }
        if !self.iot_release_date.is_unset() {
            map.serialize_entry("iot_release_date", &self.iot_release_date)?;
        }
        if !self.iot_version.is_unset() {
            map.serialize_entry("iot_version", &self.iot_version)?;
        }
        if !self.ip_v6_address.is_unset() {
            map.serialize_entry("ipV6_address", &self.ip_v6_address)?;
        }
        if !self.ip_address.is_unset() {
            map.serialize_entry("ip_address", &self.ip_address)?;
        }
        if !self.is_connected.is_unset() {
            map.serialize_entry("is_connected", &self.is_connected)?;
        }
        if !self.labels.is_unset() {
            map.serialize_entry("labels", &self.labels)?;
        }
        if !self.last_das_update_time.is_unset() {
            map.serialize_entry("last_das_update_time", &self.last_das_update_time)?;
        }
        if !self.last_device_update_time.is_unset() {
            map.serialize_entry("last_device_update_time", &self.last_device_update_time)?;
        }
        if !self.last_disconnect_time.is_unset() {
            map.serialize_entry("last_disconnect_time", &self.last_disconnect_time)?;
        }
        if !self.license_match.is_unset() {
            map.serialize_entry("license_match", &self.license_match)?;
        }
        if !self.log_db_version.is_unset() {
            map.serialize_entry("log_db_version", &self.log_db_version)?;
        }
        if !self.mac_address.is_unset() {
            map.serialize_entry("mac_address", &self.mac_address)?;
        }
        if !self.model.is_unset() {
            map.serialize_entry("model", &self.model)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.serial_number.is_unset() {
            map.serialize_entry("serial_number", &self.serial_number)?;
        }
        if !self.snippets.is_unset() {
            map.serialize_entry("snippets", &self.snippets)?;
        }
        if !self.software_version.is_unset() {
            map.serialize_entry("software_version", &self.software_version)?;
        }
        if !self.threat_release_date.is_unset() {
            map.serialize_entry("threat_release_date", &self.threat_release_date)?;
        }
        if !self.threat_version.is_unset() {
            map.serialize_entry("threat_version", &self.threat_version)?;
        }
        if !self.to_be_deactivated_at.is_unset() {
            map.serialize_entry("to_be_deactivated_at", &self.to_be_deactivated_at)?;
        }
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        if !self.uptime.is_unset() {
            map.serialize_entry("uptime", &self.uptime)?;
        }
        if !self.url_db_type.is_unset() {
            map.serialize_entry("url_db_type", &self.url_db_type)?;
        }
        if !self.url_db_ver.is_unset() {
            map.serialize_entry("url_db_ver", &self.url_db_ver)?;
        }
        if !self.vm_state.is_unset() {
            map.serialize_entry("vm_state", &self.vm_state)?;
        }
        if !self.wf_release_date.is_unset() {
            map.serialize_entry("wf_release_date", &self.wf_release_date)?;
        }
        if !self.wf_ver.is_unset() {
            map.serialize_entry("wf_ver", &self.wf_ver)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DeviceResponseModel {
    pub fn builder() -> DeviceResponseModelBuilder {
        <DeviceResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DeviceResponseModelBuilder {
    anti_virus_version: Patch<String>,
    app_release_date: Patch<String>,
    app_version: Patch<String>,
    av_release_date: Patch<String>,
    available_licensess: Patch<Vec<DeviceLicenseModel>>,
    connected_since: Patch<String>,
    deactivate_wait_hrs: Patch<i64>,
    deactivated_by: Patch<String>,
    description: Patch<String>,
    dev_cert_detail: Patch<String>,
    dev_cert_expiry_date: Patch<String>,
    device_only: Patch<bool>,
    display_name: Patch<String>,
    family: Patch<String>,
    folder: Patch<String>,
    gp_client_verion: Patch<String>,
    gp_data_version: Patch<String>,
    ha_peer_serial: Patch<String>,
    ha_peer_state: Patch<String>,
    ha_state: Patch<String>,
    hostname: Patch<String>,
    id: Option<String>,
    installed_licenses: Patch<Vec<DeviceLicenseModel>>,
    iot_release_date: Patch<String>,
    iot_version: Patch<String>,
    ip_v6_address: Patch<String>,
    ip_address: Patch<String>,
    is_connected: Patch<bool>,
    labels: Patch<Vec<String>>,
    last_das_update_time: Patch<String>,
    last_device_update_time: Patch<String>,
    last_disconnect_time: Patch<String>,
    license_match: Patch<bool>,
    log_db_version: Patch<String>,
    mac_address: Patch<String>,
    model: Patch<String>,
    name: Patch<String>,
    serial_number: Patch<String>,
    snippets: Patch<Vec<String>>,
    software_version: Patch<String>,
    threat_release_date: Patch<String>,
    threat_version: Patch<String>,
    to_be_deactivated_at: Patch<String>,
    r#type: Patch<String>,
    uptime: Patch<String>,
    url_db_type: Patch<String>,
    url_db_ver: Patch<String>,
    vm_state: Patch<String>,
    wf_release_date: Patch<String>,
    wf_ver: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl DeviceResponseModelBuilder {
    pub fn anti_virus_version(mut self, value: Patch<String>) -> Self {
        self.anti_virus_version = value;
        self
    }
    pub fn app_release_date(mut self, value: Patch<String>) -> Self {
        self.app_release_date = value;
        self
    }
    pub fn app_version(mut self, value: Patch<String>) -> Self {
        self.app_version = value;
        self
    }
    pub fn av_release_date(mut self, value: Patch<String>) -> Self {
        self.av_release_date = value;
        self
    }
    pub fn available_licensess(mut self, value: Patch<Vec<DeviceLicenseModel>>) -> Self {
        self.available_licensess = value;
        self
    }
    pub fn connected_since(mut self, value: Patch<String>) -> Self {
        self.connected_since = value;
        self
    }
    pub fn deactivate_wait_hrs(mut self, value: Patch<i64>) -> Self {
        self.deactivate_wait_hrs = value;
        self
    }
    pub fn deactivated_by(mut self, value: Patch<String>) -> Self {
        self.deactivated_by = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn dev_cert_detail(mut self, value: Patch<String>) -> Self {
        self.dev_cert_detail = value;
        self
    }
    pub fn dev_cert_expiry_date(mut self, value: Patch<String>) -> Self {
        self.dev_cert_expiry_date = value;
        self
    }
    pub fn device_only(mut self, value: Patch<bool>) -> Self {
        self.device_only = value;
        self
    }
    pub fn display_name(mut self, value: Patch<String>) -> Self {
        self.display_name = value;
        self
    }
    pub fn family(mut self, value: Patch<String>) -> Self {
        self.family = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn gp_client_verion(mut self, value: Patch<String>) -> Self {
        self.gp_client_verion = value;
        self
    }
    pub fn gp_data_version(mut self, value: Patch<String>) -> Self {
        self.gp_data_version = value;
        self
    }
    pub fn ha_peer_serial(mut self, value: Patch<String>) -> Self {
        self.ha_peer_serial = value;
        self
    }
    pub fn ha_peer_state(mut self, value: Patch<String>) -> Self {
        self.ha_peer_state = value;
        self
    }
    pub fn ha_state(mut self, value: Patch<String>) -> Self {
        self.ha_state = value;
        self
    }
    pub fn hostname(mut self, value: Patch<String>) -> Self {
        self.hostname = value;
        self
    }
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn installed_licenses(mut self, value: Patch<Vec<DeviceLicenseModel>>) -> Self {
        self.installed_licenses = value;
        self
    }
    pub fn iot_release_date(mut self, value: Patch<String>) -> Self {
        self.iot_release_date = value;
        self
    }
    pub fn iot_version(mut self, value: Patch<String>) -> Self {
        self.iot_version = value;
        self
    }
    pub fn ip_v6_address(mut self, value: Patch<String>) -> Self {
        self.ip_v6_address = value;
        self
    }
    pub fn ip_address(mut self, value: Patch<String>) -> Self {
        self.ip_address = value;
        self
    }
    pub fn is_connected(mut self, value: Patch<bool>) -> Self {
        self.is_connected = value;
        self
    }
    pub fn labels(mut self, value: Patch<Vec<String>>) -> Self {
        self.labels = value;
        self
    }
    pub fn last_das_update_time(mut self, value: Patch<String>) -> Self {
        self.last_das_update_time = value;
        self
    }
    pub fn last_device_update_time(mut self, value: Patch<String>) -> Self {
        self.last_device_update_time = value;
        self
    }
    pub fn last_disconnect_time(mut self, value: Patch<String>) -> Self {
        self.last_disconnect_time = value;
        self
    }
    pub fn license_match(mut self, value: Patch<bool>) -> Self {
        self.license_match = value;
        self
    }
    pub fn log_db_version(mut self, value: Patch<String>) -> Self {
        self.log_db_version = value;
        self
    }
    pub fn mac_address(mut self, value: Patch<String>) -> Self {
        self.mac_address = value;
        self
    }
    pub fn model(mut self, value: Patch<String>) -> Self {
        self.model = value;
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn serial_number(mut self, value: Patch<String>) -> Self {
        self.serial_number = value;
        self
    }
    pub fn snippets(mut self, value: Patch<Vec<String>>) -> Self {
        self.snippets = value;
        self
    }
    pub fn software_version(mut self, value: Patch<String>) -> Self {
        self.software_version = value;
        self
    }
    pub fn threat_release_date(mut self, value: Patch<String>) -> Self {
        self.threat_release_date = value;
        self
    }
    pub fn threat_version(mut self, value: Patch<String>) -> Self {
        self.threat_version = value;
        self
    }
    pub fn to_be_deactivated_at(mut self, value: Patch<String>) -> Self {
        self.to_be_deactivated_at = value;
        self
    }
    pub fn r#type(mut self, value: Patch<String>) -> Self {
        self.r#type = value;
        self
    }
    pub fn uptime(mut self, value: Patch<String>) -> Self {
        self.uptime = value;
        self
    }
    pub fn url_db_type(mut self, value: Patch<String>) -> Self {
        self.url_db_type = value;
        self
    }
    pub fn url_db_ver(mut self, value: Patch<String>) -> Self {
        self.url_db_ver = value;
        self
    }
    pub fn vm_state(mut self, value: Patch<String>) -> Self {
        self.vm_state = value;
        self
    }
    pub fn wf_release_date(mut self, value: Patch<String>) -> Self {
        self.wf_release_date = value;
        self
    }
    pub fn wf_ver(mut self, value: Patch<String>) -> Self {
        self.wf_ver = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DeviceResponseModel> {
        Ok(DeviceResponseModel {
            anti_virus_version: self.anti_virus_version,
            app_release_date: self.app_release_date,
            app_version: self.app_version,
            av_release_date: self.av_release_date,
            available_licensess: self.available_licensess,
            connected_since: self.connected_since,
            deactivate_wait_hrs: self.deactivate_wait_hrs,
            deactivated_by: self.deactivated_by,
            description: self.description,
            dev_cert_detail: self.dev_cert_detail,
            dev_cert_expiry_date: self.dev_cert_expiry_date,
            device_only: self.device_only,
            display_name: self.display_name,
            family: self.family,
            folder: self.folder,
            gp_client_verion: self.gp_client_verion,
            gp_data_version: self.gp_data_version,
            ha_peer_serial: self.ha_peer_serial,
            ha_peer_state: self.ha_peer_state,
            ha_state: self.ha_state,
            hostname: self.hostname,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            installed_licenses: self.installed_licenses,
            iot_release_date: self.iot_release_date,
            iot_version: self.iot_version,
            ip_v6_address: self.ip_v6_address,
            ip_address: self.ip_address,
            is_connected: self.is_connected,
            labels: self.labels,
            last_das_update_time: self.last_das_update_time,
            last_device_update_time: self.last_device_update_time,
            last_disconnect_time: self.last_disconnect_time,
            license_match: self.license_match,
            log_db_version: self.log_db_version,
            mac_address: self.mac_address,
            model: self.model,
            name: self.name,
            serial_number: self.serial_number,
            snippets: self.snippets,
            software_version: self.software_version,
            threat_release_date: self.threat_release_date,
            threat_version: self.threat_version,
            to_be_deactivated_at: self.to_be_deactivated_at,
            r#type: self.r#type,
            uptime: self.uptime,
            url_db_type: self.url_db_type,
            url_db_ver: self.url_db_ver,
            vm_state: self.vm_state,
            wf_release_date: self.wf_release_date,
            wf_ver: self.wf_ver,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DeviceResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DeviceResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.setup.device.DeviceUpdateModel`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DeviceUpdateModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "display_name", default)]
    pub display_name: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "labels", default)]
    pub labels: Patch<Vec<String>>,
    #[serde(rename = "snippets", default)]
    pub snippets: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DeviceUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "display_name",
            "folder",
            "id",
            "labels",
            "snippets",
        ];
        if self
            .extensions
            .keys()
            .any(|key| KNOWN.contains(&key.as_str()))
        {
            return Err(serde::ser::Error::custom(
                "extension collides with a known model field",
            ));
        }
        let mut map = serializer.serialize_map(None)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.display_name.is_unset() {
            map.serialize_entry("display_name", &self.display_name)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.labels.is_unset() {
            map.serialize_entry("labels", &self.labels)?;
        }
        if !self.snippets.is_unset() {
            map.serialize_entry("snippets", &self.snippets)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DeviceUpdateModel {
    pub fn builder() -> DeviceUpdateModelBuilder {
        <DeviceUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DeviceUpdateModelBuilder {
    description: Patch<String>,
    display_name: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    labels: Patch<Vec<String>>,
    snippets: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl DeviceUpdateModelBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn display_name(mut self, value: Patch<String>) -> Self {
        self.display_name = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn labels(mut self, value: Patch<Vec<String>>) -> Self {
        self.labels = value;
        self
    }
    pub fn snippets(mut self, value: Patch<Vec<String>>) -> Self {
        self.snippets = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DeviceUpdateModel> {
        Ok(DeviceUpdateModel {
            description: self.description,
            display_name: self.display_name,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            labels: self.labels,
            snippets: self.snippets,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DeviceUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DeviceUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceUpdateModel([REDACTED])")
    }
}
