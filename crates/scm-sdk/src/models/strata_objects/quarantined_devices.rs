//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.objects.quarantined_devices`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.quarantined_devices.QuarantinedDevicesBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct QuarantinedDevicesBaseModel {
    #[serde(rename = "host_id")]
    pub host_id: String,
    #[serde(rename = "serial_number", default)]
    pub serial_number: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for QuarantinedDevicesBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["host_id", "serial_number"];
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
        map.serialize_entry("host_id", &self.host_id)?;
        if !self.serial_number.is_unset() {
            map.serialize_entry("serial_number", &self.serial_number)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl QuarantinedDevicesBaseModel {
    pub fn builder() -> QuarantinedDevicesBaseModelBuilder {
        <QuarantinedDevicesBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct QuarantinedDevicesBaseModelBuilder {
    host_id: Option<String>,
    serial_number: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl QuarantinedDevicesBaseModelBuilder {
    pub fn host_id(mut self, value: String) -> Self {
        self.host_id = Some(value);
        self
    }
    pub fn serial_number(mut self, value: Patch<String>) -> Self {
        self.serial_number = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<QuarantinedDevicesBaseModel> {
        Ok(QuarantinedDevicesBaseModel {
            host_id: self
                .host_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            serial_number: self.serial_number,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for QuarantinedDevicesBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QuarantinedDevicesBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for QuarantinedDevicesBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QuarantinedDevicesBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.quarantined_devices.QuarantinedDevicesCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct QuarantinedDevicesCreateModel {
    #[serde(rename = "host_id")]
    pub host_id: String,
    #[serde(rename = "serial_number", default)]
    pub serial_number: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for QuarantinedDevicesCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["host_id", "serial_number"];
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
        map.serialize_entry("host_id", &self.host_id)?;
        if !self.serial_number.is_unset() {
            map.serialize_entry("serial_number", &self.serial_number)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl QuarantinedDevicesCreateModel {
    pub fn builder() -> QuarantinedDevicesCreateModelBuilder {
        <QuarantinedDevicesCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct QuarantinedDevicesCreateModelBuilder {
    host_id: Option<String>,
    serial_number: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl QuarantinedDevicesCreateModelBuilder {
    pub fn host_id(mut self, value: String) -> Self {
        self.host_id = Some(value);
        self
    }
    pub fn serial_number(mut self, value: Patch<String>) -> Self {
        self.serial_number = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<QuarantinedDevicesCreateModel> {
        Ok(QuarantinedDevicesCreateModel {
            host_id: self
                .host_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            serial_number: self.serial_number,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for QuarantinedDevicesCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QuarantinedDevicesCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for QuarantinedDevicesCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QuarantinedDevicesCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.quarantined_devices.QuarantinedDevicesListParamsModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct QuarantinedDevicesListParamsModel {
    #[serde(rename = "host_id", default)]
    pub host_id: Patch<String>,
    #[serde(rename = "serial_number", default)]
    pub serial_number: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for QuarantinedDevicesListParamsModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["host_id", "serial_number"];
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
        if !self.host_id.is_unset() {
            map.serialize_entry("host_id", &self.host_id)?;
        }
        if !self.serial_number.is_unset() {
            map.serialize_entry("serial_number", &self.serial_number)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl QuarantinedDevicesListParamsModel {
    pub fn builder() -> QuarantinedDevicesListParamsModelBuilder {
        <QuarantinedDevicesListParamsModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct QuarantinedDevicesListParamsModelBuilder {
    host_id: Patch<String>,
    serial_number: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl QuarantinedDevicesListParamsModelBuilder {
    pub fn host_id(mut self, value: Patch<String>) -> Self {
        self.host_id = value;
        self
    }
    pub fn serial_number(mut self, value: Patch<String>) -> Self {
        self.serial_number = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<QuarantinedDevicesListParamsModel> {
        Ok(QuarantinedDevicesListParamsModel {
            host_id: self.host_id,
            serial_number: self.serial_number,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for QuarantinedDevicesListParamsModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QuarantinedDevicesListParamsModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for QuarantinedDevicesListParamsModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QuarantinedDevicesListParamsModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.quarantined_devices.QuarantinedDevicesResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct QuarantinedDevicesResponseModel {
    #[serde(rename = "host_id")]
    pub host_id: String,
    #[serde(rename = "serial_number", default)]
    pub serial_number: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for QuarantinedDevicesResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["host_id", "serial_number"];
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
        map.serialize_entry("host_id", &self.host_id)?;
        if !self.serial_number.is_unset() {
            map.serialize_entry("serial_number", &self.serial_number)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl QuarantinedDevicesResponseModel {
    pub fn builder() -> QuarantinedDevicesResponseModelBuilder {
        <QuarantinedDevicesResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct QuarantinedDevicesResponseModelBuilder {
    host_id: Option<String>,
    serial_number: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl QuarantinedDevicesResponseModelBuilder {
    pub fn host_id(mut self, value: String) -> Self {
        self.host_id = Some(value);
        self
    }
    pub fn serial_number(mut self, value: Patch<String>) -> Self {
        self.serial_number = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<QuarantinedDevicesResponseModel> {
        Ok(QuarantinedDevicesResponseModel {
            host_id: self
                .host_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            serial_number: self.serial_number,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for QuarantinedDevicesResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QuarantinedDevicesResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for QuarantinedDevicesResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QuarantinedDevicesResponseModel([REDACTED])")
    }
}
