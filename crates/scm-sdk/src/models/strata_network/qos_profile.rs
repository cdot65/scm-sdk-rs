//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.network.qos_profile`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.qos_profile.QosProfileBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct QosProfileBaseModel {
    #[serde(rename = "aggregate_bandwidth", default)]
    pub aggregate_bandwidth: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "class_bandwidth_type", default)]
    pub class_bandwidth_type: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for QosProfileBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "aggregate_bandwidth",
            "class_bandwidth_type",
            "device",
            "folder",
            "name",
            "snippet",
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
        if !self.aggregate_bandwidth.is_unset() {
            map.serialize_entry("aggregate_bandwidth", &self.aggregate_bandwidth)?;
        }
        if !self.class_bandwidth_type.is_unset() {
            map.serialize_entry("class_bandwidth_type", &self.class_bandwidth_type)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl QosProfileBaseModel {
    pub fn builder() -> QosProfileBaseModelBuilder {
        <QosProfileBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct QosProfileBaseModelBuilder {
    aggregate_bandwidth: Patch<TypedMap<JsonValue>>,
    class_bandwidth_type: Patch<TypedMap<JsonValue>>,
    device: Patch<String>,
    folder: Patch<String>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl QosProfileBaseModelBuilder {
    pub fn aggregate_bandwidth(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.aggregate_bandwidth = value;
        self
    }
    pub fn class_bandwidth_type(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.class_bandwidth_type = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<QosProfileBaseModel> {
        Ok(QosProfileBaseModel {
            aggregate_bandwidth: self.aggregate_bandwidth,
            class_bandwidth_type: self.class_bandwidth_type,
            device: self.device,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for QosProfileBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QosProfileBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for QosProfileBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QosProfileBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.qos_profile.QosProfileCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct QosProfileCreateModel {
    #[serde(rename = "aggregate_bandwidth", default)]
    pub aggregate_bandwidth: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "class_bandwidth_type", default)]
    pub class_bandwidth_type: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for QosProfileCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "aggregate_bandwidth",
            "class_bandwidth_type",
            "device",
            "folder",
            "name",
            "snippet",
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
        if !self.aggregate_bandwidth.is_unset() {
            map.serialize_entry("aggregate_bandwidth", &self.aggregate_bandwidth)?;
        }
        if !self.class_bandwidth_type.is_unset() {
            map.serialize_entry("class_bandwidth_type", &self.class_bandwidth_type)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl QosProfileCreateModel {
    pub fn builder() -> QosProfileCreateModelBuilder {
        <QosProfileCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct QosProfileCreateModelBuilder {
    aggregate_bandwidth: Patch<TypedMap<JsonValue>>,
    class_bandwidth_type: Patch<TypedMap<JsonValue>>,
    device: Patch<String>,
    folder: Patch<String>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl QosProfileCreateModelBuilder {
    pub fn aggregate_bandwidth(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.aggregate_bandwidth = value;
        self
    }
    pub fn class_bandwidth_type(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.class_bandwidth_type = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<QosProfileCreateModel> {
        Ok(QosProfileCreateModel {
            aggregate_bandwidth: self.aggregate_bandwidth,
            class_bandwidth_type: self.class_bandwidth_type,
            device: self.device,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for QosProfileCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QosProfileCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for QosProfileCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QosProfileCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.qos_profile.QosProfileResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct QosProfileResponseModel {
    #[serde(rename = "aggregate_bandwidth", default)]
    pub aggregate_bandwidth: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "class_bandwidth_type", default)]
    pub class_bandwidth_type: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for QosProfileResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "aggregate_bandwidth",
            "class_bandwidth_type",
            "device",
            "folder",
            "id",
            "name",
            "snippet",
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
        if !self.aggregate_bandwidth.is_unset() {
            map.serialize_entry("aggregate_bandwidth", &self.aggregate_bandwidth)?;
        }
        if !self.class_bandwidth_type.is_unset() {
            map.serialize_entry("class_bandwidth_type", &self.class_bandwidth_type)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl QosProfileResponseModel {
    pub fn builder() -> QosProfileResponseModelBuilder {
        <QosProfileResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct QosProfileResponseModelBuilder {
    aggregate_bandwidth: Patch<TypedMap<JsonValue>>,
    class_bandwidth_type: Patch<TypedMap<JsonValue>>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl QosProfileResponseModelBuilder {
    pub fn aggregate_bandwidth(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.aggregate_bandwidth = value;
        self
    }
    pub fn class_bandwidth_type(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.class_bandwidth_type = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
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
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<QosProfileResponseModel> {
        Ok(QosProfileResponseModel {
            aggregate_bandwidth: self.aggregate_bandwidth,
            class_bandwidth_type: self.class_bandwidth_type,
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for QosProfileResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QosProfileResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for QosProfileResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QosProfileResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.qos_profile.QosProfileUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct QosProfileUpdateModel {
    #[serde(rename = "aggregate_bandwidth", default)]
    pub aggregate_bandwidth: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "class_bandwidth_type", default)]
    pub class_bandwidth_type: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for QosProfileUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "aggregate_bandwidth",
            "class_bandwidth_type",
            "device",
            "folder",
            "id",
            "name",
            "snippet",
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
        if !self.aggregate_bandwidth.is_unset() {
            map.serialize_entry("aggregate_bandwidth", &self.aggregate_bandwidth)?;
        }
        if !self.class_bandwidth_type.is_unset() {
            map.serialize_entry("class_bandwidth_type", &self.class_bandwidth_type)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl QosProfileUpdateModel {
    pub fn builder() -> QosProfileUpdateModelBuilder {
        <QosProfileUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct QosProfileUpdateModelBuilder {
    aggregate_bandwidth: Patch<TypedMap<JsonValue>>,
    class_bandwidth_type: Patch<TypedMap<JsonValue>>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl QosProfileUpdateModelBuilder {
    pub fn aggregate_bandwidth(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.aggregate_bandwidth = value;
        self
    }
    pub fn class_bandwidth_type(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.class_bandwidth_type = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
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
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<QosProfileUpdateModel> {
        Ok(QosProfileUpdateModel {
            aggregate_bandwidth: self.aggregate_bandwidth,
            class_bandwidth_type: self.class_bandwidth_type,
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for QosProfileUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QosProfileUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for QosProfileUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QosProfileUpdateModel([REDACTED])")
    }
}
