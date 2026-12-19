//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.operations.local_config`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.operations.local_config.LocalConfigVersionModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LocalConfigVersionModel {
    #[serde(rename = "id")]
    pub id: i64,
    #[serde(rename = "local_version")]
    pub local_version: String,
    #[serde(rename = "md5", default)]
    pub md5: Patch<String>,
    #[serde(rename = "serial")]
    pub serial: String,
    #[serde(rename = "timestamp")]
    pub timestamp: String,
    #[serde(rename = "xfmed_version")]
    pub xfmed_version: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LocalConfigVersionModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "local_version",
            "md5",
            "serial",
            "timestamp",
            "xfmed_version",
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("local_version", &self.local_version)?;
        if !self.md5.is_unset() {
            map.serialize_entry("md5", &self.md5)?;
        }
        map.serialize_entry("serial", &self.serial)?;
        map.serialize_entry("timestamp", &self.timestamp)?;
        map.serialize_entry("xfmed_version", &self.xfmed_version)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LocalConfigVersionModel {
    pub fn builder() -> LocalConfigVersionModelBuilder {
        <LocalConfigVersionModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct LocalConfigVersionModelBuilder {
    id: Option<i64>,
    local_version: Option<String>,
    md5: Patch<String>,
    serial: Option<String>,
    timestamp: Option<String>,
    xfmed_version: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl LocalConfigVersionModelBuilder {
    pub fn id(mut self, value: i64) -> Self {
        self.id = Some(value);
        self
    }
    pub fn local_version(mut self, value: String) -> Self {
        self.local_version = Some(value);
        self
    }
    pub fn md5(mut self, value: Patch<String>) -> Self {
        self.md5 = value;
        self
    }
    pub fn serial(mut self, value: String) -> Self {
        self.serial = Some(value);
        self
    }
    pub fn timestamp(mut self, value: String) -> Self {
        self.timestamp = Some(value);
        self
    }
    pub fn xfmed_version(mut self, value: String) -> Self {
        self.xfmed_version = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LocalConfigVersionModel> {
        Ok(LocalConfigVersionModel {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            local_version: self
                .local_version
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            md5: self.md5,
            serial: self
                .serial
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            timestamp: self
                .timestamp
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            xfmed_version: self
                .xfmed_version
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for LocalConfigVersionModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LocalConfigVersionModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for LocalConfigVersionModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LocalConfigVersionModel([REDACTED])")
    }
}
