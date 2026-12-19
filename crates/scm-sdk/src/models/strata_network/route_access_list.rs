//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.network.route_access_list`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.route_access_list.RouteAccessListBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RouteAccessListBaseModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "type", default)]
    pub r#type: Patch<RouteAccessListType>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RouteAccessListBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["description", "device", "folder", "name", "snippet", "type"];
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
impl RouteAccessListBaseModel {
    pub fn builder() -> RouteAccessListBaseModelBuilder {
        <RouteAccessListBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RouteAccessListBaseModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    name: Option<String>,
    snippet: Patch<String>,
    r#type: Patch<RouteAccessListType>,
    extensions: Extensions<JsonValue>,
}
impl RouteAccessListBaseModelBuilder {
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
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn r#type(mut self, value: Patch<RouteAccessListType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RouteAccessListBaseModel> {
        Ok(RouteAccessListBaseModel {
            description: self.description,
            device: self.device,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RouteAccessListBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RouteAccessListBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for RouteAccessListBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RouteAccessListBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.route_access_list.RouteAccessListCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RouteAccessListCreateModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "type", default)]
    pub r#type: Patch<RouteAccessListType>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RouteAccessListCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["description", "device", "folder", "name", "snippet", "type"];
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
impl RouteAccessListCreateModel {
    pub fn builder() -> RouteAccessListCreateModelBuilder {
        <RouteAccessListCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RouteAccessListCreateModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    name: Option<String>,
    snippet: Patch<String>,
    r#type: Patch<RouteAccessListType>,
    extensions: Extensions<JsonValue>,
}
impl RouteAccessListCreateModelBuilder {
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
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn r#type(mut self, value: Patch<RouteAccessListType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RouteAccessListCreateModel> {
        Ok(RouteAccessListCreateModel {
            description: self.description,
            device: self.device,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RouteAccessListCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RouteAccessListCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for RouteAccessListCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RouteAccessListCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.route_access_list.RouteAccessListDestinationAddress`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RouteAccessListDestinationAddress {
    #[serde(rename = "address", default)]
    pub address: Patch<String>,
    #[serde(rename = "wildcard", default)]
    pub wildcard: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RouteAccessListDestinationAddress {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["address", "wildcard"];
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
        if !self.address.is_unset() {
            map.serialize_entry("address", &self.address)?;
        }
        if !self.wildcard.is_unset() {
            map.serialize_entry("wildcard", &self.wildcard)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RouteAccessListDestinationAddress {
    pub fn builder() -> RouteAccessListDestinationAddressBuilder {
        <RouteAccessListDestinationAddressBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RouteAccessListDestinationAddressBuilder {
    address: Patch<String>,
    wildcard: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl RouteAccessListDestinationAddressBuilder {
    pub fn address(mut self, value: Patch<String>) -> Self {
        self.address = value;
        self
    }
    pub fn wildcard(mut self, value: Patch<String>) -> Self {
        self.wildcard = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RouteAccessListDestinationAddress> {
        Ok(RouteAccessListDestinationAddress {
            address: self.address,
            wildcard: self.wildcard,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RouteAccessListDestinationAddressBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RouteAccessListDestinationAddressBuilder([REDACTED])")
    }
}
impl fmt::Debug for RouteAccessListDestinationAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RouteAccessListDestinationAddress([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.route_access_list.RouteAccessListIpv4`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RouteAccessListIpv4 {
    #[serde(rename = "ipv4_entry", default)]
    pub ipv4_entry: Patch<Vec<RouteAccessListIpv4Entry>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RouteAccessListIpv4 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ipv4_entry"];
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
        if !self.ipv4_entry.is_unset() {
            map.serialize_entry("ipv4_entry", &self.ipv4_entry)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RouteAccessListIpv4 {
    pub fn builder() -> RouteAccessListIpv4Builder {
        <RouteAccessListIpv4Builder as Default>::default()
    }
}
#[derive(Default)]
pub struct RouteAccessListIpv4Builder {
    ipv4_entry: Patch<Vec<RouteAccessListIpv4Entry>>,
    extensions: Extensions<JsonValue>,
}
impl RouteAccessListIpv4Builder {
    pub fn ipv4_entry(mut self, value: Patch<Vec<RouteAccessListIpv4Entry>>) -> Self {
        self.ipv4_entry = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RouteAccessListIpv4> {
        Ok(RouteAccessListIpv4 {
            ipv4_entry: self.ipv4_entry,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RouteAccessListIpv4Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RouteAccessListIpv4Builder([REDACTED])")
    }
}
impl fmt::Debug for RouteAccessListIpv4 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RouteAccessListIpv4([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.route_access_list.RouteAccessListIpv4Entry`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RouteAccessListIpv4Entry {
    #[serde(rename = "action", default)]
    pub action: Patch<String>,
    #[serde(rename = "destination_address", default)]
    pub destination_address: Patch<RouteAccessListDestinationAddress>,
    #[serde(rename = "name", default)]
    pub name: Patch<i64>,
    #[serde(rename = "source_address", default)]
    pub source_address: Patch<RouteAccessListSourceAddress>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RouteAccessListIpv4Entry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["action", "destination_address", "name", "source_address"];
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
        if !self.destination_address.is_unset() {
            map.serialize_entry("destination_address", &self.destination_address)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.source_address.is_unset() {
            map.serialize_entry("source_address", &self.source_address)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RouteAccessListIpv4Entry {
    pub fn builder() -> RouteAccessListIpv4EntryBuilder {
        <RouteAccessListIpv4EntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RouteAccessListIpv4EntryBuilder {
    action: Patch<String>,
    destination_address: Patch<RouteAccessListDestinationAddress>,
    name: Patch<i64>,
    source_address: Patch<RouteAccessListSourceAddress>,
    extensions: Extensions<JsonValue>,
}
impl RouteAccessListIpv4EntryBuilder {
    pub fn action(mut self, value: Patch<String>) -> Self {
        self.action = value;
        self
    }
    pub fn destination_address(mut self, value: Patch<RouteAccessListDestinationAddress>) -> Self {
        self.destination_address = value;
        self
    }
    pub fn name(mut self, value: Patch<i64>) -> Self {
        self.name = value;
        self
    }
    pub fn source_address(mut self, value: Patch<RouteAccessListSourceAddress>) -> Self {
        self.source_address = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RouteAccessListIpv4Entry> {
        Ok(RouteAccessListIpv4Entry {
            action: self.action,
            destination_address: self.destination_address,
            name: self.name,
            source_address: self.source_address,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RouteAccessListIpv4EntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RouteAccessListIpv4EntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for RouteAccessListIpv4Entry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RouteAccessListIpv4Entry([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.route_access_list.RouteAccessListResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RouteAccessListResponseModel {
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
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "type", default)]
    pub r#type: Patch<RouteAccessListType>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RouteAccessListResponseModel {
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
impl RouteAccessListResponseModel {
    pub fn builder() -> RouteAccessListResponseModelBuilder {
        <RouteAccessListResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RouteAccessListResponseModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    snippet: Patch<String>,
    r#type: Patch<RouteAccessListType>,
    extensions: Extensions<JsonValue>,
}
impl RouteAccessListResponseModelBuilder {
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
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn r#type(mut self, value: Patch<RouteAccessListType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RouteAccessListResponseModel> {
        Ok(RouteAccessListResponseModel {
            description: self.description,
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RouteAccessListResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RouteAccessListResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for RouteAccessListResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RouteAccessListResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.route_access_list.RouteAccessListSourceAddress`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RouteAccessListSourceAddress {
    #[serde(rename = "address", default)]
    pub address: Patch<String>,
    #[serde(rename = "wildcard", default)]
    pub wildcard: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RouteAccessListSourceAddress {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["address", "wildcard"];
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
        if !self.address.is_unset() {
            map.serialize_entry("address", &self.address)?;
        }
        if !self.wildcard.is_unset() {
            map.serialize_entry("wildcard", &self.wildcard)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RouteAccessListSourceAddress {
    pub fn builder() -> RouteAccessListSourceAddressBuilder {
        <RouteAccessListSourceAddressBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RouteAccessListSourceAddressBuilder {
    address: Patch<String>,
    wildcard: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl RouteAccessListSourceAddressBuilder {
    pub fn address(mut self, value: Patch<String>) -> Self {
        self.address = value;
        self
    }
    pub fn wildcard(mut self, value: Patch<String>) -> Self {
        self.wildcard = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RouteAccessListSourceAddress> {
        Ok(RouteAccessListSourceAddress {
            address: self.address,
            wildcard: self.wildcard,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RouteAccessListSourceAddressBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RouteAccessListSourceAddressBuilder([REDACTED])")
    }
}
impl fmt::Debug for RouteAccessListSourceAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RouteAccessListSourceAddress([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.route_access_list.RouteAccessListType`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RouteAccessListType {
    #[serde(rename = "ipv4", default)]
    pub ipv4: Patch<RouteAccessListIpv4>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RouteAccessListType {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ipv4"];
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
        if !self.ipv4.is_unset() {
            map.serialize_entry("ipv4", &self.ipv4)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RouteAccessListType {
    pub fn builder() -> RouteAccessListTypeBuilder {
        <RouteAccessListTypeBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RouteAccessListTypeBuilder {
    ipv4: Patch<RouteAccessListIpv4>,
    extensions: Extensions<JsonValue>,
}
impl RouteAccessListTypeBuilder {
    pub fn ipv4(mut self, value: Patch<RouteAccessListIpv4>) -> Self {
        self.ipv4 = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RouteAccessListType> {
        Ok(RouteAccessListType {
            ipv4: self.ipv4,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RouteAccessListTypeBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RouteAccessListTypeBuilder([REDACTED])")
    }
}
impl fmt::Debug for RouteAccessListType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RouteAccessListType([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.route_access_list.RouteAccessListUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RouteAccessListUpdateModel {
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
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "type", default)]
    pub r#type: Patch<RouteAccessListType>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RouteAccessListUpdateModel {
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
impl RouteAccessListUpdateModel {
    pub fn builder() -> RouteAccessListUpdateModelBuilder {
        <RouteAccessListUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RouteAccessListUpdateModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    snippet: Patch<String>,
    r#type: Patch<RouteAccessListType>,
    extensions: Extensions<JsonValue>,
}
impl RouteAccessListUpdateModelBuilder {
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
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn r#type(mut self, value: Patch<RouteAccessListType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RouteAccessListUpdateModel> {
        Ok(RouteAccessListUpdateModel {
            description: self.description,
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RouteAccessListUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RouteAccessListUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for RouteAccessListUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RouteAccessListUpdateModel([REDACTED])")
    }
}
