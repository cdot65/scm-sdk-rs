//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.setup.folder`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.setup.folder.FolderBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct FolderBaseModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device_only", default)]
    pub device_only: Patch<bool>,
    #[serde(rename = "display_name", default)]
    pub display_name: Patch<String>,
    #[serde(rename = "labels", default)]
    pub labels: Patch<Vec<String>>,
    #[serde(rename = "model", default)]
    pub model: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "parent")]
    pub parent: String,
    #[serde(rename = "serial_number", default)]
    pub serial_number: Patch<String>,
    #[serde(rename = "snippets", default)]
    pub snippets: Patch<Vec<String>>,
    #[serde(rename = "type", default)]
    pub r#type: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for FolderBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device_only",
            "display_name",
            "labels",
            "model",
            "name",
            "parent",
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
        if !self.labels.is_unset() {
            map.serialize_entry("labels", &self.labels)?;
        }
        if !self.model.is_unset() {
            map.serialize_entry("model", &self.model)?;
        }
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("parent", &self.parent)?;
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
impl FolderBaseModel {
    pub fn builder() -> FolderBaseModelBuilder {
        <FolderBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct FolderBaseModelBuilder {
    description: Patch<String>,
    device_only: Patch<bool>,
    display_name: Patch<String>,
    labels: Patch<Vec<String>>,
    model: Patch<String>,
    name: Option<String>,
    parent: Option<String>,
    serial_number: Patch<String>,
    snippets: Patch<Vec<String>>,
    r#type: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl FolderBaseModelBuilder {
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
    pub fn labels(mut self, value: Patch<Vec<String>>) -> Self {
        self.labels = value;
        self
    }
    pub fn model(mut self, value: Patch<String>) -> Self {
        self.model = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn parent(mut self, value: String) -> Self {
        self.parent = Some(value);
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
    pub fn build(self) -> crate::Result<FolderBaseModel> {
        Ok(FolderBaseModel {
            description: self.description,
            device_only: self.device_only,
            display_name: self.display_name,
            labels: self.labels,
            model: self.model,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            parent: self
                .parent
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            serial_number: self.serial_number,
            snippets: self.snippets,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for FolderBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FolderBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for FolderBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FolderBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.setup.folder.FolderCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct FolderCreateModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device_only", default)]
    pub device_only: Patch<bool>,
    #[serde(rename = "display_name", default)]
    pub display_name: Patch<String>,
    #[serde(rename = "labels", default)]
    pub labels: Patch<Vec<String>>,
    #[serde(rename = "model", default)]
    pub model: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "parent")]
    pub parent: String,
    #[serde(rename = "serial_number", default)]
    pub serial_number: Patch<String>,
    #[serde(rename = "snippets", default)]
    pub snippets: Patch<Vec<String>>,
    #[serde(rename = "type", default)]
    pub r#type: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for FolderCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device_only",
            "display_name",
            "labels",
            "model",
            "name",
            "parent",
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
        if !self.labels.is_unset() {
            map.serialize_entry("labels", &self.labels)?;
        }
        if !self.model.is_unset() {
            map.serialize_entry("model", &self.model)?;
        }
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("parent", &self.parent)?;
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
impl FolderCreateModel {
    pub fn builder() -> FolderCreateModelBuilder {
        <FolderCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct FolderCreateModelBuilder {
    description: Patch<String>,
    device_only: Patch<bool>,
    display_name: Patch<String>,
    labels: Patch<Vec<String>>,
    model: Patch<String>,
    name: Option<String>,
    parent: Option<String>,
    serial_number: Patch<String>,
    snippets: Patch<Vec<String>>,
    r#type: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl FolderCreateModelBuilder {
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
    pub fn labels(mut self, value: Patch<Vec<String>>) -> Self {
        self.labels = value;
        self
    }
    pub fn model(mut self, value: Patch<String>) -> Self {
        self.model = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn parent(mut self, value: String) -> Self {
        self.parent = Some(value);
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
    pub fn build(self) -> crate::Result<FolderCreateModel> {
        Ok(FolderCreateModel {
            description: self.description,
            device_only: self.device_only,
            display_name: self.display_name,
            labels: self.labels,
            model: self.model,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            parent: self
                .parent
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            serial_number: self.serial_number,
            snippets: self.snippets,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for FolderCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FolderCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for FolderCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FolderCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.setup.folder.FolderResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct FolderResponseModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device_only", default)]
    pub device_only: Patch<bool>,
    #[serde(rename = "display_name", default)]
    pub display_name: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "labels", default)]
    pub labels: Patch<Vec<String>>,
    #[serde(rename = "model", default)]
    pub model: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "parent")]
    pub parent: String,
    #[serde(rename = "serial_number", default)]
    pub serial_number: Patch<String>,
    #[serde(rename = "snippets", default)]
    pub snippets: Patch<Vec<String>>,
    #[serde(rename = "type", default)]
    pub r#type: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for FolderResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device_only",
            "display_name",
            "id",
            "labels",
            "model",
            "name",
            "parent",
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
        map.serialize_entry("id", &self.id)?;
        if !self.labels.is_unset() {
            map.serialize_entry("labels", &self.labels)?;
        }
        if !self.model.is_unset() {
            map.serialize_entry("model", &self.model)?;
        }
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("parent", &self.parent)?;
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
impl FolderResponseModel {
    pub fn builder() -> FolderResponseModelBuilder {
        <FolderResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct FolderResponseModelBuilder {
    description: Patch<String>,
    device_only: Patch<bool>,
    display_name: Patch<String>,
    id: Option<String>,
    labels: Patch<Vec<String>>,
    model: Patch<String>,
    name: Option<String>,
    parent: Option<String>,
    serial_number: Patch<String>,
    snippets: Patch<Vec<String>>,
    r#type: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl FolderResponseModelBuilder {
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
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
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
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn parent(mut self, value: String) -> Self {
        self.parent = Some(value);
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
    pub fn build(self) -> crate::Result<FolderResponseModel> {
        Ok(FolderResponseModel {
            description: self.description,
            device_only: self.device_only,
            display_name: self.display_name,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            labels: self.labels,
            model: self.model,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            parent: self
                .parent
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            serial_number: self.serial_number,
            snippets: self.snippets,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for FolderResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FolderResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for FolderResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FolderResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.setup.folder.FolderUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct FolderUpdateModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device_only", default)]
    pub device_only: Patch<bool>,
    #[serde(rename = "display_name", default)]
    pub display_name: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "labels", default)]
    pub labels: Patch<Vec<String>>,
    #[serde(rename = "model", default)]
    pub model: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "parent")]
    pub parent: String,
    #[serde(rename = "serial_number", default)]
    pub serial_number: Patch<String>,
    #[serde(rename = "snippets", default)]
    pub snippets: Patch<Vec<String>>,
    #[serde(rename = "type", default)]
    pub r#type: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for FolderUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device_only",
            "display_name",
            "id",
            "labels",
            "model",
            "name",
            "parent",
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
        map.serialize_entry("id", &self.id)?;
        if !self.labels.is_unset() {
            map.serialize_entry("labels", &self.labels)?;
        }
        if !self.model.is_unset() {
            map.serialize_entry("model", &self.model)?;
        }
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("parent", &self.parent)?;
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
impl FolderUpdateModel {
    pub fn builder() -> FolderUpdateModelBuilder {
        <FolderUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct FolderUpdateModelBuilder {
    description: Patch<String>,
    device_only: Patch<bool>,
    display_name: Patch<String>,
    id: Option<String>,
    labels: Patch<Vec<String>>,
    model: Patch<String>,
    name: Option<String>,
    parent: Option<String>,
    serial_number: Patch<String>,
    snippets: Patch<Vec<String>>,
    r#type: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl FolderUpdateModelBuilder {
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
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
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
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn parent(mut self, value: String) -> Self {
        self.parent = Some(value);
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
    pub fn build(self) -> crate::Result<FolderUpdateModel> {
        Ok(FolderUpdateModel {
            description: self.description,
            device_only: self.device_only,
            display_name: self.display_name,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            labels: self.labels,
            model: self.model,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            parent: self
                .parent
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            serial_number: self.serial_number,
            snippets: self.snippets,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for FolderUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FolderUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for FolderUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FolderUpdateModel([REDACTED])")
    }
}
