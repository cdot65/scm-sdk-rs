//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.network.bgp_route_map`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map.BgpRouteMapAsPathNumber`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum BgpRouteMapAsPathNumber {
    Integer(i64),
    String(String),
    Unknown(JsonValue),
}
impl fmt::Debug for BgpRouteMapAsPathNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapAsPathNumber([REDACTED])")
    }
}

/// Native typed contract that pan-scm-sdk does not have. See
/// `contracts/pan-scm-sdk-corrections.json` for its source.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapMatchList {
    #[serde(rename = "access_list", default)]
    pub access_list: Patch<String>,
    #[serde(rename = "prefix_list", default)]
    pub prefix_list: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapMatchList {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["access_list", "prefix_list"];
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
        if !self.access_list.is_unset() {
            map.serialize_entry("access_list", &self.access_list)?;
        }
        if !self.prefix_list.is_unset() {
            map.serialize_entry("prefix_list", &self.prefix_list)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpRouteMapMatchList {
    pub fn builder() -> BgpRouteMapMatchListBuilder {
        <BgpRouteMapMatchListBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapMatchListBuilder {
    access_list: Patch<String>,
    prefix_list: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapMatchListBuilder {
    pub fn access_list(mut self, value: Patch<String>) -> Self {
        self.access_list = value;
        self
    }
    pub fn prefix_list(mut self, value: Patch<String>) -> Self {
        self.prefix_list = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpRouteMapMatchList> {
        Ok(BgpRouteMapMatchList {
            access_list: self.access_list,
            prefix_list: self.prefix_list,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRouteMapMatchListBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapMatchListBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapMatchList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapMatchList([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map.BgpRouteMapBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapBaseModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "route_map", default)]
    pub route_map: Patch<Vec<BgpRouteMapEntry>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["device", "folder", "name", "route_map", "snippet"];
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
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.route_map.is_unset() {
            map.serialize_entry("route_map", &self.route_map)?;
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
impl BgpRouteMapBaseModel {
    pub fn builder() -> BgpRouteMapBaseModelBuilder {
        <BgpRouteMapBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapBaseModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    name: Option<String>,
    route_map: Patch<Vec<BgpRouteMapEntry>>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapBaseModelBuilder {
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
    pub fn route_map(mut self, value: Patch<Vec<BgpRouteMapEntry>>) -> Self {
        self.route_map = value;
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
    pub fn build(self) -> crate::Result<BgpRouteMapBaseModel> {
        Ok(BgpRouteMapBaseModel {
            device: self.device,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            route_map: self.route_map,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRouteMapBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map.BgpRouteMapCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapCreateModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "route_map", default)]
    pub route_map: Patch<Vec<BgpRouteMapEntry>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["device", "folder", "name", "route_map", "snippet"];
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
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.route_map.is_unset() {
            map.serialize_entry("route_map", &self.route_map)?;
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
impl BgpRouteMapCreateModel {
    pub fn builder() -> BgpRouteMapCreateModelBuilder {
        <BgpRouteMapCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapCreateModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    name: Option<String>,
    route_map: Patch<Vec<BgpRouteMapEntry>>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapCreateModelBuilder {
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
    pub fn route_map(mut self, value: Patch<Vec<BgpRouteMapEntry>>) -> Self {
        self.route_map = value;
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
    pub fn build(self) -> crate::Result<BgpRouteMapCreateModel> {
        Ok(BgpRouteMapCreateModel {
            device: self.device,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            route_map: self.route_map,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRouteMapCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map.BgpRouteMapEntry`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapEntry {
    #[serde(rename = "action", default)]
    pub action: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "match", default)]
    pub r#match: Patch<BgpRouteMapMatch>,
    #[serde(rename = "name")]
    pub name: i64,
    #[serde(rename = "set", default)]
    pub set: Patch<BgpRouteMapSet>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapEntry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["action", "description", "match", "name", "set"];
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
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.r#match.is_unset() {
            map.serialize_entry("match", &self.r#match)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.set.is_unset() {
            map.serialize_entry("set", &self.set)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpRouteMapEntry {
    pub fn builder() -> BgpRouteMapEntryBuilder {
        <BgpRouteMapEntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapEntryBuilder {
    action: Patch<String>,
    description: Patch<String>,
    r#match: Patch<BgpRouteMapMatch>,
    name: Option<i64>,
    set: Patch<BgpRouteMapSet>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapEntryBuilder {
    pub fn action(mut self, value: Patch<String>) -> Self {
        self.action = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn r#match(mut self, value: Patch<BgpRouteMapMatch>) -> Self {
        self.r#match = value;
        self
    }
    pub fn name(mut self, value: i64) -> Self {
        self.name = Some(value);
        self
    }
    pub fn set(mut self, value: Patch<BgpRouteMapSet>) -> Self {
        self.set = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpRouteMapEntry> {
        Ok(BgpRouteMapEntry {
            action: self.action,
            description: self.description,
            r#match: self.r#match,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            set: self.set,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRouteMapEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapEntry([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map.BgpRouteMapMatch`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapMatch {
    #[serde(rename = "as_path_access_list", default)]
    pub as_path_access_list: Patch<String>,
    #[serde(rename = "extended_community", default)]
    pub extended_community: Patch<String>,
    #[serde(rename = "interface", default)]
    pub interface: Patch<String>,
    #[serde(rename = "ipv4", default)]
    pub ipv4: Patch<BgpRouteMapMatchIpv4>,
    #[serde(rename = "large_community", default)]
    pub large_community: Patch<String>,
    #[serde(rename = "local_preference", default)]
    pub local_preference: Patch<i64>,
    #[serde(rename = "metric", default)]
    pub metric: Patch<i64>,
    #[serde(rename = "origin", default)]
    pub origin: Patch<String>,
    #[serde(rename = "peer", default)]
    pub peer: Patch<String>,
    #[serde(rename = "regular_community", default)]
    pub regular_community: Patch<String>,
    #[serde(rename = "tag", default)]
    pub tag: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapMatch {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "as_path_access_list",
            "extended_community",
            "interface",
            "ipv4",
            "large_community",
            "local_preference",
            "metric",
            "origin",
            "peer",
            "regular_community",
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
        if !self.as_path_access_list.is_unset() {
            map.serialize_entry("as_path_access_list", &self.as_path_access_list)?;
        }
        if !self.extended_community.is_unset() {
            map.serialize_entry("extended_community", &self.extended_community)?;
        }
        if !self.interface.is_unset() {
            map.serialize_entry("interface", &self.interface)?;
        }
        if !self.ipv4.is_unset() {
            map.serialize_entry("ipv4", &self.ipv4)?;
        }
        if !self.large_community.is_unset() {
            map.serialize_entry("large_community", &self.large_community)?;
        }
        if !self.local_preference.is_unset() {
            map.serialize_entry("local_preference", &self.local_preference)?;
        }
        if !self.metric.is_unset() {
            map.serialize_entry("metric", &self.metric)?;
        }
        if !self.origin.is_unset() {
            map.serialize_entry("origin", &self.origin)?;
        }
        if !self.peer.is_unset() {
            map.serialize_entry("peer", &self.peer)?;
        }
        if !self.regular_community.is_unset() {
            map.serialize_entry("regular_community", &self.regular_community)?;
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
impl BgpRouteMapMatch {
    pub fn builder() -> BgpRouteMapMatchBuilder {
        <BgpRouteMapMatchBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapMatchBuilder {
    as_path_access_list: Patch<String>,
    extended_community: Patch<String>,
    interface: Patch<String>,
    ipv4: Patch<BgpRouteMapMatchIpv4>,
    large_community: Patch<String>,
    local_preference: Patch<i64>,
    metric: Patch<i64>,
    origin: Patch<String>,
    peer: Patch<String>,
    regular_community: Patch<String>,
    tag: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapMatchBuilder {
    pub fn as_path_access_list(mut self, value: Patch<String>) -> Self {
        self.as_path_access_list = value;
        self
    }
    pub fn extended_community(mut self, value: Patch<String>) -> Self {
        self.extended_community = value;
        self
    }
    pub fn interface(mut self, value: Patch<String>) -> Self {
        self.interface = value;
        self
    }
    pub fn ipv4(mut self, value: Patch<BgpRouteMapMatchIpv4>) -> Self {
        self.ipv4 = value;
        self
    }
    pub fn large_community(mut self, value: Patch<String>) -> Self {
        self.large_community = value;
        self
    }
    pub fn local_preference(mut self, value: Patch<i64>) -> Self {
        self.local_preference = value;
        self
    }
    pub fn metric(mut self, value: Patch<i64>) -> Self {
        self.metric = value;
        self
    }
    pub fn origin(mut self, value: Patch<String>) -> Self {
        self.origin = value;
        self
    }
    pub fn peer(mut self, value: Patch<String>) -> Self {
        self.peer = value;
        self
    }
    pub fn regular_community(mut self, value: Patch<String>) -> Self {
        self.regular_community = value;
        self
    }
    pub fn tag(mut self, value: Patch<i64>) -> Self {
        self.tag = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpRouteMapMatch> {
        Ok(BgpRouteMapMatch {
            as_path_access_list: self.as_path_access_list,
            extended_community: self.extended_community,
            interface: self.interface,
            ipv4: self.ipv4,
            large_community: self.large_community,
            local_preference: self.local_preference,
            metric: self.metric,
            origin: self.origin,
            peer: self.peer,
            regular_community: self.regular_community,
            tag: self.tag,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRouteMapMatchBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapMatchBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapMatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapMatch([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map.BgpRouteMapMatchIpv4`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapMatchIpv4 {
    #[serde(rename = "address", default)]
    pub address: Patch<BgpRouteMapMatchList>,
    #[serde(rename = "next_hop", default)]
    pub next_hop: Patch<BgpRouteMapMatchList>,
    #[serde(rename = "route_source", default)]
    pub route_source: Patch<BgpRouteMapMatchList>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapMatchIpv4 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["address", "next_hop", "route_source"];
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
        if !self.next_hop.is_unset() {
            map.serialize_entry("next_hop", &self.next_hop)?;
        }
        if !self.route_source.is_unset() {
            map.serialize_entry("route_source", &self.route_source)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpRouteMapMatchIpv4 {
    pub fn builder() -> BgpRouteMapMatchIpv4Builder {
        <BgpRouteMapMatchIpv4Builder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapMatchIpv4Builder {
    address: Patch<BgpRouteMapMatchList>,
    next_hop: Patch<BgpRouteMapMatchList>,
    route_source: Patch<BgpRouteMapMatchList>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapMatchIpv4Builder {
    pub fn address(mut self, value: Patch<BgpRouteMapMatchList>) -> Self {
        self.address = value;
        self
    }
    pub fn next_hop(mut self, value: Patch<BgpRouteMapMatchList>) -> Self {
        self.next_hop = value;
        self
    }
    pub fn route_source(mut self, value: Patch<BgpRouteMapMatchList>) -> Self {
        self.route_source = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpRouteMapMatchIpv4> {
        Ok(BgpRouteMapMatchIpv4 {
            address: self.address,
            next_hop: self.next_hop,
            route_source: self.route_source,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRouteMapMatchIpv4Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapMatchIpv4Builder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapMatchIpv4 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapMatchIpv4([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map.BgpRouteMapResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapResponseModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "route_map", default)]
    pub route_map: Patch<Vec<BgpRouteMapEntry>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["device", "folder", "id", "name", "route_map", "snippet"];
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
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        if !self.route_map.is_unset() {
            map.serialize_entry("route_map", &self.route_map)?;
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
impl BgpRouteMapResponseModel {
    pub fn builder() -> BgpRouteMapResponseModelBuilder {
        <BgpRouteMapResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapResponseModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    route_map: Patch<Vec<BgpRouteMapEntry>>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapResponseModelBuilder {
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
    pub fn route_map(mut self, value: Patch<Vec<BgpRouteMapEntry>>) -> Self {
        self.route_map = value;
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
    pub fn build(self) -> crate::Result<BgpRouteMapResponseModel> {
        Ok(BgpRouteMapResponseModel {
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            route_map: self.route_map,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRouteMapResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map.BgpRouteMapSet`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapSet {
    #[serde(rename = "aggregator", default)]
    pub aggregator: Patch<BgpRouteMapSetAggregator>,
    #[serde(rename = "aspath_exclude", default)]
    pub aspath_exclude: Patch<Vec<BgpRouteMapAsPathNumber>>,
    #[serde(rename = "aspath_prepend", default)]
    pub aspath_prepend: Patch<Vec<BgpRouteMapAsPathNumber>>,
    #[serde(rename = "atomic_aggregate", default)]
    pub atomic_aggregate: Patch<bool>,
    #[serde(rename = "ipv4", default)]
    pub ipv4: Patch<BgpRouteMapSetIpv4>,
    #[serde(rename = "large_community", default)]
    pub large_community: Patch<Vec<String>>,
    #[serde(rename = "local_preference", default)]
    pub local_preference: Patch<i64>,
    #[serde(rename = "metric", default)]
    pub metric: Patch<BgpRouteMapSetMetric>,
    #[serde(rename = "origin", default)]
    pub origin: Patch<String>,
    #[serde(rename = "originator_id", default)]
    pub originator_id: Patch<String>,
    #[serde(rename = "overwrite_large_community", default)]
    pub overwrite_large_community: Patch<bool>,
    #[serde(rename = "overwrite_regular_community", default)]
    pub overwrite_regular_community: Patch<bool>,
    #[serde(rename = "regular_community", default)]
    pub regular_community: Patch<Vec<String>>,
    #[serde(rename = "remove_large_community", default)]
    pub remove_large_community: Patch<String>,
    #[serde(rename = "remove_regular_community", default)]
    pub remove_regular_community: Patch<String>,
    #[serde(rename = "tag", default)]
    pub tag: Patch<i64>,
    #[serde(rename = "weight", default)]
    pub weight: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapSet {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "aggregator",
            "aspath_exclude",
            "aspath_prepend",
            "atomic_aggregate",
            "ipv4",
            "large_community",
            "local_preference",
            "metric",
            "origin",
            "originator_id",
            "overwrite_large_community",
            "overwrite_regular_community",
            "regular_community",
            "remove_large_community",
            "remove_regular_community",
            "tag",
            "weight",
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
        if !self.aggregator.is_unset() {
            map.serialize_entry("aggregator", &self.aggregator)?;
        }
        if !self.aspath_exclude.is_unset() {
            map.serialize_entry("aspath_exclude", &self.aspath_exclude)?;
        }
        if !self.aspath_prepend.is_unset() {
            map.serialize_entry("aspath_prepend", &self.aspath_prepend)?;
        }
        if !self.atomic_aggregate.is_unset() {
            map.serialize_entry("atomic_aggregate", &self.atomic_aggregate)?;
        }
        if !self.ipv4.is_unset() {
            map.serialize_entry("ipv4", &self.ipv4)?;
        }
        if !self.large_community.is_unset() {
            map.serialize_entry("large_community", &self.large_community)?;
        }
        if !self.local_preference.is_unset() {
            map.serialize_entry("local_preference", &self.local_preference)?;
        }
        if !self.metric.is_unset() {
            map.serialize_entry("metric", &self.metric)?;
        }
        if !self.origin.is_unset() {
            map.serialize_entry("origin", &self.origin)?;
        }
        if !self.originator_id.is_unset() {
            map.serialize_entry("originator_id", &self.originator_id)?;
        }
        if !self.overwrite_large_community.is_unset() {
            map.serialize_entry("overwrite_large_community", &self.overwrite_large_community)?;
        }
        if !self.overwrite_regular_community.is_unset() {
            map.serialize_entry(
                "overwrite_regular_community",
                &self.overwrite_regular_community,
            )?;
        }
        if !self.regular_community.is_unset() {
            map.serialize_entry("regular_community", &self.regular_community)?;
        }
        if !self.remove_large_community.is_unset() {
            map.serialize_entry("remove_large_community", &self.remove_large_community)?;
        }
        if !self.remove_regular_community.is_unset() {
            map.serialize_entry("remove_regular_community", &self.remove_regular_community)?;
        }
        if !self.tag.is_unset() {
            map.serialize_entry("tag", &self.tag)?;
        }
        if !self.weight.is_unset() {
            map.serialize_entry("weight", &self.weight)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpRouteMapSet {
    pub fn builder() -> BgpRouteMapSetBuilder {
        <BgpRouteMapSetBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapSetBuilder {
    aggregator: Patch<BgpRouteMapSetAggregator>,
    aspath_exclude: Patch<Vec<BgpRouteMapAsPathNumber>>,
    aspath_prepend: Patch<Vec<BgpRouteMapAsPathNumber>>,
    atomic_aggregate: Patch<bool>,
    ipv4: Patch<BgpRouteMapSetIpv4>,
    large_community: Patch<Vec<String>>,
    local_preference: Patch<i64>,
    metric: Patch<BgpRouteMapSetMetric>,
    origin: Patch<String>,
    originator_id: Patch<String>,
    overwrite_large_community: Patch<bool>,
    overwrite_regular_community: Patch<bool>,
    regular_community: Patch<Vec<String>>,
    remove_large_community: Patch<String>,
    remove_regular_community: Patch<String>,
    tag: Patch<i64>,
    weight: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapSetBuilder {
    pub fn aggregator(mut self, value: Patch<BgpRouteMapSetAggregator>) -> Self {
        self.aggregator = value;
        self
    }
    pub fn aspath_exclude(mut self, value: Patch<Vec<BgpRouteMapAsPathNumber>>) -> Self {
        self.aspath_exclude = value;
        self
    }
    pub fn aspath_prepend(mut self, value: Patch<Vec<BgpRouteMapAsPathNumber>>) -> Self {
        self.aspath_prepend = value;
        self
    }
    pub fn atomic_aggregate(mut self, value: Patch<bool>) -> Self {
        self.atomic_aggregate = value;
        self
    }
    pub fn ipv4(mut self, value: Patch<BgpRouteMapSetIpv4>) -> Self {
        self.ipv4 = value;
        self
    }
    pub fn large_community(mut self, value: Patch<Vec<String>>) -> Self {
        self.large_community = value;
        self
    }
    pub fn local_preference(mut self, value: Patch<i64>) -> Self {
        self.local_preference = value;
        self
    }
    pub fn metric(mut self, value: Patch<BgpRouteMapSetMetric>) -> Self {
        self.metric = value;
        self
    }
    pub fn origin(mut self, value: Patch<String>) -> Self {
        self.origin = value;
        self
    }
    pub fn originator_id(mut self, value: Patch<String>) -> Self {
        self.originator_id = value;
        self
    }
    pub fn overwrite_large_community(mut self, value: Patch<bool>) -> Self {
        self.overwrite_large_community = value;
        self
    }
    pub fn overwrite_regular_community(mut self, value: Patch<bool>) -> Self {
        self.overwrite_regular_community = value;
        self
    }
    pub fn regular_community(mut self, value: Patch<Vec<String>>) -> Self {
        self.regular_community = value;
        self
    }
    pub fn remove_large_community(mut self, value: Patch<String>) -> Self {
        self.remove_large_community = value;
        self
    }
    pub fn remove_regular_community(mut self, value: Patch<String>) -> Self {
        self.remove_regular_community = value;
        self
    }
    pub fn tag(mut self, value: Patch<i64>) -> Self {
        self.tag = value;
        self
    }
    pub fn weight(mut self, value: Patch<i64>) -> Self {
        self.weight = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpRouteMapSet> {
        Ok(BgpRouteMapSet {
            aggregator: self.aggregator,
            aspath_exclude: self.aspath_exclude,
            aspath_prepend: self.aspath_prepend,
            atomic_aggregate: self.atomic_aggregate,
            ipv4: self.ipv4,
            large_community: self.large_community,
            local_preference: self.local_preference,
            metric: self.metric,
            origin: self.origin,
            originator_id: self.originator_id,
            overwrite_large_community: self.overwrite_large_community,
            overwrite_regular_community: self.overwrite_regular_community,
            regular_community: self.regular_community,
            remove_large_community: self.remove_large_community,
            remove_regular_community: self.remove_regular_community,
            tag: self.tag,
            weight: self.weight,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRouteMapSetBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapSetBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapSet([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map.BgpRouteMapSetAggregator`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapSetAggregator {
    #[serde(rename = "as", default)]
    pub r#as: Patch<i64>,
    #[serde(rename = "router_id", default)]
    pub router_id: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapSetAggregator {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["as", "router_id"];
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
        if !self.r#as.is_unset() {
            map.serialize_entry("as", &self.r#as)?;
        }
        if !self.router_id.is_unset() {
            map.serialize_entry("router_id", &self.router_id)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpRouteMapSetAggregator {
    pub fn builder() -> BgpRouteMapSetAggregatorBuilder {
        <BgpRouteMapSetAggregatorBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapSetAggregatorBuilder {
    r#as: Patch<i64>,
    router_id: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapSetAggregatorBuilder {
    pub fn r#as(mut self, value: Patch<i64>) -> Self {
        self.r#as = value;
        self
    }
    pub fn router_id(mut self, value: Patch<String>) -> Self {
        self.router_id = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpRouteMapSetAggregator> {
        Ok(BgpRouteMapSetAggregator {
            r#as: self.r#as,
            router_id: self.router_id,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRouteMapSetAggregatorBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapSetAggregatorBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapSetAggregator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapSetAggregator([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map.BgpRouteMapSetIpv4`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapSetIpv4 {
    #[serde(rename = "next_hop", default)]
    pub next_hop: Patch<String>,
    #[serde(rename = "source_address", default)]
    pub source_address: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapSetIpv4 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["next_hop", "source_address"];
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
        if !self.next_hop.is_unset() {
            map.serialize_entry("next_hop", &self.next_hop)?;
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
impl BgpRouteMapSetIpv4 {
    pub fn builder() -> BgpRouteMapSetIpv4Builder {
        <BgpRouteMapSetIpv4Builder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapSetIpv4Builder {
    next_hop: Patch<String>,
    source_address: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapSetIpv4Builder {
    pub fn next_hop(mut self, value: Patch<String>) -> Self {
        self.next_hop = value;
        self
    }
    pub fn source_address(mut self, value: Patch<String>) -> Self {
        self.source_address = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpRouteMapSetIpv4> {
        Ok(BgpRouteMapSetIpv4 {
            next_hop: self.next_hop,
            source_address: self.source_address,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRouteMapSetIpv4Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapSetIpv4Builder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapSetIpv4 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapSetIpv4([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map.BgpRouteMapSetMetric`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapSetMetric {
    #[serde(rename = "action", default)]
    pub action: Patch<String>,
    #[serde(rename = "value", default)]
    pub value: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapSetMetric {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["action", "value"];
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
        if !self.value.is_unset() {
            map.serialize_entry("value", &self.value)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpRouteMapSetMetric {
    pub fn builder() -> BgpRouteMapSetMetricBuilder {
        <BgpRouteMapSetMetricBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapSetMetricBuilder {
    action: Patch<String>,
    value: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapSetMetricBuilder {
    pub fn action(mut self, value: Patch<String>) -> Self {
        self.action = value;
        self
    }
    pub fn value(mut self, value: Patch<i64>) -> Self {
        self.value = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpRouteMapSetMetric> {
        Ok(BgpRouteMapSetMetric {
            action: self.action,
            value: self.value,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRouteMapSetMetricBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapSetMetricBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapSetMetric {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapSetMetric([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map.BgpRouteMapUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapUpdateModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "route_map", default)]
    pub route_map: Patch<Vec<BgpRouteMapEntry>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["device", "folder", "id", "name", "route_map", "snippet"];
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
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        if !self.route_map.is_unset() {
            map.serialize_entry("route_map", &self.route_map)?;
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
impl BgpRouteMapUpdateModel {
    pub fn builder() -> BgpRouteMapUpdateModelBuilder {
        <BgpRouteMapUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapUpdateModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    route_map: Patch<Vec<BgpRouteMapEntry>>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapUpdateModelBuilder {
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
    pub fn route_map(mut self, value: Patch<Vec<BgpRouteMapEntry>>) -> Self {
        self.route_map = value;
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
    pub fn build(self) -> crate::Result<BgpRouteMapUpdateModel> {
        Ok(BgpRouteMapUpdateModel {
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            route_map: self.route_map,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRouteMapUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapUpdateModel([REDACTED])")
    }
}
