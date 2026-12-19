//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.setup.snippet`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.setup.snippet.FolderReference`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct FolderReference {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for FolderReference {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "name"];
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
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl FolderReference {
    pub fn builder() -> FolderReferenceBuilder {
        <FolderReferenceBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct FolderReferenceBuilder {
    id: Option<String>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl FolderReferenceBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<FolderReference> {
        Ok(FolderReference {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for FolderReferenceBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FolderReferenceBuilder([REDACTED])")
    }
}
impl fmt::Debug for FolderReference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FolderReference([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.setup.snippet.SnippetBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SnippetBaseModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "enable_prefix", default)]
    pub enable_prefix: Patch<bool>,
    #[serde(rename = "labels", default)]
    pub labels: Patch<Vec<String>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SnippetBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["description", "enable_prefix", "labels", "name"];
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
        if !self.enable_prefix.is_unset() {
            map.serialize_entry("enable_prefix", &self.enable_prefix)?;
        }
        if !self.labels.is_unset() {
            map.serialize_entry("labels", &self.labels)?;
        }
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SnippetBaseModel {
    pub fn builder() -> SnippetBaseModelBuilder {
        <SnippetBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SnippetBaseModelBuilder {
    description: Patch<String>,
    enable_prefix: Patch<bool>,
    labels: Patch<Vec<String>>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl SnippetBaseModelBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn enable_prefix(mut self, value: Patch<bool>) -> Self {
        self.enable_prefix = value;
        self
    }
    pub fn labels(mut self, value: Patch<Vec<String>>) -> Self {
        self.labels = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SnippetBaseModel> {
        Ok(SnippetBaseModel {
            description: self.description,
            enable_prefix: self.enable_prefix,
            labels: self.labels,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SnippetBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SnippetBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for SnippetBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SnippetBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.setup.snippet.SnippetCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SnippetCreateModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "enable_prefix", default)]
    pub enable_prefix: Patch<bool>,
    #[serde(rename = "labels", default)]
    pub labels: Patch<Vec<String>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SnippetCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["description", "enable_prefix", "labels", "name"];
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
        if !self.enable_prefix.is_unset() {
            map.serialize_entry("enable_prefix", &self.enable_prefix)?;
        }
        if !self.labels.is_unset() {
            map.serialize_entry("labels", &self.labels)?;
        }
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SnippetCreateModel {
    pub fn builder() -> SnippetCreateModelBuilder {
        <SnippetCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SnippetCreateModelBuilder {
    description: Patch<String>,
    enable_prefix: Patch<bool>,
    labels: Patch<Vec<String>>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl SnippetCreateModelBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn enable_prefix(mut self, value: Patch<bool>) -> Self {
        self.enable_prefix = value;
        self
    }
    pub fn labels(mut self, value: Patch<Vec<String>>) -> Self {
        self.labels = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SnippetCreateModel> {
        Ok(SnippetCreateModel {
            description: self.description,
            enable_prefix: self.enable_prefix,
            labels: self.labels,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SnippetCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SnippetCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for SnippetCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SnippetCreateModel([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.setup.snippet.SnippetResponseModel.type`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SnippetResponseModelType {
    Predefined,
    Custom,
    Readonly,
    Unknown(String),
}
impl SnippetResponseModelType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Predefined => "predefined",
            Self::Custom => "custom",
            Self::Readonly => "readonly",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for SnippetResponseModelType {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for SnippetResponseModelType {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "predefined" => Self::Predefined,
            "custom" => Self::Custom,
            "readonly" => Self::Readonly,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for SnippetResponseModelType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SnippetResponseModelType([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.setup.snippet.SnippetResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SnippetResponseModel {
    #[serde(rename = "created_in", default)]
    pub created_in: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "display_name", default)]
    pub display_name: Patch<String>,
    #[serde(rename = "enable_prefix", default)]
    pub enable_prefix: Patch<bool>,
    #[serde(rename = "folders", default)]
    pub folders: Patch<Vec<FolderReference>>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "labels", default)]
    pub labels: Patch<Vec<String>>,
    #[serde(rename = "last_update", default)]
    pub last_update: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "shared_in", default)]
    pub shared_in: Patch<String>,
    #[serde(rename = "type", default)]
    pub r#type: Patch<SnippetResponseModelType>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SnippetResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "created_in",
            "description",
            "display_name",
            "enable_prefix",
            "folders",
            "id",
            "labels",
            "last_update",
            "name",
            "shared_in",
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
        if !self.created_in.is_unset() {
            map.serialize_entry("created_in", &self.created_in)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.display_name.is_unset() {
            map.serialize_entry("display_name", &self.display_name)?;
        }
        if !self.enable_prefix.is_unset() {
            map.serialize_entry("enable_prefix", &self.enable_prefix)?;
        }
        if !self.folders.is_unset() {
            map.serialize_entry("folders", &self.folders)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.labels.is_unset() {
            map.serialize_entry("labels", &self.labels)?;
        }
        if !self.last_update.is_unset() {
            map.serialize_entry("last_update", &self.last_update)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.shared_in.is_unset() {
            map.serialize_entry("shared_in", &self.shared_in)?;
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
impl SnippetResponseModel {
    pub fn builder() -> SnippetResponseModelBuilder {
        <SnippetResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SnippetResponseModelBuilder {
    created_in: Patch<String>,
    description: Patch<String>,
    display_name: Patch<String>,
    enable_prefix: Patch<bool>,
    folders: Patch<Vec<FolderReference>>,
    id: Option<String>,
    labels: Patch<Vec<String>>,
    last_update: Patch<String>,
    name: Option<String>,
    shared_in: Patch<String>,
    r#type: Patch<SnippetResponseModelType>,
    extensions: Extensions<JsonValue>,
}
impl SnippetResponseModelBuilder {
    pub fn created_in(mut self, value: Patch<String>) -> Self {
        self.created_in = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn display_name(mut self, value: Patch<String>) -> Self {
        self.display_name = value;
        self
    }
    pub fn enable_prefix(mut self, value: Patch<bool>) -> Self {
        self.enable_prefix = value;
        self
    }
    pub fn folders(mut self, value: Patch<Vec<FolderReference>>) -> Self {
        self.folders = value;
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
    pub fn last_update(mut self, value: Patch<String>) -> Self {
        self.last_update = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn shared_in(mut self, value: Patch<String>) -> Self {
        self.shared_in = value;
        self
    }
    pub fn r#type(mut self, value: Patch<SnippetResponseModelType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SnippetResponseModel> {
        Ok(SnippetResponseModel {
            created_in: self.created_in,
            description: self.description,
            display_name: self.display_name,
            enable_prefix: self.enable_prefix,
            folders: self.folders,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            labels: self.labels,
            last_update: self.last_update,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            shared_in: self.shared_in,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SnippetResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SnippetResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for SnippetResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SnippetResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.setup.snippet.SnippetUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SnippetUpdateModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "enable_prefix", default)]
    pub enable_prefix: Patch<bool>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "labels", default)]
    pub labels: Patch<Vec<String>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SnippetUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["description", "enable_prefix", "id", "labels", "name"];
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
        if !self.enable_prefix.is_unset() {
            map.serialize_entry("enable_prefix", &self.enable_prefix)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.labels.is_unset() {
            map.serialize_entry("labels", &self.labels)?;
        }
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SnippetUpdateModel {
    pub fn builder() -> SnippetUpdateModelBuilder {
        <SnippetUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SnippetUpdateModelBuilder {
    description: Patch<String>,
    enable_prefix: Patch<bool>,
    id: Option<String>,
    labels: Patch<Vec<String>>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl SnippetUpdateModelBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn enable_prefix(mut self, value: Patch<bool>) -> Self {
        self.enable_prefix = value;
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
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SnippetUpdateModel> {
        Ok(SnippetUpdateModel {
            description: self.description,
            enable_prefix: self.enable_prefix,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            labels: self.labels,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SnippetUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SnippetUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for SnippetUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SnippetUpdateModel([REDACTED])")
    }
}
