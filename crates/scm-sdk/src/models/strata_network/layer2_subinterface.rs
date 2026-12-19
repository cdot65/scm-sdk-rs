//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.network.layer2_subinterface`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.layer2_subinterface.Layer2SubinterfaceBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct Layer2SubinterfaceBaseModel {
    #[serde(rename = "comment", default)]
    pub comment: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "parent_interface", default)]
    pub parent_interface: Patch<String>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "vlan_tag")]
    pub vlan_tag: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for Layer2SubinterfaceBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "comment",
            "device",
            "folder",
            "name",
            "parent_interface",
            "snippet",
            "vlan_tag",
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
        if !self.comment.is_unset() {
            map.serialize_entry("comment", &self.comment)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.parent_interface.is_unset() {
            map.serialize_entry("parent_interface", &self.parent_interface)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        map.serialize_entry("vlan_tag", &self.vlan_tag)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl Layer2SubinterfaceBaseModel {
    pub fn builder() -> Layer2SubinterfaceBaseModelBuilder {
        <Layer2SubinterfaceBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct Layer2SubinterfaceBaseModelBuilder {
    comment: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    name: Option<String>,
    parent_interface: Patch<String>,
    snippet: Patch<String>,
    vlan_tag: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl Layer2SubinterfaceBaseModelBuilder {
    pub fn comment(mut self, value: Patch<String>) -> Self {
        self.comment = value;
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
    pub fn parent_interface(mut self, value: Patch<String>) -> Self {
        self.parent_interface = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn vlan_tag(mut self, value: String) -> Self {
        self.vlan_tag = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<Layer2SubinterfaceBaseModel> {
        Ok(Layer2SubinterfaceBaseModel {
            comment: self.comment,
            device: self.device,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            parent_interface: self.parent_interface,
            snippet: self.snippet,
            vlan_tag: self
                .vlan_tag
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for Layer2SubinterfaceBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Layer2SubinterfaceBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for Layer2SubinterfaceBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Layer2SubinterfaceBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.layer2_subinterface.Layer2SubinterfaceCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct Layer2SubinterfaceCreateModel {
    #[serde(rename = "comment", default)]
    pub comment: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "parent_interface", default)]
    pub parent_interface: Patch<String>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "vlan_tag")]
    pub vlan_tag: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for Layer2SubinterfaceCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "comment",
            "device",
            "folder",
            "name",
            "parent_interface",
            "snippet",
            "vlan_tag",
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
        if !self.comment.is_unset() {
            map.serialize_entry("comment", &self.comment)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.parent_interface.is_unset() {
            map.serialize_entry("parent_interface", &self.parent_interface)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        map.serialize_entry("vlan_tag", &self.vlan_tag)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl Layer2SubinterfaceCreateModel {
    pub fn builder() -> Layer2SubinterfaceCreateModelBuilder {
        <Layer2SubinterfaceCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct Layer2SubinterfaceCreateModelBuilder {
    comment: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    name: Option<String>,
    parent_interface: Patch<String>,
    snippet: Patch<String>,
    vlan_tag: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl Layer2SubinterfaceCreateModelBuilder {
    pub fn comment(mut self, value: Patch<String>) -> Self {
        self.comment = value;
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
    pub fn parent_interface(mut self, value: Patch<String>) -> Self {
        self.parent_interface = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn vlan_tag(mut self, value: String) -> Self {
        self.vlan_tag = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<Layer2SubinterfaceCreateModel> {
        Ok(Layer2SubinterfaceCreateModel {
            comment: self.comment,
            device: self.device,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            parent_interface: self.parent_interface,
            snippet: self.snippet,
            vlan_tag: self
                .vlan_tag
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for Layer2SubinterfaceCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Layer2SubinterfaceCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for Layer2SubinterfaceCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Layer2SubinterfaceCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.layer2_subinterface.Layer2SubinterfaceResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct Layer2SubinterfaceResponseModel {
    #[serde(rename = "comment", default)]
    pub comment: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "parent_interface", default)]
    pub parent_interface: Patch<String>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "vlan_tag")]
    pub vlan_tag: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for Layer2SubinterfaceResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "comment",
            "device",
            "folder",
            "id",
            "name",
            "parent_interface",
            "snippet",
            "vlan_tag",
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
        if !self.comment.is_unset() {
            map.serialize_entry("comment", &self.comment)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        if !self.parent_interface.is_unset() {
            map.serialize_entry("parent_interface", &self.parent_interface)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        map.serialize_entry("vlan_tag", &self.vlan_tag)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl Layer2SubinterfaceResponseModel {
    pub fn builder() -> Layer2SubinterfaceResponseModelBuilder {
        <Layer2SubinterfaceResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct Layer2SubinterfaceResponseModelBuilder {
    comment: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    parent_interface: Patch<String>,
    snippet: Patch<String>,
    vlan_tag: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl Layer2SubinterfaceResponseModelBuilder {
    pub fn comment(mut self, value: Patch<String>) -> Self {
        self.comment = value;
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
    pub fn parent_interface(mut self, value: Patch<String>) -> Self {
        self.parent_interface = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn vlan_tag(mut self, value: String) -> Self {
        self.vlan_tag = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<Layer2SubinterfaceResponseModel> {
        Ok(Layer2SubinterfaceResponseModel {
            comment: self.comment,
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            parent_interface: self.parent_interface,
            snippet: self.snippet,
            vlan_tag: self
                .vlan_tag
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for Layer2SubinterfaceResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Layer2SubinterfaceResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for Layer2SubinterfaceResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Layer2SubinterfaceResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.layer2_subinterface.Layer2SubinterfaceUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct Layer2SubinterfaceUpdateModel {
    #[serde(rename = "comment", default)]
    pub comment: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "parent_interface", default)]
    pub parent_interface: Patch<String>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "vlan_tag")]
    pub vlan_tag: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for Layer2SubinterfaceUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "comment",
            "device",
            "folder",
            "id",
            "name",
            "parent_interface",
            "snippet",
            "vlan_tag",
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
        if !self.comment.is_unset() {
            map.serialize_entry("comment", &self.comment)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        if !self.parent_interface.is_unset() {
            map.serialize_entry("parent_interface", &self.parent_interface)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        map.serialize_entry("vlan_tag", &self.vlan_tag)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl Layer2SubinterfaceUpdateModel {
    pub fn builder() -> Layer2SubinterfaceUpdateModelBuilder {
        <Layer2SubinterfaceUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct Layer2SubinterfaceUpdateModelBuilder {
    comment: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    parent_interface: Patch<String>,
    snippet: Patch<String>,
    vlan_tag: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl Layer2SubinterfaceUpdateModelBuilder {
    pub fn comment(mut self, value: Patch<String>) -> Self {
        self.comment = value;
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
    pub fn parent_interface(mut self, value: Patch<String>) -> Self {
        self.parent_interface = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn vlan_tag(mut self, value: String) -> Self {
        self.vlan_tag = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<Layer2SubinterfaceUpdateModel> {
        Ok(Layer2SubinterfaceUpdateModel {
            comment: self.comment,
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            parent_interface: self.parent_interface,
            snippet: self.snippet,
            vlan_tag: self
                .vlan_tag
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for Layer2SubinterfaceUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Layer2SubinterfaceUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for Layer2SubinterfaceUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Layer2SubinterfaceUpdateModel([REDACTED])")
    }
}
