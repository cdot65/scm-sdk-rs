//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.network.bgp_route_map_redistribution`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map_redistribution.BgpRouteMapRedistAsPathNumber`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum BgpRouteMapRedistAsPathNumber {
    Integer(i64),
    String(String),
    Unknown(JsonValue),
}
impl fmt::Debug for BgpRouteMapRedistAsPathNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistAsPathNumber([REDACTED])")
    }
}

/// Native typed contract that pan-scm-sdk does not have. See
/// `contracts/pan-scm-sdk-corrections.json` for its source.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapRedistMatchList {
    #[serde(rename = "access_list", default)]
    pub access_list: Patch<String>,
    #[serde(rename = "prefix_list", default)]
    pub prefix_list: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapRedistMatchList {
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
impl BgpRouteMapRedistMatchList {
    pub fn builder() -> BgpRouteMapRedistMatchListBuilder {
        <BgpRouteMapRedistMatchListBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapRedistMatchListBuilder {
    access_list: Patch<String>,
    prefix_list: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapRedistMatchListBuilder {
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
    pub fn build(self) -> crate::Result<BgpRouteMapRedistMatchList> {
        Ok(BgpRouteMapRedistMatchList {
            access_list: self.access_list,
            prefix_list: self.prefix_list,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRouteMapRedistMatchListBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistMatchListBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapRedistMatchList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistMatchList([REDACTED])")
    }
}

/// Native typed contract that pan-scm-sdk does not have. See
/// `contracts/pan-scm-sdk-corrections.json` for its source.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapRedistOspfMatch {
    #[serde(rename = "address", default)]
    pub address: Patch<BgpRouteMapRedistMatchList>,
    #[serde(rename = "interface", default)]
    pub interface: Patch<String>,
    #[serde(rename = "metric", default)]
    pub metric: Patch<i64>,
    #[serde(rename = "next_hop", default)]
    pub next_hop: Patch<BgpRouteMapRedistMatchList>,
    #[serde(rename = "tag", default)]
    pub tag: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapRedistOspfMatch {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["address", "interface", "metric", "next_hop", "tag"];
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
        if !self.interface.is_unset() {
            map.serialize_entry("interface", &self.interface)?;
        }
        if !self.metric.is_unset() {
            map.serialize_entry("metric", &self.metric)?;
        }
        if !self.next_hop.is_unset() {
            map.serialize_entry("next_hop", &self.next_hop)?;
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
impl BgpRouteMapRedistOspfMatch {
    pub fn builder() -> BgpRouteMapRedistOspfMatchBuilder {
        <BgpRouteMapRedistOspfMatchBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapRedistOspfMatchBuilder {
    address: Patch<BgpRouteMapRedistMatchList>,
    interface: Patch<String>,
    metric: Patch<i64>,
    next_hop: Patch<BgpRouteMapRedistMatchList>,
    tag: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapRedistOspfMatchBuilder {
    pub fn address(mut self, value: Patch<BgpRouteMapRedistMatchList>) -> Self {
        self.address = value;
        self
    }
    pub fn interface(mut self, value: Patch<String>) -> Self {
        self.interface = value;
        self
    }
    pub fn metric(mut self, value: Patch<i64>) -> Self {
        self.metric = value;
        self
    }
    pub fn next_hop(mut self, value: Patch<BgpRouteMapRedistMatchList>) -> Self {
        self.next_hop = value;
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
    pub fn build(self) -> crate::Result<BgpRouteMapRedistOspfMatch> {
        Ok(BgpRouteMapRedistOspfMatch {
            address: self.address,
            interface: self.interface,
            metric: self.metric,
            next_hop: self.next_hop,
            tag: self.tag,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRouteMapRedistOspfMatchBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistOspfMatchBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapRedistOspfMatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistOspfMatch([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map_redistribution.BgpRouteMapRedistBgpMatch`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapRedistBgpMatch {
    #[serde(rename = "as_path_access_list", default)]
    pub as_path_access_list: Patch<String>,
    #[serde(rename = "extended_community", default)]
    pub extended_community: Patch<String>,
    #[serde(rename = "interface", default)]
    pub interface: Patch<String>,
    #[serde(rename = "ipv4", default)]
    pub ipv4: Patch<BgpRouteMapRedistBgpMatchIpv4>,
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
impl Serialize for BgpRouteMapRedistBgpMatch {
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
impl BgpRouteMapRedistBgpMatch {
    pub fn builder() -> BgpRouteMapRedistBgpMatchBuilder {
        <BgpRouteMapRedistBgpMatchBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapRedistBgpMatchBuilder {
    as_path_access_list: Patch<String>,
    extended_community: Patch<String>,
    interface: Patch<String>,
    ipv4: Patch<BgpRouteMapRedistBgpMatchIpv4>,
    large_community: Patch<String>,
    local_preference: Patch<i64>,
    metric: Patch<i64>,
    origin: Patch<String>,
    peer: Patch<String>,
    regular_community: Patch<String>,
    tag: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapRedistBgpMatchBuilder {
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
    pub fn ipv4(mut self, value: Patch<BgpRouteMapRedistBgpMatchIpv4>) -> Self {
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
    pub fn build(self) -> crate::Result<BgpRouteMapRedistBgpMatch> {
        Ok(BgpRouteMapRedistBgpMatch {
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
impl fmt::Debug for BgpRouteMapRedistBgpMatchBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistBgpMatchBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapRedistBgpMatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistBgpMatch([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map_redistribution.BgpRouteMapRedistBgpMatchIpv4`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapRedistBgpMatchIpv4 {
    #[serde(rename = "address", default)]
    pub address: Patch<BgpRouteMapRedistMatchList>,
    #[serde(rename = "next_hop", default)]
    pub next_hop: Patch<BgpRouteMapRedistMatchList>,
    #[serde(rename = "route_source", default)]
    pub route_source: Patch<BgpRouteMapRedistMatchList>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapRedistBgpMatchIpv4 {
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
impl BgpRouteMapRedistBgpMatchIpv4 {
    pub fn builder() -> BgpRouteMapRedistBgpMatchIpv4Builder {
        <BgpRouteMapRedistBgpMatchIpv4Builder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapRedistBgpMatchIpv4Builder {
    address: Patch<BgpRouteMapRedistMatchList>,
    next_hop: Patch<BgpRouteMapRedistMatchList>,
    route_source: Patch<BgpRouteMapRedistMatchList>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapRedistBgpMatchIpv4Builder {
    pub fn address(mut self, value: Patch<BgpRouteMapRedistMatchList>) -> Self {
        self.address = value;
        self
    }
    pub fn next_hop(mut self, value: Patch<BgpRouteMapRedistMatchList>) -> Self {
        self.next_hop = value;
        self
    }
    pub fn route_source(mut self, value: Patch<BgpRouteMapRedistMatchList>) -> Self {
        self.route_source = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpRouteMapRedistBgpMatchIpv4> {
        Ok(BgpRouteMapRedistBgpMatchIpv4 {
            address: self.address,
            next_hop: self.next_hop,
            route_source: self.route_source,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRouteMapRedistBgpMatchIpv4Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistBgpMatchIpv4Builder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapRedistBgpMatchIpv4 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistBgpMatchIpv4([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map_redistribution.BgpRouteMapRedistBgpSource`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapRedistBgpSource {
    #[serde(rename = "ospf", default)]
    pub ospf: Patch<BgpRouteMapRedistBgpToOspf>,
    #[serde(rename = "rib", default)]
    pub rib: Patch<BgpRouteMapRedistBgpToRib>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapRedistBgpSource {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ospf", "rib"];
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
        if !self.ospf.is_unset() {
            map.serialize_entry("ospf", &self.ospf)?;
        }
        if !self.rib.is_unset() {
            map.serialize_entry("rib", &self.rib)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpRouteMapRedistBgpSource {
    pub fn builder() -> BgpRouteMapRedistBgpSourceBuilder {
        <BgpRouteMapRedistBgpSourceBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapRedistBgpSourceBuilder {
    ospf: Patch<BgpRouteMapRedistBgpToOspf>,
    rib: Patch<BgpRouteMapRedistBgpToRib>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapRedistBgpSourceBuilder {
    pub fn ospf(mut self, value: Patch<BgpRouteMapRedistBgpToOspf>) -> Self {
        self.ospf = value;
        self
    }
    pub fn rib(mut self, value: Patch<BgpRouteMapRedistBgpToRib>) -> Self {
        self.rib = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpRouteMapRedistBgpSource> {
        Ok(BgpRouteMapRedistBgpSource {
            ospf: self.ospf,
            rib: self.rib,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRouteMapRedistBgpSourceBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistBgpSourceBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapRedistBgpSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistBgpSource([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map_redistribution.BgpRouteMapRedistBgpToOspf`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapRedistBgpToOspf {
    #[serde(rename = "route_map", default)]
    pub route_map: Patch<Vec<BgpRouteMapRedistBgpToOspfEntry>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapRedistBgpToOspf {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["route_map"];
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
        if !self.route_map.is_unset() {
            map.serialize_entry("route_map", &self.route_map)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpRouteMapRedistBgpToOspf {
    pub fn builder() -> BgpRouteMapRedistBgpToOspfBuilder {
        <BgpRouteMapRedistBgpToOspfBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapRedistBgpToOspfBuilder {
    route_map: Patch<Vec<BgpRouteMapRedistBgpToOspfEntry>>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapRedistBgpToOspfBuilder {
    pub fn route_map(mut self, value: Patch<Vec<BgpRouteMapRedistBgpToOspfEntry>>) -> Self {
        self.route_map = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpRouteMapRedistBgpToOspf> {
        Ok(BgpRouteMapRedistBgpToOspf {
            route_map: self.route_map,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRouteMapRedistBgpToOspfBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistBgpToOspfBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapRedistBgpToOspf {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistBgpToOspf([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map_redistribution.BgpRouteMapRedistBgpToOspfEntry`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapRedistBgpToOspfEntry {
    #[serde(rename = "action", default)]
    pub action: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "match", default)]
    pub r#match: Patch<BgpRouteMapRedistBgpMatch>,
    #[serde(rename = "name")]
    pub name: i64,
    #[serde(rename = "set", default)]
    pub set: Patch<BgpRouteMapRedistSetToOspf>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapRedistBgpToOspfEntry {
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
impl BgpRouteMapRedistBgpToOspfEntry {
    pub fn builder() -> BgpRouteMapRedistBgpToOspfEntryBuilder {
        <BgpRouteMapRedistBgpToOspfEntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapRedistBgpToOspfEntryBuilder {
    action: Patch<String>,
    description: Patch<String>,
    r#match: Patch<BgpRouteMapRedistBgpMatch>,
    name: Option<i64>,
    set: Patch<BgpRouteMapRedistSetToOspf>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapRedistBgpToOspfEntryBuilder {
    pub fn action(mut self, value: Patch<String>) -> Self {
        self.action = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn r#match(mut self, value: Patch<BgpRouteMapRedistBgpMatch>) -> Self {
        self.r#match = value;
        self
    }
    pub fn name(mut self, value: i64) -> Self {
        self.name = Some(value);
        self
    }
    pub fn set(mut self, value: Patch<BgpRouteMapRedistSetToOspf>) -> Self {
        self.set = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpRouteMapRedistBgpToOspfEntry> {
        Ok(BgpRouteMapRedistBgpToOspfEntry {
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
impl fmt::Debug for BgpRouteMapRedistBgpToOspfEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistBgpToOspfEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapRedistBgpToOspfEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistBgpToOspfEntry([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map_redistribution.BgpRouteMapRedistBgpToRib`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapRedistBgpToRib {
    #[serde(rename = "route_map", default)]
    pub route_map: Patch<Vec<BgpRouteMapRedistBgpToRibEntry>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapRedistBgpToRib {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["route_map"];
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
        if !self.route_map.is_unset() {
            map.serialize_entry("route_map", &self.route_map)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpRouteMapRedistBgpToRib {
    pub fn builder() -> BgpRouteMapRedistBgpToRibBuilder {
        <BgpRouteMapRedistBgpToRibBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapRedistBgpToRibBuilder {
    route_map: Patch<Vec<BgpRouteMapRedistBgpToRibEntry>>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapRedistBgpToRibBuilder {
    pub fn route_map(mut self, value: Patch<Vec<BgpRouteMapRedistBgpToRibEntry>>) -> Self {
        self.route_map = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpRouteMapRedistBgpToRib> {
        Ok(BgpRouteMapRedistBgpToRib {
            route_map: self.route_map,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRouteMapRedistBgpToRibBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistBgpToRibBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapRedistBgpToRib {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistBgpToRib([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map_redistribution.BgpRouteMapRedistBgpToRibEntry`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapRedistBgpToRibEntry {
    #[serde(rename = "action", default)]
    pub action: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "match", default)]
    pub r#match: Patch<BgpRouteMapRedistBgpMatch>,
    #[serde(rename = "name")]
    pub name: i64,
    #[serde(rename = "set", default)]
    pub set: Patch<BgpRouteMapRedistSetToRib>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapRedistBgpToRibEntry {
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
impl BgpRouteMapRedistBgpToRibEntry {
    pub fn builder() -> BgpRouteMapRedistBgpToRibEntryBuilder {
        <BgpRouteMapRedistBgpToRibEntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapRedistBgpToRibEntryBuilder {
    action: Patch<String>,
    description: Patch<String>,
    r#match: Patch<BgpRouteMapRedistBgpMatch>,
    name: Option<i64>,
    set: Patch<BgpRouteMapRedistSetToRib>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapRedistBgpToRibEntryBuilder {
    pub fn action(mut self, value: Patch<String>) -> Self {
        self.action = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn r#match(mut self, value: Patch<BgpRouteMapRedistBgpMatch>) -> Self {
        self.r#match = value;
        self
    }
    pub fn name(mut self, value: i64) -> Self {
        self.name = Some(value);
        self
    }
    pub fn set(mut self, value: Patch<BgpRouteMapRedistSetToRib>) -> Self {
        self.set = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpRouteMapRedistBgpToRibEntry> {
        Ok(BgpRouteMapRedistBgpToRibEntry {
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
impl fmt::Debug for BgpRouteMapRedistBgpToRibEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistBgpToRibEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapRedistBgpToRibEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistBgpToRibEntry([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map_redistribution.BgpRouteMapRedistConnStaticToBgp`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapRedistConnStaticToBgp {
    #[serde(rename = "route_map", default)]
    pub route_map: Patch<Vec<BgpRouteMapRedistConnStaticToBgpEntry>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapRedistConnStaticToBgp {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["route_map"];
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
        if !self.route_map.is_unset() {
            map.serialize_entry("route_map", &self.route_map)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpRouteMapRedistConnStaticToBgp {
    pub fn builder() -> BgpRouteMapRedistConnStaticToBgpBuilder {
        <BgpRouteMapRedistConnStaticToBgpBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapRedistConnStaticToBgpBuilder {
    route_map: Patch<Vec<BgpRouteMapRedistConnStaticToBgpEntry>>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapRedistConnStaticToBgpBuilder {
    pub fn route_map(mut self, value: Patch<Vec<BgpRouteMapRedistConnStaticToBgpEntry>>) -> Self {
        self.route_map = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpRouteMapRedistConnStaticToBgp> {
        Ok(BgpRouteMapRedistConnStaticToBgp {
            route_map: self.route_map,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRouteMapRedistConnStaticToBgpBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistConnStaticToBgpBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapRedistConnStaticToBgp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistConnStaticToBgp([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map_redistribution.BgpRouteMapRedistConnStaticToBgpEntry`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapRedistConnStaticToBgpEntry {
    #[serde(rename = "action", default)]
    pub action: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "match", default)]
    pub r#match: Patch<BgpRouteMapRedistSimpleMatch>,
    #[serde(rename = "name")]
    pub name: i64,
    #[serde(rename = "set", default)]
    pub set: Patch<BgpRouteMapRedistSetToBgp>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapRedistConnStaticToBgpEntry {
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
impl BgpRouteMapRedistConnStaticToBgpEntry {
    pub fn builder() -> BgpRouteMapRedistConnStaticToBgpEntryBuilder {
        <BgpRouteMapRedistConnStaticToBgpEntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapRedistConnStaticToBgpEntryBuilder {
    action: Patch<String>,
    description: Patch<String>,
    r#match: Patch<BgpRouteMapRedistSimpleMatch>,
    name: Option<i64>,
    set: Patch<BgpRouteMapRedistSetToBgp>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapRedistConnStaticToBgpEntryBuilder {
    pub fn action(mut self, value: Patch<String>) -> Self {
        self.action = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn r#match(mut self, value: Patch<BgpRouteMapRedistSimpleMatch>) -> Self {
        self.r#match = value;
        self
    }
    pub fn name(mut self, value: i64) -> Self {
        self.name = Some(value);
        self
    }
    pub fn set(mut self, value: Patch<BgpRouteMapRedistSetToBgp>) -> Self {
        self.set = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpRouteMapRedistConnStaticToBgpEntry> {
        Ok(BgpRouteMapRedistConnStaticToBgpEntry {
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
impl fmt::Debug for BgpRouteMapRedistConnStaticToBgpEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistConnStaticToBgpEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapRedistConnStaticToBgpEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistConnStaticToBgpEntry([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map_redistribution.BgpRouteMapRedistConnStaticToOspf`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapRedistConnStaticToOspf {
    #[serde(rename = "route_map", default)]
    pub route_map: Patch<Vec<BgpRouteMapRedistConnStaticToOspfEntry>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapRedistConnStaticToOspf {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["route_map"];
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
        if !self.route_map.is_unset() {
            map.serialize_entry("route_map", &self.route_map)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpRouteMapRedistConnStaticToOspf {
    pub fn builder() -> BgpRouteMapRedistConnStaticToOspfBuilder {
        <BgpRouteMapRedistConnStaticToOspfBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapRedistConnStaticToOspfBuilder {
    route_map: Patch<Vec<BgpRouteMapRedistConnStaticToOspfEntry>>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapRedistConnStaticToOspfBuilder {
    pub fn route_map(mut self, value: Patch<Vec<BgpRouteMapRedistConnStaticToOspfEntry>>) -> Self {
        self.route_map = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpRouteMapRedistConnStaticToOspf> {
        Ok(BgpRouteMapRedistConnStaticToOspf {
            route_map: self.route_map,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRouteMapRedistConnStaticToOspfBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistConnStaticToOspfBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapRedistConnStaticToOspf {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistConnStaticToOspf([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map_redistribution.BgpRouteMapRedistConnStaticToOspfEntry`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapRedistConnStaticToOspfEntry {
    #[serde(rename = "action", default)]
    pub action: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "match", default)]
    pub r#match: Patch<BgpRouteMapRedistSimpleMatch>,
    #[serde(rename = "name")]
    pub name: i64,
    #[serde(rename = "set", default)]
    pub set: Patch<BgpRouteMapRedistSetToOspf>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapRedistConnStaticToOspfEntry {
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
impl BgpRouteMapRedistConnStaticToOspfEntry {
    pub fn builder() -> BgpRouteMapRedistConnStaticToOspfEntryBuilder {
        <BgpRouteMapRedistConnStaticToOspfEntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapRedistConnStaticToOspfEntryBuilder {
    action: Patch<String>,
    description: Patch<String>,
    r#match: Patch<BgpRouteMapRedistSimpleMatch>,
    name: Option<i64>,
    set: Patch<BgpRouteMapRedistSetToOspf>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapRedistConnStaticToOspfEntryBuilder {
    pub fn action(mut self, value: Patch<String>) -> Self {
        self.action = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn r#match(mut self, value: Patch<BgpRouteMapRedistSimpleMatch>) -> Self {
        self.r#match = value;
        self
    }
    pub fn name(mut self, value: i64) -> Self {
        self.name = Some(value);
        self
    }
    pub fn set(mut self, value: Patch<BgpRouteMapRedistSetToOspf>) -> Self {
        self.set = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpRouteMapRedistConnStaticToOspfEntry> {
        Ok(BgpRouteMapRedistConnStaticToOspfEntry {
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
impl fmt::Debug for BgpRouteMapRedistConnStaticToOspfEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistConnStaticToOspfEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapRedistConnStaticToOspfEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistConnStaticToOspfEntry([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map_redistribution.BgpRouteMapRedistConnStaticToRib`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapRedistConnStaticToRib {
    #[serde(rename = "route_map", default)]
    pub route_map: Patch<Vec<BgpRouteMapRedistConnStaticToRibEntry>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapRedistConnStaticToRib {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["route_map"];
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
        if !self.route_map.is_unset() {
            map.serialize_entry("route_map", &self.route_map)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpRouteMapRedistConnStaticToRib {
    pub fn builder() -> BgpRouteMapRedistConnStaticToRibBuilder {
        <BgpRouteMapRedistConnStaticToRibBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapRedistConnStaticToRibBuilder {
    route_map: Patch<Vec<BgpRouteMapRedistConnStaticToRibEntry>>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapRedistConnStaticToRibBuilder {
    pub fn route_map(mut self, value: Patch<Vec<BgpRouteMapRedistConnStaticToRibEntry>>) -> Self {
        self.route_map = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpRouteMapRedistConnStaticToRib> {
        Ok(BgpRouteMapRedistConnStaticToRib {
            route_map: self.route_map,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRouteMapRedistConnStaticToRibBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistConnStaticToRibBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapRedistConnStaticToRib {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistConnStaticToRib([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map_redistribution.BgpRouteMapRedistConnStaticToRibEntry`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapRedistConnStaticToRibEntry {
    #[serde(rename = "action", default)]
    pub action: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "match", default)]
    pub r#match: Patch<BgpRouteMapRedistSimpleMatch>,
    #[serde(rename = "name")]
    pub name: i64,
    #[serde(rename = "set", default)]
    pub set: Patch<BgpRouteMapRedistSetToRib>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapRedistConnStaticToRibEntry {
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
impl BgpRouteMapRedistConnStaticToRibEntry {
    pub fn builder() -> BgpRouteMapRedistConnStaticToRibEntryBuilder {
        <BgpRouteMapRedistConnStaticToRibEntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapRedistConnStaticToRibEntryBuilder {
    action: Patch<String>,
    description: Patch<String>,
    r#match: Patch<BgpRouteMapRedistSimpleMatch>,
    name: Option<i64>,
    set: Patch<BgpRouteMapRedistSetToRib>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapRedistConnStaticToRibEntryBuilder {
    pub fn action(mut self, value: Patch<String>) -> Self {
        self.action = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn r#match(mut self, value: Patch<BgpRouteMapRedistSimpleMatch>) -> Self {
        self.r#match = value;
        self
    }
    pub fn name(mut self, value: i64) -> Self {
        self.name = Some(value);
        self
    }
    pub fn set(mut self, value: Patch<BgpRouteMapRedistSetToRib>) -> Self {
        self.set = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpRouteMapRedistConnStaticToRibEntry> {
        Ok(BgpRouteMapRedistConnStaticToRibEntry {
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
impl fmt::Debug for BgpRouteMapRedistConnStaticToRibEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistConnStaticToRibEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapRedistConnStaticToRibEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistConnStaticToRibEntry([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map_redistribution.BgpRouteMapRedistConnectedStaticSource`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapRedistConnectedStaticSource {
    #[serde(rename = "bgp", default)]
    pub bgp: Patch<BgpRouteMapRedistConnStaticToBgp>,
    #[serde(rename = "ospf", default)]
    pub ospf: Patch<BgpRouteMapRedistConnStaticToOspf>,
    #[serde(rename = "rib", default)]
    pub rib: Patch<BgpRouteMapRedistConnStaticToRib>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapRedistConnectedStaticSource {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["bgp", "ospf", "rib"];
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
        if !self.bgp.is_unset() {
            map.serialize_entry("bgp", &self.bgp)?;
        }
        if !self.ospf.is_unset() {
            map.serialize_entry("ospf", &self.ospf)?;
        }
        if !self.rib.is_unset() {
            map.serialize_entry("rib", &self.rib)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpRouteMapRedistConnectedStaticSource {
    pub fn builder() -> BgpRouteMapRedistConnectedStaticSourceBuilder {
        <BgpRouteMapRedistConnectedStaticSourceBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapRedistConnectedStaticSourceBuilder {
    bgp: Patch<BgpRouteMapRedistConnStaticToBgp>,
    ospf: Patch<BgpRouteMapRedistConnStaticToOspf>,
    rib: Patch<BgpRouteMapRedistConnStaticToRib>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapRedistConnectedStaticSourceBuilder {
    pub fn bgp(mut self, value: Patch<BgpRouteMapRedistConnStaticToBgp>) -> Self {
        self.bgp = value;
        self
    }
    pub fn ospf(mut self, value: Patch<BgpRouteMapRedistConnStaticToOspf>) -> Self {
        self.ospf = value;
        self
    }
    pub fn rib(mut self, value: Patch<BgpRouteMapRedistConnStaticToRib>) -> Self {
        self.rib = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpRouteMapRedistConnectedStaticSource> {
        Ok(BgpRouteMapRedistConnectedStaticSource {
            bgp: self.bgp,
            ospf: self.ospf,
            rib: self.rib,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRouteMapRedistConnectedStaticSourceBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistConnectedStaticSourceBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapRedistConnectedStaticSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistConnectedStaticSource([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map_redistribution.BgpRouteMapRedistOspfSource`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapRedistOspfSource {
    #[serde(rename = "bgp", default)]
    pub bgp: Patch<BgpRouteMapRedistOspfToBgp>,
    #[serde(rename = "rib", default)]
    pub rib: Patch<BgpRouteMapRedistOspfToRib>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapRedistOspfSource {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["bgp", "rib"];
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
        if !self.bgp.is_unset() {
            map.serialize_entry("bgp", &self.bgp)?;
        }
        if !self.rib.is_unset() {
            map.serialize_entry("rib", &self.rib)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpRouteMapRedistOspfSource {
    pub fn builder() -> BgpRouteMapRedistOspfSourceBuilder {
        <BgpRouteMapRedistOspfSourceBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapRedistOspfSourceBuilder {
    bgp: Patch<BgpRouteMapRedistOspfToBgp>,
    rib: Patch<BgpRouteMapRedistOspfToRib>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapRedistOspfSourceBuilder {
    pub fn bgp(mut self, value: Patch<BgpRouteMapRedistOspfToBgp>) -> Self {
        self.bgp = value;
        self
    }
    pub fn rib(mut self, value: Patch<BgpRouteMapRedistOspfToRib>) -> Self {
        self.rib = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpRouteMapRedistOspfSource> {
        Ok(BgpRouteMapRedistOspfSource {
            bgp: self.bgp,
            rib: self.rib,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRouteMapRedistOspfSourceBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistOspfSourceBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapRedistOspfSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistOspfSource([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map_redistribution.BgpRouteMapRedistOspfToBgp`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapRedistOspfToBgp {
    #[serde(rename = "route_map", default)]
    pub route_map: Patch<Vec<BgpRouteMapRedistOspfToBgpEntry>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapRedistOspfToBgp {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["route_map"];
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
        if !self.route_map.is_unset() {
            map.serialize_entry("route_map", &self.route_map)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpRouteMapRedistOspfToBgp {
    pub fn builder() -> BgpRouteMapRedistOspfToBgpBuilder {
        <BgpRouteMapRedistOspfToBgpBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapRedistOspfToBgpBuilder {
    route_map: Patch<Vec<BgpRouteMapRedistOspfToBgpEntry>>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapRedistOspfToBgpBuilder {
    pub fn route_map(mut self, value: Patch<Vec<BgpRouteMapRedistOspfToBgpEntry>>) -> Self {
        self.route_map = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpRouteMapRedistOspfToBgp> {
        Ok(BgpRouteMapRedistOspfToBgp {
            route_map: self.route_map,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRouteMapRedistOspfToBgpBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistOspfToBgpBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapRedistOspfToBgp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistOspfToBgp([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map_redistribution.BgpRouteMapRedistOspfToBgpEntry`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapRedistOspfToBgpEntry {
    #[serde(rename = "action", default)]
    pub action: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "match", default)]
    pub r#match: Patch<BgpRouteMapRedistOspfMatch>,
    #[serde(rename = "name")]
    pub name: i64,
    #[serde(rename = "set", default)]
    pub set: Patch<BgpRouteMapRedistSetToBgp>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapRedistOspfToBgpEntry {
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
impl BgpRouteMapRedistOspfToBgpEntry {
    pub fn builder() -> BgpRouteMapRedistOspfToBgpEntryBuilder {
        <BgpRouteMapRedistOspfToBgpEntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapRedistOspfToBgpEntryBuilder {
    action: Patch<String>,
    description: Patch<String>,
    r#match: Patch<BgpRouteMapRedistOspfMatch>,
    name: Option<i64>,
    set: Patch<BgpRouteMapRedistSetToBgp>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapRedistOspfToBgpEntryBuilder {
    pub fn action(mut self, value: Patch<String>) -> Self {
        self.action = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn r#match(mut self, value: Patch<BgpRouteMapRedistOspfMatch>) -> Self {
        self.r#match = value;
        self
    }
    pub fn name(mut self, value: i64) -> Self {
        self.name = Some(value);
        self
    }
    pub fn set(mut self, value: Patch<BgpRouteMapRedistSetToBgp>) -> Self {
        self.set = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpRouteMapRedistOspfToBgpEntry> {
        Ok(BgpRouteMapRedistOspfToBgpEntry {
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
impl fmt::Debug for BgpRouteMapRedistOspfToBgpEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistOspfToBgpEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapRedistOspfToBgpEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistOspfToBgpEntry([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map_redistribution.BgpRouteMapRedistOspfToRib`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapRedistOspfToRib {
    #[serde(rename = "route_map", default)]
    pub route_map: Patch<Vec<BgpRouteMapRedistOspfToRibEntry>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapRedistOspfToRib {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["route_map"];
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
        if !self.route_map.is_unset() {
            map.serialize_entry("route_map", &self.route_map)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpRouteMapRedistOspfToRib {
    pub fn builder() -> BgpRouteMapRedistOspfToRibBuilder {
        <BgpRouteMapRedistOspfToRibBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapRedistOspfToRibBuilder {
    route_map: Patch<Vec<BgpRouteMapRedistOspfToRibEntry>>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapRedistOspfToRibBuilder {
    pub fn route_map(mut self, value: Patch<Vec<BgpRouteMapRedistOspfToRibEntry>>) -> Self {
        self.route_map = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpRouteMapRedistOspfToRib> {
        Ok(BgpRouteMapRedistOspfToRib {
            route_map: self.route_map,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRouteMapRedistOspfToRibBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistOspfToRibBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapRedistOspfToRib {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistOspfToRib([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map_redistribution.BgpRouteMapRedistOspfToRibEntry`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapRedistOspfToRibEntry {
    #[serde(rename = "action", default)]
    pub action: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "match", default)]
    pub r#match: Patch<BgpRouteMapRedistOspfMatch>,
    #[serde(rename = "name")]
    pub name: i64,
    #[serde(rename = "set", default)]
    pub set: Patch<BgpRouteMapRedistSetToRib>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapRedistOspfToRibEntry {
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
impl BgpRouteMapRedistOspfToRibEntry {
    pub fn builder() -> BgpRouteMapRedistOspfToRibEntryBuilder {
        <BgpRouteMapRedistOspfToRibEntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapRedistOspfToRibEntryBuilder {
    action: Patch<String>,
    description: Patch<String>,
    r#match: Patch<BgpRouteMapRedistOspfMatch>,
    name: Option<i64>,
    set: Patch<BgpRouteMapRedistSetToRib>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapRedistOspfToRibEntryBuilder {
    pub fn action(mut self, value: Patch<String>) -> Self {
        self.action = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn r#match(mut self, value: Patch<BgpRouteMapRedistOspfMatch>) -> Self {
        self.r#match = value;
        self
    }
    pub fn name(mut self, value: i64) -> Self {
        self.name = Some(value);
        self
    }
    pub fn set(mut self, value: Patch<BgpRouteMapRedistSetToRib>) -> Self {
        self.set = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpRouteMapRedistOspfToRibEntry> {
        Ok(BgpRouteMapRedistOspfToRibEntry {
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
impl fmt::Debug for BgpRouteMapRedistOspfToRibEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistOspfToRibEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapRedistOspfToRibEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistOspfToRibEntry([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map_redistribution.BgpRouteMapRedistSetAggregator`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapRedistSetAggregator {
    #[serde(rename = "as", default)]
    pub r#as: Patch<i64>,
    #[serde(rename = "router_id", default)]
    pub router_id: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapRedistSetAggregator {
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
impl BgpRouteMapRedistSetAggregator {
    pub fn builder() -> BgpRouteMapRedistSetAggregatorBuilder {
        <BgpRouteMapRedistSetAggregatorBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapRedistSetAggregatorBuilder {
    r#as: Patch<i64>,
    router_id: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapRedistSetAggregatorBuilder {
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
    pub fn build(self) -> crate::Result<BgpRouteMapRedistSetAggregator> {
        Ok(BgpRouteMapRedistSetAggregator {
            r#as: self.r#as,
            router_id: self.router_id,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRouteMapRedistSetAggregatorBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistSetAggregatorBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapRedistSetAggregator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistSetAggregator([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map_redistribution.BgpRouteMapRedistSetIpv4`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapRedistSetIpv4 {
    #[serde(rename = "next_hop", default)]
    pub next_hop: Patch<String>,
    #[serde(rename = "source_address", default)]
    pub source_address: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapRedistSetIpv4 {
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
impl BgpRouteMapRedistSetIpv4 {
    pub fn builder() -> BgpRouteMapRedistSetIpv4Builder {
        <BgpRouteMapRedistSetIpv4Builder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapRedistSetIpv4Builder {
    next_hop: Patch<String>,
    source_address: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapRedistSetIpv4Builder {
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
    pub fn build(self) -> crate::Result<BgpRouteMapRedistSetIpv4> {
        Ok(BgpRouteMapRedistSetIpv4 {
            next_hop: self.next_hop,
            source_address: self.source_address,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRouteMapRedistSetIpv4Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistSetIpv4Builder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapRedistSetIpv4 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistSetIpv4([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map_redistribution.BgpRouteMapRedistSetMetric`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapRedistSetMetric {
    #[serde(rename = "action", default)]
    pub action: Patch<String>,
    #[serde(rename = "value", default)]
    pub value: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapRedistSetMetric {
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
impl BgpRouteMapRedistSetMetric {
    pub fn builder() -> BgpRouteMapRedistSetMetricBuilder {
        <BgpRouteMapRedistSetMetricBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapRedistSetMetricBuilder {
    action: Patch<String>,
    value: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapRedistSetMetricBuilder {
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
    pub fn build(self) -> crate::Result<BgpRouteMapRedistSetMetric> {
        Ok(BgpRouteMapRedistSetMetric {
            action: self.action,
            value: self.value,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRouteMapRedistSetMetricBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistSetMetricBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapRedistSetMetric {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistSetMetric([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map_redistribution.BgpRouteMapRedistSetToBgp`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapRedistSetToBgp {
    #[serde(rename = "aggregator", default)]
    pub aggregator: Patch<BgpRouteMapRedistSetAggregator>,
    #[serde(rename = "aspath_exclude", default)]
    pub aspath_exclude: Patch<Vec<BgpRouteMapRedistAsPathNumber>>,
    #[serde(rename = "aspath_prepend", default)]
    pub aspath_prepend: Patch<Vec<BgpRouteMapRedistAsPathNumber>>,
    #[serde(rename = "atomic_aggregate", default)]
    pub atomic_aggregate: Patch<bool>,
    #[serde(rename = "ipv4", default)]
    pub ipv4: Patch<BgpRouteMapRedistSetIpv4>,
    #[serde(rename = "large_community", default)]
    pub large_community: Patch<Vec<String>>,
    #[serde(rename = "local_preference", default)]
    pub local_preference: Patch<i64>,
    #[serde(rename = "metric", default)]
    pub metric: Patch<BgpRouteMapRedistSetMetric>,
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
impl Serialize for BgpRouteMapRedistSetToBgp {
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
impl BgpRouteMapRedistSetToBgp {
    pub fn builder() -> BgpRouteMapRedistSetToBgpBuilder {
        <BgpRouteMapRedistSetToBgpBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapRedistSetToBgpBuilder {
    aggregator: Patch<BgpRouteMapRedistSetAggregator>,
    aspath_exclude: Patch<Vec<BgpRouteMapRedistAsPathNumber>>,
    aspath_prepend: Patch<Vec<BgpRouteMapRedistAsPathNumber>>,
    atomic_aggregate: Patch<bool>,
    ipv4: Patch<BgpRouteMapRedistSetIpv4>,
    large_community: Patch<Vec<String>>,
    local_preference: Patch<i64>,
    metric: Patch<BgpRouteMapRedistSetMetric>,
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
impl BgpRouteMapRedistSetToBgpBuilder {
    pub fn aggregator(mut self, value: Patch<BgpRouteMapRedistSetAggregator>) -> Self {
        self.aggregator = value;
        self
    }
    pub fn aspath_exclude(mut self, value: Patch<Vec<BgpRouteMapRedistAsPathNumber>>) -> Self {
        self.aspath_exclude = value;
        self
    }
    pub fn aspath_prepend(mut self, value: Patch<Vec<BgpRouteMapRedistAsPathNumber>>) -> Self {
        self.aspath_prepend = value;
        self
    }
    pub fn atomic_aggregate(mut self, value: Patch<bool>) -> Self {
        self.atomic_aggregate = value;
        self
    }
    pub fn ipv4(mut self, value: Patch<BgpRouteMapRedistSetIpv4>) -> Self {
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
    pub fn metric(mut self, value: Patch<BgpRouteMapRedistSetMetric>) -> Self {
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
    pub fn build(self) -> crate::Result<BgpRouteMapRedistSetToBgp> {
        Ok(BgpRouteMapRedistSetToBgp {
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
impl fmt::Debug for BgpRouteMapRedistSetToBgpBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistSetToBgpBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapRedistSetToBgp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistSetToBgp([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map_redistribution.BgpRouteMapRedistSetToOspf`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapRedistSetToOspf {
    #[serde(rename = "metric", default)]
    pub metric: Patch<BgpRouteMapRedistSetMetric>,
    #[serde(rename = "metric_type", default)]
    pub metric_type: Patch<String>,
    #[serde(rename = "tag", default)]
    pub tag: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapRedistSetToOspf {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["metric", "metric_type", "tag"];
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
        if !self.metric.is_unset() {
            map.serialize_entry("metric", &self.metric)?;
        }
        if !self.metric_type.is_unset() {
            map.serialize_entry("metric_type", &self.metric_type)?;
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
impl BgpRouteMapRedistSetToOspf {
    pub fn builder() -> BgpRouteMapRedistSetToOspfBuilder {
        <BgpRouteMapRedistSetToOspfBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapRedistSetToOspfBuilder {
    metric: Patch<BgpRouteMapRedistSetMetric>,
    metric_type: Patch<String>,
    tag: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapRedistSetToOspfBuilder {
    pub fn metric(mut self, value: Patch<BgpRouteMapRedistSetMetric>) -> Self {
        self.metric = value;
        self
    }
    pub fn metric_type(mut self, value: Patch<String>) -> Self {
        self.metric_type = value;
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
    pub fn build(self) -> crate::Result<BgpRouteMapRedistSetToOspf> {
        Ok(BgpRouteMapRedistSetToOspf {
            metric: self.metric,
            metric_type: self.metric_type,
            tag: self.tag,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRouteMapRedistSetToOspfBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistSetToOspfBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapRedistSetToOspf {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistSetToOspf([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map_redistribution.BgpRouteMapRedistSetToRib`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapRedistSetToRib {
    #[serde(rename = "source_address", default)]
    pub source_address: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapRedistSetToRib {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["source_address"];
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
        if !self.source_address.is_unset() {
            map.serialize_entry("source_address", &self.source_address)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpRouteMapRedistSetToRib {
    pub fn builder() -> BgpRouteMapRedistSetToRibBuilder {
        <BgpRouteMapRedistSetToRibBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapRedistSetToRibBuilder {
    source_address: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapRedistSetToRibBuilder {
    pub fn source_address(mut self, value: Patch<String>) -> Self {
        self.source_address = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpRouteMapRedistSetToRib> {
        Ok(BgpRouteMapRedistSetToRib {
            source_address: self.source_address,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRouteMapRedistSetToRibBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistSetToRibBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapRedistSetToRib {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistSetToRib([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map_redistribution.BgpRouteMapRedistSimpleMatch`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapRedistSimpleMatch {
    #[serde(rename = "interface", default)]
    pub interface: Patch<String>,
    #[serde(rename = "ipv4", default)]
    pub ipv4: Patch<BgpRouteMapRedistSimpleMatchIpv4>,
    #[serde(rename = "metric", default)]
    pub metric: Patch<i64>,
    #[serde(rename = "tag", default)]
    pub tag: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapRedistSimpleMatch {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["interface", "ipv4", "metric", "tag"];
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
        if !self.interface.is_unset() {
            map.serialize_entry("interface", &self.interface)?;
        }
        if !self.ipv4.is_unset() {
            map.serialize_entry("ipv4", &self.ipv4)?;
        }
        if !self.metric.is_unset() {
            map.serialize_entry("metric", &self.metric)?;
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
impl BgpRouteMapRedistSimpleMatch {
    pub fn builder() -> BgpRouteMapRedistSimpleMatchBuilder {
        <BgpRouteMapRedistSimpleMatchBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapRedistSimpleMatchBuilder {
    interface: Patch<String>,
    ipv4: Patch<BgpRouteMapRedistSimpleMatchIpv4>,
    metric: Patch<i64>,
    tag: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapRedistSimpleMatchBuilder {
    pub fn interface(mut self, value: Patch<String>) -> Self {
        self.interface = value;
        self
    }
    pub fn ipv4(mut self, value: Patch<BgpRouteMapRedistSimpleMatchIpv4>) -> Self {
        self.ipv4 = value;
        self
    }
    pub fn metric(mut self, value: Patch<i64>) -> Self {
        self.metric = value;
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
    pub fn build(self) -> crate::Result<BgpRouteMapRedistSimpleMatch> {
        Ok(BgpRouteMapRedistSimpleMatch {
            interface: self.interface,
            ipv4: self.ipv4,
            metric: self.metric,
            tag: self.tag,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRouteMapRedistSimpleMatchBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistSimpleMatchBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapRedistSimpleMatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistSimpleMatch([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map_redistribution.BgpRouteMapRedistSimpleMatchIpv4`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapRedistSimpleMatchIpv4 {
    #[serde(rename = "address", default)]
    pub address: Patch<BgpRouteMapRedistMatchList>,
    #[serde(rename = "next_hop", default)]
    pub next_hop: Patch<BgpRouteMapRedistMatchList>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapRedistSimpleMatchIpv4 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["address", "next_hop"];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpRouteMapRedistSimpleMatchIpv4 {
    pub fn builder() -> BgpRouteMapRedistSimpleMatchIpv4Builder {
        <BgpRouteMapRedistSimpleMatchIpv4Builder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapRedistSimpleMatchIpv4Builder {
    address: Patch<BgpRouteMapRedistMatchList>,
    next_hop: Patch<BgpRouteMapRedistMatchList>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapRedistSimpleMatchIpv4Builder {
    pub fn address(mut self, value: Patch<BgpRouteMapRedistMatchList>) -> Self {
        self.address = value;
        self
    }
    pub fn next_hop(mut self, value: Patch<BgpRouteMapRedistMatchList>) -> Self {
        self.next_hop = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpRouteMapRedistSimpleMatchIpv4> {
        Ok(BgpRouteMapRedistSimpleMatchIpv4 {
            address: self.address,
            next_hop: self.next_hop,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRouteMapRedistSimpleMatchIpv4Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistSimpleMatchIpv4Builder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapRedistSimpleMatchIpv4 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistSimpleMatchIpv4([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map_redistribution.BgpRouteMapRedistributionBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapRedistributionBaseModel {
    #[serde(rename = "bgp", default)]
    pub bgp: Patch<BgpRouteMapRedistBgpSource>,
    #[serde(rename = "connected_static", default)]
    pub connected_static: Patch<BgpRouteMapRedistConnectedStaticSource>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "ospf", default)]
    pub ospf: Patch<BgpRouteMapRedistOspfSource>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapRedistributionBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "bgp",
            "connected_static",
            "device",
            "folder",
            "name",
            "ospf",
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
        if !self.bgp.is_unset() {
            map.serialize_entry("bgp", &self.bgp)?;
        }
        if !self.connected_static.is_unset() {
            map.serialize_entry("connected_static", &self.connected_static)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.ospf.is_unset() {
            map.serialize_entry("ospf", &self.ospf)?;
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
impl BgpRouteMapRedistributionBaseModel {
    pub fn builder() -> BgpRouteMapRedistributionBaseModelBuilder {
        <BgpRouteMapRedistributionBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapRedistributionBaseModelBuilder {
    bgp: Patch<BgpRouteMapRedistBgpSource>,
    connected_static: Patch<BgpRouteMapRedistConnectedStaticSource>,
    device: Patch<String>,
    folder: Patch<String>,
    name: Option<String>,
    ospf: Patch<BgpRouteMapRedistOspfSource>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapRedistributionBaseModelBuilder {
    pub fn bgp(mut self, value: Patch<BgpRouteMapRedistBgpSource>) -> Self {
        self.bgp = value;
        self
    }
    pub fn connected_static(
        mut self,
        value: Patch<BgpRouteMapRedistConnectedStaticSource>,
    ) -> Self {
        self.connected_static = value;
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
    pub fn ospf(mut self, value: Patch<BgpRouteMapRedistOspfSource>) -> Self {
        self.ospf = value;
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
    pub fn build(self) -> crate::Result<BgpRouteMapRedistributionBaseModel> {
        Ok(BgpRouteMapRedistributionBaseModel {
            bgp: self.bgp,
            connected_static: self.connected_static,
            device: self.device,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ospf: self.ospf,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRouteMapRedistributionBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistributionBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapRedistributionBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistributionBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map_redistribution.BgpRouteMapRedistributionCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapRedistributionCreateModel {
    #[serde(rename = "bgp", default)]
    pub bgp: Patch<BgpRouteMapRedistBgpSource>,
    #[serde(rename = "connected_static", default)]
    pub connected_static: Patch<BgpRouteMapRedistConnectedStaticSource>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "ospf", default)]
    pub ospf: Patch<BgpRouteMapRedistOspfSource>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapRedistributionCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "bgp",
            "connected_static",
            "device",
            "folder",
            "name",
            "ospf",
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
        if !self.bgp.is_unset() {
            map.serialize_entry("bgp", &self.bgp)?;
        }
        if !self.connected_static.is_unset() {
            map.serialize_entry("connected_static", &self.connected_static)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.ospf.is_unset() {
            map.serialize_entry("ospf", &self.ospf)?;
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
impl BgpRouteMapRedistributionCreateModel {
    pub fn builder() -> BgpRouteMapRedistributionCreateModelBuilder {
        <BgpRouteMapRedistributionCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapRedistributionCreateModelBuilder {
    bgp: Patch<BgpRouteMapRedistBgpSource>,
    connected_static: Patch<BgpRouteMapRedistConnectedStaticSource>,
    device: Patch<String>,
    folder: Patch<String>,
    name: Option<String>,
    ospf: Patch<BgpRouteMapRedistOspfSource>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapRedistributionCreateModelBuilder {
    pub fn bgp(mut self, value: Patch<BgpRouteMapRedistBgpSource>) -> Self {
        self.bgp = value;
        self
    }
    pub fn connected_static(
        mut self,
        value: Patch<BgpRouteMapRedistConnectedStaticSource>,
    ) -> Self {
        self.connected_static = value;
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
    pub fn ospf(mut self, value: Patch<BgpRouteMapRedistOspfSource>) -> Self {
        self.ospf = value;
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
    pub fn build(self) -> crate::Result<BgpRouteMapRedistributionCreateModel> {
        Ok(BgpRouteMapRedistributionCreateModel {
            bgp: self.bgp,
            connected_static: self.connected_static,
            device: self.device,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ospf: self.ospf,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRouteMapRedistributionCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistributionCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapRedistributionCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistributionCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map_redistribution.BgpRouteMapRedistributionResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapRedistributionResponseModel {
    #[serde(rename = "bgp", default)]
    pub bgp: Patch<BgpRouteMapRedistBgpSource>,
    #[serde(rename = "connected_static", default)]
    pub connected_static: Patch<BgpRouteMapRedistConnectedStaticSource>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "ospf", default)]
    pub ospf: Patch<BgpRouteMapRedistOspfSource>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapRedistributionResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "bgp",
            "connected_static",
            "device",
            "folder",
            "id",
            "name",
            "ospf",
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
        if !self.bgp.is_unset() {
            map.serialize_entry("bgp", &self.bgp)?;
        }
        if !self.connected_static.is_unset() {
            map.serialize_entry("connected_static", &self.connected_static)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        if !self.ospf.is_unset() {
            map.serialize_entry("ospf", &self.ospf)?;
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
impl BgpRouteMapRedistributionResponseModel {
    pub fn builder() -> BgpRouteMapRedistributionResponseModelBuilder {
        <BgpRouteMapRedistributionResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapRedistributionResponseModelBuilder {
    bgp: Patch<BgpRouteMapRedistBgpSource>,
    connected_static: Patch<BgpRouteMapRedistConnectedStaticSource>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    ospf: Patch<BgpRouteMapRedistOspfSource>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapRedistributionResponseModelBuilder {
    pub fn bgp(mut self, value: Patch<BgpRouteMapRedistBgpSource>) -> Self {
        self.bgp = value;
        self
    }
    pub fn connected_static(
        mut self,
        value: Patch<BgpRouteMapRedistConnectedStaticSource>,
    ) -> Self {
        self.connected_static = value;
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
    pub fn ospf(mut self, value: Patch<BgpRouteMapRedistOspfSource>) -> Self {
        self.ospf = value;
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
    pub fn build(self) -> crate::Result<BgpRouteMapRedistributionResponseModel> {
        Ok(BgpRouteMapRedistributionResponseModel {
            bgp: self.bgp,
            connected_static: self.connected_static,
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ospf: self.ospf,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRouteMapRedistributionResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistributionResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapRedistributionResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistributionResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_route_map_redistribution.BgpRouteMapRedistributionUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMapRedistributionUpdateModel {
    #[serde(rename = "bgp", default)]
    pub bgp: Patch<BgpRouteMapRedistBgpSource>,
    #[serde(rename = "connected_static", default)]
    pub connected_static: Patch<BgpRouteMapRedistConnectedStaticSource>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "ospf", default)]
    pub ospf: Patch<BgpRouteMapRedistOspfSource>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMapRedistributionUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "bgp",
            "connected_static",
            "device",
            "folder",
            "id",
            "name",
            "ospf",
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
        if !self.bgp.is_unset() {
            map.serialize_entry("bgp", &self.bgp)?;
        }
        if !self.connected_static.is_unset() {
            map.serialize_entry("connected_static", &self.connected_static)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        if !self.ospf.is_unset() {
            map.serialize_entry("ospf", &self.ospf)?;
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
impl BgpRouteMapRedistributionUpdateModel {
    pub fn builder() -> BgpRouteMapRedistributionUpdateModelBuilder {
        <BgpRouteMapRedistributionUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapRedistributionUpdateModelBuilder {
    bgp: Patch<BgpRouteMapRedistBgpSource>,
    connected_static: Patch<BgpRouteMapRedistConnectedStaticSource>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    ospf: Patch<BgpRouteMapRedistOspfSource>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapRedistributionUpdateModelBuilder {
    pub fn bgp(mut self, value: Patch<BgpRouteMapRedistBgpSource>) -> Self {
        self.bgp = value;
        self
    }
    pub fn connected_static(
        mut self,
        value: Patch<BgpRouteMapRedistConnectedStaticSource>,
    ) -> Self {
        self.connected_static = value;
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
    pub fn ospf(mut self, value: Patch<BgpRouteMapRedistOspfSource>) -> Self {
        self.ospf = value;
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
    pub fn build(self) -> crate::Result<BgpRouteMapRedistributionUpdateModel> {
        Ok(BgpRouteMapRedistributionUpdateModel {
            bgp: self.bgp,
            connected_static: self.connected_static,
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ospf: self.ospf,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRouteMapRedistributionUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistributionUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMapRedistributionUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapRedistributionUpdateModel([REDACTED])")
    }
}
