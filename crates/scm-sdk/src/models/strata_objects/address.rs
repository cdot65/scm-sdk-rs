//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.objects.address`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.address.AddressBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AddressBaseModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "fqdn", default)]
    pub fqdn: Patch<String>,
    #[serde(rename = "ip_netmask", default)]
    pub ip_netmask: Patch<String>,
    #[serde(rename = "ip_range", default)]
    pub ip_range: Patch<String>,
    #[serde(rename = "ip_wildcard", default)]
    pub ip_wildcard: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "tag", default)]
    pub tag: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AddressBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device",
            "folder",
            "fqdn",
            "ip_netmask",
            "ip_range",
            "ip_wildcard",
            "name",
            "snippet",
            "tag",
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
        if !self.fqdn.is_unset() {
            map.serialize_entry("fqdn", &self.fqdn)?;
        }
        if !self.ip_netmask.is_unset() {
            map.serialize_entry("ip_netmask", &self.ip_netmask)?;
        }
        if !self.ip_range.is_unset() {
            map.serialize_entry("ip_range", &self.ip_range)?;
        }
        if !self.ip_wildcard.is_unset() {
            map.serialize_entry("ip_wildcard", &self.ip_wildcard)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.tag.is_unset() {
            map.serialize_entry("tag", &self.tag)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AddressBaseModel {
    pub fn builder() -> AddressBaseModelBuilder {
        <AddressBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AddressBaseModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    fqdn: Patch<String>,
    ip_netmask: Patch<String>,
    ip_range: Patch<String>,
    ip_wildcard: Patch<String>,
    name: Option<String>,
    snippet: Patch<String>,
    tag: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl AddressBaseModelBuilder {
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
    pub fn fqdn(mut self, value: Patch<String>) -> Self {
        self.fqdn = value;
        self
    }
    pub fn ip_netmask(mut self, value: Patch<String>) -> Self {
        self.ip_netmask = value;
        self
    }
    pub fn ip_range(mut self, value: Patch<String>) -> Self {
        self.ip_range = value;
        self
    }
    pub fn ip_wildcard(mut self, value: Patch<String>) -> Self {
        self.ip_wildcard = value;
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
    pub fn tag(mut self, value: Patch<Vec<String>>) -> Self {
        self.tag = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AddressBaseModel> {
        Ok(AddressBaseModel {
            description: self.description,
            device: self.device,
            folder: self.folder,
            fqdn: self.fqdn,
            ip_netmask: self.ip_netmask,
            ip_range: self.ip_range,
            ip_wildcard: self.ip_wildcard,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            tag: self.tag,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AddressBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AddressBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AddressBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AddressBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.address.AddressCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AddressCreateModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "fqdn", default)]
    pub fqdn: Patch<String>,
    #[serde(rename = "ip_netmask", default)]
    pub ip_netmask: Patch<String>,
    #[serde(rename = "ip_range", default)]
    pub ip_range: Patch<String>,
    #[serde(rename = "ip_wildcard", default)]
    pub ip_wildcard: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "tag", default)]
    pub tag: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AddressCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device",
            "folder",
            "fqdn",
            "ip_netmask",
            "ip_range",
            "ip_wildcard",
            "name",
            "snippet",
            "tag",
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
        if !self.fqdn.is_unset() {
            map.serialize_entry("fqdn", &self.fqdn)?;
        }
        if !self.ip_netmask.is_unset() {
            map.serialize_entry("ip_netmask", &self.ip_netmask)?;
        }
        if !self.ip_range.is_unset() {
            map.serialize_entry("ip_range", &self.ip_range)?;
        }
        if !self.ip_wildcard.is_unset() {
            map.serialize_entry("ip_wildcard", &self.ip_wildcard)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.tag.is_unset() {
            map.serialize_entry("tag", &self.tag)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AddressCreateModel {
    pub fn builder() -> AddressCreateModelBuilder {
        <AddressCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AddressCreateModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    fqdn: Patch<String>,
    ip_netmask: Patch<String>,
    ip_range: Patch<String>,
    ip_wildcard: Patch<String>,
    name: Option<String>,
    snippet: Patch<String>,
    tag: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl AddressCreateModelBuilder {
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
    pub fn fqdn(mut self, value: Patch<String>) -> Self {
        self.fqdn = value;
        self
    }
    pub fn ip_netmask(mut self, value: Patch<String>) -> Self {
        self.ip_netmask = value;
        self
    }
    pub fn ip_range(mut self, value: Patch<String>) -> Self {
        self.ip_range = value;
        self
    }
    pub fn ip_wildcard(mut self, value: Patch<String>) -> Self {
        self.ip_wildcard = value;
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
    pub fn tag(mut self, value: Patch<Vec<String>>) -> Self {
        self.tag = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AddressCreateModel> {
        Ok(AddressCreateModel {
            description: self.description,
            device: self.device,
            folder: self.folder,
            fqdn: self.fqdn,
            ip_netmask: self.ip_netmask,
            ip_range: self.ip_range,
            ip_wildcard: self.ip_wildcard,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            tag: self.tag,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AddressCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AddressCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AddressCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AddressCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.address.AddressResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AddressResponseModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "fqdn", default)]
    pub fqdn: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "ip_netmask", default)]
    pub ip_netmask: Patch<String>,
    #[serde(rename = "ip_range", default)]
    pub ip_range: Patch<String>,
    #[serde(rename = "ip_wildcard", default)]
    pub ip_wildcard: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "tag", default)]
    pub tag: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AddressResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device",
            "folder",
            "fqdn",
            "id",
            "ip_netmask",
            "ip_range",
            "ip_wildcard",
            "name",
            "snippet",
            "tag",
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
        if !self.fqdn.is_unset() {
            map.serialize_entry("fqdn", &self.fqdn)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.ip_netmask.is_unset() {
            map.serialize_entry("ip_netmask", &self.ip_netmask)?;
        }
        if !self.ip_range.is_unset() {
            map.serialize_entry("ip_range", &self.ip_range)?;
        }
        if !self.ip_wildcard.is_unset() {
            map.serialize_entry("ip_wildcard", &self.ip_wildcard)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.tag.is_unset() {
            map.serialize_entry("tag", &self.tag)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AddressResponseModel {
    pub fn builder() -> AddressResponseModelBuilder {
        <AddressResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AddressResponseModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    fqdn: Patch<String>,
    id: Option<String>,
    ip_netmask: Patch<String>,
    ip_range: Patch<String>,
    ip_wildcard: Patch<String>,
    name: Option<String>,
    snippet: Patch<String>,
    tag: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl AddressResponseModelBuilder {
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
    pub fn fqdn(mut self, value: Patch<String>) -> Self {
        self.fqdn = value;
        self
    }
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn ip_netmask(mut self, value: Patch<String>) -> Self {
        self.ip_netmask = value;
        self
    }
    pub fn ip_range(mut self, value: Patch<String>) -> Self {
        self.ip_range = value;
        self
    }
    pub fn ip_wildcard(mut self, value: Patch<String>) -> Self {
        self.ip_wildcard = value;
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
    pub fn tag(mut self, value: Patch<Vec<String>>) -> Self {
        self.tag = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AddressResponseModel> {
        Ok(AddressResponseModel {
            description: self.description,
            device: self.device,
            folder: self.folder,
            fqdn: self.fqdn,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ip_netmask: self.ip_netmask,
            ip_range: self.ip_range,
            ip_wildcard: self.ip_wildcard,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            tag: self.tag,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AddressResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AddressResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AddressResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AddressResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.address.AddressUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AddressUpdateModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "fqdn", default)]
    pub fqdn: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "ip_netmask", default)]
    pub ip_netmask: Patch<String>,
    #[serde(rename = "ip_range", default)]
    pub ip_range: Patch<String>,
    #[serde(rename = "ip_wildcard", default)]
    pub ip_wildcard: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "tag", default)]
    pub tag: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AddressUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device",
            "folder",
            "fqdn",
            "id",
            "ip_netmask",
            "ip_range",
            "ip_wildcard",
            "name",
            "snippet",
            "tag",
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
        if !self.fqdn.is_unset() {
            map.serialize_entry("fqdn", &self.fqdn)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.ip_netmask.is_unset() {
            map.serialize_entry("ip_netmask", &self.ip_netmask)?;
        }
        if !self.ip_range.is_unset() {
            map.serialize_entry("ip_range", &self.ip_range)?;
        }
        if !self.ip_wildcard.is_unset() {
            map.serialize_entry("ip_wildcard", &self.ip_wildcard)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.tag.is_unset() {
            map.serialize_entry("tag", &self.tag)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AddressUpdateModel {
    pub fn builder() -> AddressUpdateModelBuilder {
        <AddressUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AddressUpdateModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    fqdn: Patch<String>,
    id: Option<String>,
    ip_netmask: Patch<String>,
    ip_range: Patch<String>,
    ip_wildcard: Patch<String>,
    name: Option<String>,
    snippet: Patch<String>,
    tag: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl AddressUpdateModelBuilder {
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
    pub fn fqdn(mut self, value: Patch<String>) -> Self {
        self.fqdn = value;
        self
    }
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn ip_netmask(mut self, value: Patch<String>) -> Self {
        self.ip_netmask = value;
        self
    }
    pub fn ip_range(mut self, value: Patch<String>) -> Self {
        self.ip_range = value;
        self
    }
    pub fn ip_wildcard(mut self, value: Patch<String>) -> Self {
        self.ip_wildcard = value;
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
    pub fn tag(mut self, value: Patch<Vec<String>>) -> Self {
        self.tag = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AddressUpdateModel> {
        Ok(AddressUpdateModel {
            description: self.description,
            device: self.device,
            folder: self.folder,
            fqdn: self.fqdn,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ip_netmask: self.ip_netmask,
            ip_range: self.ip_range,
            ip_wildcard: self.ip_wildcard,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            tag: self.tag,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AddressUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AddressUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AddressUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AddressUpdateModel([REDACTED])")
    }
}
