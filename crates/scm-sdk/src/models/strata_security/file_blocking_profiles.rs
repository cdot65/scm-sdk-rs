//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.security.file_blocking_profiles`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.security.file_blocking_profiles.FileBlockingAction`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum FileBlockingAction {
    Alert,
    Block,
    Continue,
    Unknown(String),
}
impl FileBlockingAction {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Alert => "alert",
            Self::Block => "block",
            Self::Continue => "continue",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for FileBlockingAction {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for FileBlockingAction {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "alert" => Self::Alert,
            "block" => Self::Block,
            "continue" => Self::Continue,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for FileBlockingAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FileBlockingAction([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.security.file_blocking_profiles.FileBlockingDirection`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum FileBlockingDirection {
    Download,
    Upload,
    Both,
    Unknown(String),
}
impl FileBlockingDirection {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Download => "download",
            Self::Upload => "upload",
            Self::Both => "both",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for FileBlockingDirection {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for FileBlockingDirection {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "download" => Self::Download,
            "upload" => Self::Upload,
            "both" => Self::Both,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for FileBlockingDirection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FileBlockingDirection([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.file_blocking_profiles.FileBlockingProfileBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct FileBlockingProfileBaseModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "rules", default)]
    pub rules: Patch<Vec<FileBlockingRule>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for FileBlockingProfileBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device",
            "folder",
            "name",
            "rules",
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
        map.serialize_entry("name", &self.name)?;
        if !self.rules.is_unset() {
            map.serialize_entry("rules", &self.rules)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl FileBlockingProfileBaseModel {
    pub fn builder() -> FileBlockingProfileBaseModelBuilder {
        <FileBlockingProfileBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct FileBlockingProfileBaseModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    name: Option<String>,
    rules: Patch<Vec<FileBlockingRule>>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl FileBlockingProfileBaseModelBuilder {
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
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn rules(mut self, value: Patch<Vec<FileBlockingRule>>) -> Self {
        self.rules = value;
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
    pub fn build(self) -> crate::Result<FileBlockingProfileBaseModel> {
        Ok(FileBlockingProfileBaseModel {
            description: self.description,
            device: self.device,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rules: self.rules,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for FileBlockingProfileBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FileBlockingProfileBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for FileBlockingProfileBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FileBlockingProfileBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.file_blocking_profiles.FileBlockingProfileCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct FileBlockingProfileCreateModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "rules", default)]
    pub rules: Patch<Vec<FileBlockingRule>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for FileBlockingProfileCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device",
            "folder",
            "name",
            "rules",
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
        map.serialize_entry("name", &self.name)?;
        if !self.rules.is_unset() {
            map.serialize_entry("rules", &self.rules)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl FileBlockingProfileCreateModel {
    pub fn builder() -> FileBlockingProfileCreateModelBuilder {
        <FileBlockingProfileCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct FileBlockingProfileCreateModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    name: Option<String>,
    rules: Patch<Vec<FileBlockingRule>>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl FileBlockingProfileCreateModelBuilder {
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
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn rules(mut self, value: Patch<Vec<FileBlockingRule>>) -> Self {
        self.rules = value;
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
    pub fn build(self) -> crate::Result<FileBlockingProfileCreateModel> {
        Ok(FileBlockingProfileCreateModel {
            description: self.description,
            device: self.device,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rules: self.rules,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for FileBlockingProfileCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FileBlockingProfileCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for FileBlockingProfileCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FileBlockingProfileCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.file_blocking_profiles.FileBlockingProfileResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct FileBlockingProfileResponseModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "rules", default)]
    pub rules: Patch<Vec<FileBlockingRule>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for FileBlockingProfileResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device",
            "folder",
            "id",
            "name",
            "rules",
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
        map.serialize_entry("name", &self.name)?;
        if !self.rules.is_unset() {
            map.serialize_entry("rules", &self.rules)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl FileBlockingProfileResponseModel {
    pub fn builder() -> FileBlockingProfileResponseModelBuilder {
        <FileBlockingProfileResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct FileBlockingProfileResponseModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    rules: Patch<Vec<FileBlockingRule>>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl FileBlockingProfileResponseModelBuilder {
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
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn rules(mut self, value: Patch<Vec<FileBlockingRule>>) -> Self {
        self.rules = value;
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
    pub fn build(self) -> crate::Result<FileBlockingProfileResponseModel> {
        Ok(FileBlockingProfileResponseModel {
            description: self.description,
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rules: self.rules,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for FileBlockingProfileResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FileBlockingProfileResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for FileBlockingProfileResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FileBlockingProfileResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.file_blocking_profiles.FileBlockingProfileUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct FileBlockingProfileUpdateModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "rules", default)]
    pub rules: Patch<Vec<FileBlockingRule>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for FileBlockingProfileUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device",
            "folder",
            "id",
            "name",
            "rules",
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
        map.serialize_entry("name", &self.name)?;
        if !self.rules.is_unset() {
            map.serialize_entry("rules", &self.rules)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl FileBlockingProfileUpdateModel {
    pub fn builder() -> FileBlockingProfileUpdateModelBuilder {
        <FileBlockingProfileUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct FileBlockingProfileUpdateModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    rules: Patch<Vec<FileBlockingRule>>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl FileBlockingProfileUpdateModelBuilder {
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
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn rules(mut self, value: Patch<Vec<FileBlockingRule>>) -> Self {
        self.rules = value;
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
    pub fn build(self) -> crate::Result<FileBlockingProfileUpdateModel> {
        Ok(FileBlockingProfileUpdateModel {
            description: self.description,
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rules: self.rules,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for FileBlockingProfileUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FileBlockingProfileUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for FileBlockingProfileUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FileBlockingProfileUpdateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.file_blocking_profiles.FileBlockingRule`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct FileBlockingRule {
    #[serde(rename = "action", default)]
    pub action: Optional<FileBlockingAction>,
    #[serde(rename = "application", default)]
    pub application: Optional<Vec<String>>,
    #[serde(rename = "direction", default)]
    pub direction: Optional<FileBlockingDirection>,
    #[serde(rename = "file_type", default)]
    pub file_type: Optional<Vec<String>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for FileBlockingRule {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["action", "application", "direction", "file_type", "name"];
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
        if !self.action.is_unset() {
            map.serialize_entry("action", &self.action)?;
        }
        if !self.application.is_unset() {
            map.serialize_entry("application", &self.application)?;
        }
        if !self.direction.is_unset() {
            map.serialize_entry("direction", &self.direction)?;
        }
        if !self.file_type.is_unset() {
            map.serialize_entry("file_type", &self.file_type)?;
        }
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl FileBlockingRule {
    pub fn builder() -> FileBlockingRuleBuilder {
        <FileBlockingRuleBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct FileBlockingRuleBuilder {
    action: Optional<FileBlockingAction>,
    application: Optional<Vec<String>>,
    direction: Optional<FileBlockingDirection>,
    file_type: Optional<Vec<String>>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl FileBlockingRuleBuilder {
    pub fn action(mut self, value: Optional<FileBlockingAction>) -> Self {
        self.action = value;
        self
    }
    pub fn application(mut self, value: Optional<Vec<String>>) -> Self {
        self.application = value;
        self
    }
    pub fn direction(mut self, value: Optional<FileBlockingDirection>) -> Self {
        self.direction = value;
        self
    }
    pub fn file_type(mut self, value: Optional<Vec<String>>) -> Self {
        self.file_type = value;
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
    pub fn build(self) -> crate::Result<FileBlockingRule> {
        Ok(FileBlockingRule {
            action: self.action,
            application: self.application,
            direction: self.direction,
            file_type: self.file_type,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for FileBlockingRuleBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FileBlockingRuleBuilder([REDACTED])")
    }
}
impl fmt::Debug for FileBlockingRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FileBlockingRule([REDACTED])")
    }
}
