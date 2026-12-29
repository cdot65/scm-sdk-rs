//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.network.route_prefix_list`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract that pan-scm-sdk does not have. See
/// `contracts/pan-scm-sdk-corrections.json` for its source.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RoutePrefixListType {
    #[serde(rename = "ipv4", default)]
    pub ipv4: Patch<RoutePrefixListIpv4>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RoutePrefixListType {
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
impl RoutePrefixListType {
    pub fn builder() -> RoutePrefixListTypeBuilder {
        <RoutePrefixListTypeBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RoutePrefixListTypeBuilder {
    ipv4: Patch<RoutePrefixListIpv4>,
    extensions: Extensions<JsonValue>,
}
impl RoutePrefixListTypeBuilder {
    pub fn ipv4(mut self, value: Patch<RoutePrefixListIpv4>) -> Self {
        self.ipv4 = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RoutePrefixListType> {
        Ok(RoutePrefixListType {
            ipv4: self.ipv4,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RoutePrefixListTypeBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RoutePrefixListTypeBuilder([REDACTED])")
    }
}
impl fmt::Debug for RoutePrefixListType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RoutePrefixListType([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.route_prefix_list.RoutePrefixListBaseModel`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RoutePrefixListBaseModel {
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
    pub r#type: Patch<RoutePrefixListType>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RoutePrefixListBaseModel {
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
impl RoutePrefixListBaseModel {
    pub fn builder() -> RoutePrefixListBaseModelBuilder {
        <RoutePrefixListBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RoutePrefixListBaseModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    name: Option<String>,
    snippet: Patch<String>,
    r#type: Patch<RoutePrefixListType>,
    extensions: Extensions<JsonValue>,
}
impl RoutePrefixListBaseModelBuilder {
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
    pub fn r#type(mut self, value: Patch<RoutePrefixListType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RoutePrefixListBaseModel> {
        Ok(RoutePrefixListBaseModel {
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
impl fmt::Debug for RoutePrefixListBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RoutePrefixListBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for RoutePrefixListBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RoutePrefixListBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.route_prefix_list.RoutePrefixListCreateModel`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RoutePrefixListCreateModel {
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
    pub r#type: Patch<RoutePrefixListType>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RoutePrefixListCreateModel {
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
impl RoutePrefixListCreateModel {
    pub fn builder() -> RoutePrefixListCreateModelBuilder {
        <RoutePrefixListCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RoutePrefixListCreateModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    name: Option<String>,
    snippet: Patch<String>,
    r#type: Patch<RoutePrefixListType>,
    extensions: Extensions<JsonValue>,
}
impl RoutePrefixListCreateModelBuilder {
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
    pub fn r#type(mut self, value: Patch<RoutePrefixListType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RoutePrefixListCreateModel> {
        Ok(RoutePrefixListCreateModel {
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
impl fmt::Debug for RoutePrefixListCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RoutePrefixListCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for RoutePrefixListCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RoutePrefixListCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.route_prefix_list.RoutePrefixListIpv4`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RoutePrefixListIpv4 {
    #[serde(rename = "ipv4_entry", default)]
    pub ipv4_entry: Patch<Vec<RoutePrefixListIpv4Entry>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RoutePrefixListIpv4 {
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
impl RoutePrefixListIpv4 {
    pub fn builder() -> RoutePrefixListIpv4Builder {
        <RoutePrefixListIpv4Builder as Default>::default()
    }
}
#[derive(Default)]
pub struct RoutePrefixListIpv4Builder {
    ipv4_entry: Patch<Vec<RoutePrefixListIpv4Entry>>,
    extensions: Extensions<JsonValue>,
}
impl RoutePrefixListIpv4Builder {
    pub fn ipv4_entry(mut self, value: Patch<Vec<RoutePrefixListIpv4Entry>>) -> Self {
        self.ipv4_entry = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RoutePrefixListIpv4> {
        Ok(RoutePrefixListIpv4 {
            ipv4_entry: self.ipv4_entry,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RoutePrefixListIpv4Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RoutePrefixListIpv4Builder([REDACTED])")
    }
}
impl fmt::Debug for RoutePrefixListIpv4 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RoutePrefixListIpv4([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.route_prefix_list.RoutePrefixListIpv4Entry`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RoutePrefixListIpv4Entry {
    #[serde(rename = "action", default)]
    pub action: Patch<String>,
    #[serde(rename = "name", default)]
    pub name: Patch<i64>,
    #[serde(rename = "prefix", default)]
    pub prefix: Patch<RoutePrefixListPrefix>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RoutePrefixListIpv4Entry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["action", "name", "prefix"];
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
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.prefix.is_unset() {
            map.serialize_entry("prefix", &self.prefix)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RoutePrefixListIpv4Entry {
    pub fn builder() -> RoutePrefixListIpv4EntryBuilder {
        <RoutePrefixListIpv4EntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RoutePrefixListIpv4EntryBuilder {
    action: Patch<String>,
    name: Patch<i64>,
    prefix: Patch<RoutePrefixListPrefix>,
    extensions: Extensions<JsonValue>,
}
impl RoutePrefixListIpv4EntryBuilder {
    pub fn action(mut self, value: Patch<String>) -> Self {
        self.action = value;
        self
    }
    pub fn name(mut self, value: Patch<i64>) -> Self {
        self.name = value;
        self
    }
    pub fn prefix(mut self, value: Patch<RoutePrefixListPrefix>) -> Self {
        self.prefix = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RoutePrefixListIpv4Entry> {
        Ok(RoutePrefixListIpv4Entry {
            action: self.action,
            name: self.name,
            prefix: self.prefix,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RoutePrefixListIpv4EntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RoutePrefixListIpv4EntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for RoutePrefixListIpv4Entry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RoutePrefixListIpv4Entry([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.route_prefix_list.RoutePrefixListPrefix`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RoutePrefixListPrefix {
    #[serde(rename = "entry", default)]
    pub entry: Patch<RoutePrefixListPrefixEntry>,
    #[serde(rename = "network", default)]
    pub network: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RoutePrefixListPrefix {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["entry", "network"];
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
        if !self.entry.is_unset() {
            map.serialize_entry("entry", &self.entry)?;
        }
        if !self.network.is_unset() {
            map.serialize_entry("network", &self.network)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RoutePrefixListPrefix {
    pub fn builder() -> RoutePrefixListPrefixBuilder {
        <RoutePrefixListPrefixBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RoutePrefixListPrefixBuilder {
    entry: Patch<RoutePrefixListPrefixEntry>,
    network: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl RoutePrefixListPrefixBuilder {
    pub fn entry(mut self, value: Patch<RoutePrefixListPrefixEntry>) -> Self {
        self.entry = value;
        self
    }
    pub fn network(mut self, value: Patch<String>) -> Self {
        self.network = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RoutePrefixListPrefix> {
        Ok(RoutePrefixListPrefix {
            entry: self.entry,
            network: self.network,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RoutePrefixListPrefixBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RoutePrefixListPrefixBuilder([REDACTED])")
    }
}
impl fmt::Debug for RoutePrefixListPrefix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RoutePrefixListPrefix([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.route_prefix_list.RoutePrefixListPrefixEntry`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RoutePrefixListPrefixEntry {
    #[serde(rename = "greater_than_or_equal", default)]
    pub greater_than_or_equal: Patch<i64>,
    #[serde(rename = "less_than_or_equal", default)]
    pub less_than_or_equal: Patch<i64>,
    #[serde(rename = "network", default)]
    pub network: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RoutePrefixListPrefixEntry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["greater_than_or_equal", "less_than_or_equal", "network"];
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
        if !self.greater_than_or_equal.is_unset() {
            map.serialize_entry("greater_than_or_equal", &self.greater_than_or_equal)?;
        }
        if !self.less_than_or_equal.is_unset() {
            map.serialize_entry("less_than_or_equal", &self.less_than_or_equal)?;
        }
        if !self.network.is_unset() {
            map.serialize_entry("network", &self.network)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RoutePrefixListPrefixEntry {
    pub fn builder() -> RoutePrefixListPrefixEntryBuilder {
        <RoutePrefixListPrefixEntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RoutePrefixListPrefixEntryBuilder {
    greater_than_or_equal: Patch<i64>,
    less_than_or_equal: Patch<i64>,
    network: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl RoutePrefixListPrefixEntryBuilder {
    pub fn greater_than_or_equal(mut self, value: Patch<i64>) -> Self {
        self.greater_than_or_equal = value;
        self
    }
    pub fn less_than_or_equal(mut self, value: Patch<i64>) -> Self {
        self.less_than_or_equal = value;
        self
    }
    pub fn network(mut self, value: Patch<String>) -> Self {
        self.network = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RoutePrefixListPrefixEntry> {
        Ok(RoutePrefixListPrefixEntry {
            greater_than_or_equal: self.greater_than_or_equal,
            less_than_or_equal: self.less_than_or_equal,
            network: self.network,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RoutePrefixListPrefixEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RoutePrefixListPrefixEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for RoutePrefixListPrefixEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RoutePrefixListPrefixEntry([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.route_prefix_list.RoutePrefixListResponseModel`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RoutePrefixListResponseModel {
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
    pub r#type: Patch<RoutePrefixListType>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RoutePrefixListResponseModel {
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
impl RoutePrefixListResponseModel {
    pub fn builder() -> RoutePrefixListResponseModelBuilder {
        <RoutePrefixListResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RoutePrefixListResponseModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    snippet: Patch<String>,
    r#type: Patch<RoutePrefixListType>,
    extensions: Extensions<JsonValue>,
}
impl RoutePrefixListResponseModelBuilder {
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
    pub fn r#type(mut self, value: Patch<RoutePrefixListType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RoutePrefixListResponseModel> {
        Ok(RoutePrefixListResponseModel {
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
impl fmt::Debug for RoutePrefixListResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RoutePrefixListResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for RoutePrefixListResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RoutePrefixListResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.route_prefix_list.RoutePrefixListUpdateModel`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RoutePrefixListUpdateModel {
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
    pub r#type: Patch<RoutePrefixListType>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RoutePrefixListUpdateModel {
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
impl RoutePrefixListUpdateModel {
    pub fn builder() -> RoutePrefixListUpdateModelBuilder {
        <RoutePrefixListUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RoutePrefixListUpdateModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    snippet: Patch<String>,
    r#type: Patch<RoutePrefixListType>,
    extensions: Extensions<JsonValue>,
}
impl RoutePrefixListUpdateModelBuilder {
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
    pub fn r#type(mut self, value: Patch<RoutePrefixListType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RoutePrefixListUpdateModel> {
        Ok(RoutePrefixListUpdateModel {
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
impl fmt::Debug for RoutePrefixListUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RoutePrefixListUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for RoutePrefixListUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RoutePrefixListUpdateModel([REDACTED])")
    }
}
