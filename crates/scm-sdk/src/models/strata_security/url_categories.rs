//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.security.url_categories`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.security.url_categories.URLCategoriesListTypeEnum`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum URLCategoriesListTypeEnum {
    UrlList,
    CategoryMatch,
    Unknown(String),
}
impl URLCategoriesListTypeEnum {
    pub fn as_str(&self) -> &str {
        match self {
            Self::UrlList => "URL List",
            Self::CategoryMatch => "Category Match",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for URLCategoriesListTypeEnum {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for URLCategoriesListTypeEnum {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "URL List" => Self::UrlList,
            "Category Match" => Self::CategoryMatch,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for URLCategoriesListTypeEnum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("URLCategoriesListTypeEnum([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.url_categories.URLCategoriesBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct URLCategoriesBaseModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "list", default)]
    pub list: Optional<Vec<String>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "type", default)]
    pub r#type: Patch<URLCategoriesListTypeEnum>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for URLCategoriesBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device",
            "folder",
            "list",
            "name",
            "snippet",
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
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.list.is_unset() {
            map.serialize_entry("list", &self.list)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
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
impl URLCategoriesBaseModel {
    pub fn builder() -> URLCategoriesBaseModelBuilder {
        <URLCategoriesBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct URLCategoriesBaseModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    list: Optional<Vec<String>>,
    name: Option<String>,
    snippet: Patch<String>,
    r#type: Patch<URLCategoriesListTypeEnum>,
    extensions: Extensions<JsonValue>,
}
impl URLCategoriesBaseModelBuilder {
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
    pub fn list(mut self, value: Optional<Vec<String>>) -> Self {
        self.list = value;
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
    pub fn r#type(mut self, value: Patch<URLCategoriesListTypeEnum>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<URLCategoriesBaseModel> {
        Ok(URLCategoriesBaseModel {
            description: self.description,
            device: self.device,
            folder: self.folder,
            list: self.list,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for URLCategoriesBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("URLCategoriesBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for URLCategoriesBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("URLCategoriesBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.url_categories.URLCategoriesCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct URLCategoriesCreateModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "list", default)]
    pub list: Optional<Vec<String>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "type", default)]
    pub r#type: Patch<URLCategoriesListTypeEnum>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for URLCategoriesCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device",
            "folder",
            "list",
            "name",
            "snippet",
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
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.list.is_unset() {
            map.serialize_entry("list", &self.list)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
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
impl URLCategoriesCreateModel {
    pub fn builder() -> URLCategoriesCreateModelBuilder {
        <URLCategoriesCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct URLCategoriesCreateModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    list: Optional<Vec<String>>,
    name: Option<String>,
    snippet: Patch<String>,
    r#type: Patch<URLCategoriesListTypeEnum>,
    extensions: Extensions<JsonValue>,
}
impl URLCategoriesCreateModelBuilder {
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
    pub fn list(mut self, value: Optional<Vec<String>>) -> Self {
        self.list = value;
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
    pub fn r#type(mut self, value: Patch<URLCategoriesListTypeEnum>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<URLCategoriesCreateModel> {
        Ok(URLCategoriesCreateModel {
            description: self.description,
            device: self.device,
            folder: self.folder,
            list: self.list,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for URLCategoriesCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("URLCategoriesCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for URLCategoriesCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("URLCategoriesCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.url_categories.URLCategoriesResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct URLCategoriesResponseModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "list", default)]
    pub list: Optional<Vec<String>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "type", default)]
    pub r#type: Patch<URLCategoriesListTypeEnum>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for URLCategoriesResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device",
            "folder",
            "id",
            "list",
            "name",
            "snippet",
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
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.list.is_unset() {
            map.serialize_entry("list", &self.list)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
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
impl URLCategoriesResponseModel {
    pub fn builder() -> URLCategoriesResponseModelBuilder {
        <URLCategoriesResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct URLCategoriesResponseModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    list: Optional<Vec<String>>,
    name: Option<String>,
    snippet: Patch<String>,
    r#type: Patch<URLCategoriesListTypeEnum>,
    extensions: Extensions<JsonValue>,
}
impl URLCategoriesResponseModelBuilder {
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
    pub fn list(mut self, value: Optional<Vec<String>>) -> Self {
        self.list = value;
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
    pub fn r#type(mut self, value: Patch<URLCategoriesListTypeEnum>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<URLCategoriesResponseModel> {
        Ok(URLCategoriesResponseModel {
            description: self.description,
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            list: self.list,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for URLCategoriesResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("URLCategoriesResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for URLCategoriesResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("URLCategoriesResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.url_categories.URLCategoriesUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct URLCategoriesUpdateModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "list", default)]
    pub list: Optional<Vec<String>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "type", default)]
    pub r#type: Patch<URLCategoriesListTypeEnum>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for URLCategoriesUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device",
            "folder",
            "id",
            "list",
            "name",
            "snippet",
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
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.list.is_unset() {
            map.serialize_entry("list", &self.list)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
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
impl URLCategoriesUpdateModel {
    pub fn builder() -> URLCategoriesUpdateModelBuilder {
        <URLCategoriesUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct URLCategoriesUpdateModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    list: Optional<Vec<String>>,
    name: Option<String>,
    snippet: Patch<String>,
    r#type: Patch<URLCategoriesListTypeEnum>,
    extensions: Extensions<JsonValue>,
}
impl URLCategoriesUpdateModelBuilder {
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
    pub fn list(mut self, value: Optional<Vec<String>>) -> Self {
        self.list = value;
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
    pub fn r#type(mut self, value: Patch<URLCategoriesListTypeEnum>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<URLCategoriesUpdateModel> {
        Ok(URLCategoriesUpdateModel {
            description: self.description,
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            list: self.list,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for URLCategoriesUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("URLCategoriesUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for URLCategoriesUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("URLCategoriesUpdateModel([REDACTED])")
    }
}
