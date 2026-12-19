//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.objects.hip_profile`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_profile.HIPProfileBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct HIPProfileBaseModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "match")]
    pub r#match: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for HIPProfileBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device",
            "folder",
            "match",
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
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("match", &self.r#match)?;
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
impl HIPProfileBaseModel {
    pub fn builder() -> HIPProfileBaseModelBuilder {
        <HIPProfileBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct HIPProfileBaseModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    r#match: Option<String>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl HIPProfileBaseModelBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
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
    pub fn r#match(mut self, value: String) -> Self {
        self.r#match = Some(value);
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
    pub fn build(self) -> crate::Result<HIPProfileBaseModel> {
        Ok(HIPProfileBaseModel {
            description: self.description,
            device: self.device,
            folder: self.folder,
            r#match: self
                .r#match
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for HIPProfileBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HIPProfileBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for HIPProfileBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HIPProfileBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_profile.HIPProfileCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct HIPProfileCreateModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "match")]
    pub r#match: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for HIPProfileCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device",
            "folder",
            "match",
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
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("match", &self.r#match)?;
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
impl HIPProfileCreateModel {
    pub fn builder() -> HIPProfileCreateModelBuilder {
        <HIPProfileCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct HIPProfileCreateModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    r#match: Option<String>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl HIPProfileCreateModelBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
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
    pub fn r#match(mut self, value: String) -> Self {
        self.r#match = Some(value);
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
    pub fn build(self) -> crate::Result<HIPProfileCreateModel> {
        Ok(HIPProfileCreateModel {
            description: self.description,
            device: self.device,
            folder: self.folder,
            r#match: self
                .r#match
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for HIPProfileCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HIPProfileCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for HIPProfileCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HIPProfileCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_profile.HIPProfileResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct HIPProfileResponseModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "match")]
    pub r#match: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for HIPProfileResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device",
            "folder",
            "id",
            "match",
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
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("match", &self.r#match)?;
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
impl HIPProfileResponseModel {
    pub fn builder() -> HIPProfileResponseModelBuilder {
        <HIPProfileResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct HIPProfileResponseModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    r#match: Option<String>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl HIPProfileResponseModelBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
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
    pub fn r#match(mut self, value: String) -> Self {
        self.r#match = Some(value);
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
    pub fn build(self) -> crate::Result<HIPProfileResponseModel> {
        Ok(HIPProfileResponseModel {
            description: self.description,
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#match: self
                .r#match
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for HIPProfileResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HIPProfileResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for HIPProfileResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HIPProfileResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.hip_profile.HIPProfileUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct HIPProfileUpdateModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "match")]
    pub r#match: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for HIPProfileUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device",
            "folder",
            "id",
            "match",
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
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        map.serialize_entry("match", &self.r#match)?;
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
impl HIPProfileUpdateModel {
    pub fn builder() -> HIPProfileUpdateModelBuilder {
        <HIPProfileUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct HIPProfileUpdateModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Patch<String>,
    r#match: Option<String>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl HIPProfileUpdateModelBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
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
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
        self
    }
    pub fn r#match(mut self, value: String) -> Self {
        self.r#match = Some(value);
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
    pub fn build(self) -> crate::Result<HIPProfileUpdateModel> {
        Ok(HIPProfileUpdateModel {
            description: self.description,
            device: self.device,
            folder: self.folder,
            id: self.id,
            r#match: self
                .r#match
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for HIPProfileUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HIPProfileUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for HIPProfileUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HIPProfileUpdateModel([REDACTED])")
    }
}
