//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.network.logical_router`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.RoutingStackEnum`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RoutingStackEnum {
    Legacy,
    Advanced,
    Unknown(String),
}
impl RoutingStackEnum {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Legacy => "legacy",
            Self::Advanced => "advanced",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for RoutingStackEnum {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for RoutingStackEnum {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "legacy" => Self::Legacy,
            "advanced" => Self::Advanced,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for RoutingStackEnum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RoutingStackEnum([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.AdminDists`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AdminDists {
    #[serde(rename = "bgp_external", default)]
    pub bgp_external: Patch<i64>,
    #[serde(rename = "bgp_internal", default)]
    pub bgp_internal: Patch<i64>,
    #[serde(rename = "bgp_local", default)]
    pub bgp_local: Patch<i64>,
    #[serde(rename = "ospf_ext", default)]
    pub ospf_ext: Patch<i64>,
    #[serde(rename = "ospf_inter", default)]
    pub ospf_inter: Patch<i64>,
    #[serde(rename = "ospf_intra", default)]
    pub ospf_intra: Patch<i64>,
    #[serde(rename = "ospfv3_ext", default)]
    pub ospfv3_ext: Patch<i64>,
    #[serde(rename = "ospfv3_inter", default)]
    pub ospfv3_inter: Patch<i64>,
    #[serde(rename = "ospfv3_intra", default)]
    pub ospfv3_intra: Patch<i64>,
    #[serde(rename = "rip", default)]
    pub rip: Patch<i64>,
    #[serde(rename = "static", default)]
    pub r#static: Patch<i64>,
    #[serde(rename = "static_ipv6", default)]
    pub static_ipv6: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AdminDists {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "bgp_external",
            "bgp_internal",
            "bgp_local",
            "ospf_ext",
            "ospf_inter",
            "ospf_intra",
            "ospfv3_ext",
            "ospfv3_inter",
            "ospfv3_intra",
            "rip",
            "static",
            "static_ipv6",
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
        if !self.bgp_external.is_unset() {
            map.serialize_entry("bgp_external", &self.bgp_external)?;
        }
        if !self.bgp_internal.is_unset() {
            map.serialize_entry("bgp_internal", &self.bgp_internal)?;
        }
        if !self.bgp_local.is_unset() {
            map.serialize_entry("bgp_local", &self.bgp_local)?;
        }
        if !self.ospf_ext.is_unset() {
            map.serialize_entry("ospf_ext", &self.ospf_ext)?;
        }
        if !self.ospf_inter.is_unset() {
            map.serialize_entry("ospf_inter", &self.ospf_inter)?;
        }
        if !self.ospf_intra.is_unset() {
            map.serialize_entry("ospf_intra", &self.ospf_intra)?;
        }
        if !self.ospfv3_ext.is_unset() {
            map.serialize_entry("ospfv3_ext", &self.ospfv3_ext)?;
        }
        if !self.ospfv3_inter.is_unset() {
            map.serialize_entry("ospfv3_inter", &self.ospfv3_inter)?;
        }
        if !self.ospfv3_intra.is_unset() {
            map.serialize_entry("ospfv3_intra", &self.ospfv3_intra)?;
        }
        if !self.rip.is_unset() {
            map.serialize_entry("rip", &self.rip)?;
        }
        if !self.r#static.is_unset() {
            map.serialize_entry("static", &self.r#static)?;
        }
        if !self.static_ipv6.is_unset() {
            map.serialize_entry("static_ipv6", &self.static_ipv6)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AdminDists {
    pub fn builder() -> AdminDistsBuilder {
        <AdminDistsBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AdminDistsBuilder {
    bgp_external: Patch<i64>,
    bgp_internal: Patch<i64>,
    bgp_local: Patch<i64>,
    ospf_ext: Patch<i64>,
    ospf_inter: Patch<i64>,
    ospf_intra: Patch<i64>,
    ospfv3_ext: Patch<i64>,
    ospfv3_inter: Patch<i64>,
    ospfv3_intra: Patch<i64>,
    rip: Patch<i64>,
    r#static: Patch<i64>,
    static_ipv6: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl AdminDistsBuilder {
    pub fn bgp_external(mut self, value: Patch<i64>) -> Self {
        self.bgp_external = value;
        self
    }
    pub fn bgp_internal(mut self, value: Patch<i64>) -> Self {
        self.bgp_internal = value;
        self
    }
    pub fn bgp_local(mut self, value: Patch<i64>) -> Self {
        self.bgp_local = value;
        self
    }
    pub fn ospf_ext(mut self, value: Patch<i64>) -> Self {
        self.ospf_ext = value;
        self
    }
    pub fn ospf_inter(mut self, value: Patch<i64>) -> Self {
        self.ospf_inter = value;
        self
    }
    pub fn ospf_intra(mut self, value: Patch<i64>) -> Self {
        self.ospf_intra = value;
        self
    }
    pub fn ospfv3_ext(mut self, value: Patch<i64>) -> Self {
        self.ospfv3_ext = value;
        self
    }
    pub fn ospfv3_inter(mut self, value: Patch<i64>) -> Self {
        self.ospfv3_inter = value;
        self
    }
    pub fn ospfv3_intra(mut self, value: Patch<i64>) -> Self {
        self.ospfv3_intra = value;
        self
    }
    pub fn rip(mut self, value: Patch<i64>) -> Self {
        self.rip = value;
        self
    }
    pub fn r#static(mut self, value: Patch<i64>) -> Self {
        self.r#static = value;
        self
    }
    pub fn static_ipv6(mut self, value: Patch<i64>) -> Self {
        self.static_ipv6 = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AdminDists> {
        Ok(AdminDists {
            bgp_external: self.bgp_external,
            bgp_internal: self.bgp_internal,
            bgp_local: self.bgp_local,
            ospf_ext: self.ospf_ext,
            ospf_inter: self.ospf_inter,
            ospf_intra: self.ospf_intra,
            ospfv3_ext: self.ospfv3_ext,
            ospfv3_inter: self.ospfv3_inter,
            ospfv3_intra: self.ospfv3_intra,
            rip: self.rip,
            r#static: self.r#static,
            static_ipv6: self.static_ipv6,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AdminDistsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AdminDistsBuilder([REDACTED])")
    }
}
impl fmt::Debug for AdminDists {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AdminDists([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BfdProfile`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BfdProfile {
    #[serde(rename = "profile", default)]
    pub profile: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BfdProfile {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["profile"];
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
        if !self.profile.is_unset() {
            map.serialize_entry("profile", &self.profile)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BfdProfile {
    pub fn builder() -> BfdProfileBuilder {
        <BfdProfileBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BfdProfileBuilder {
    profile: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BfdProfileBuilder {
    pub fn profile(mut self, value: Patch<String>) -> Self {
        self.profile = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BfdProfile> {
        Ok(BfdProfile {
            profile: self.profile,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BfdProfileBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BfdProfileBuilder([REDACTED])")
    }
}
impl fmt::Debug for BfdProfile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BfdProfile([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BgpAdvertiseNetwork`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpAdvertiseNetwork {
    #[serde(rename = "ipv4", default)]
    pub ipv4: Patch<BgpAdvertiseNetworkFamily>,
    #[serde(rename = "ipv6", default)]
    pub ipv6: Patch<BgpAdvertiseNetworkFamily>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpAdvertiseNetwork {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ipv4", "ipv6"];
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
        if !self.ipv6.is_unset() {
            map.serialize_entry("ipv6", &self.ipv6)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpAdvertiseNetwork {
    pub fn builder() -> BgpAdvertiseNetworkBuilder {
        <BgpAdvertiseNetworkBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpAdvertiseNetworkBuilder {
    ipv4: Patch<BgpAdvertiseNetworkFamily>,
    ipv6: Patch<BgpAdvertiseNetworkFamily>,
    extensions: Extensions<JsonValue>,
}
impl BgpAdvertiseNetworkBuilder {
    pub fn ipv4(mut self, value: Patch<BgpAdvertiseNetworkFamily>) -> Self {
        self.ipv4 = value;
        self
    }
    pub fn ipv6(mut self, value: Patch<BgpAdvertiseNetworkFamily>) -> Self {
        self.ipv6 = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpAdvertiseNetwork> {
        Ok(BgpAdvertiseNetwork {
            ipv4: self.ipv4,
            ipv6: self.ipv6,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpAdvertiseNetworkBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAdvertiseNetworkBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpAdvertiseNetwork {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAdvertiseNetwork([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BgpAdvertiseNetworkEntry`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpAdvertiseNetworkEntry {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpAdvertiseNetworkEntry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name"];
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
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpAdvertiseNetworkEntry {
    pub fn builder() -> BgpAdvertiseNetworkEntryBuilder {
        <BgpAdvertiseNetworkEntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpAdvertiseNetworkEntryBuilder {
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpAdvertiseNetworkEntryBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpAdvertiseNetworkEntry> {
        Ok(BgpAdvertiseNetworkEntry {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpAdvertiseNetworkEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAdvertiseNetworkEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpAdvertiseNetworkEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAdvertiseNetworkEntry([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BgpAdvertiseNetworkFamily`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpAdvertiseNetworkFamily {
    #[serde(rename = "network", default)]
    pub network: Patch<Vec<BgpAdvertiseNetworkEntry>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpAdvertiseNetworkFamily {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["network"];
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
        if !self.network.is_unset() {
            map.serialize_entry("network", &self.network)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpAdvertiseNetworkFamily {
    pub fn builder() -> BgpAdvertiseNetworkFamilyBuilder {
        <BgpAdvertiseNetworkFamilyBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpAdvertiseNetworkFamilyBuilder {
    network: Patch<Vec<BgpAdvertiseNetworkEntry>>,
    extensions: Extensions<JsonValue>,
}
impl BgpAdvertiseNetworkFamilyBuilder {
    pub fn network(mut self, value: Patch<Vec<BgpAdvertiseNetworkEntry>>) -> Self {
        self.network = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpAdvertiseNetworkFamily> {
        Ok(BgpAdvertiseNetworkFamily {
            network: self.network,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpAdvertiseNetworkFamilyBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAdvertiseNetworkFamilyBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpAdvertiseNetworkFamily {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAdvertiseNetworkFamily([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BgpAggregate`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpAggregate {
    #[serde(rename = "aggregate_med", default)]
    pub aggregate_med: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpAggregate {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["aggregate_med"];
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
        if !self.aggregate_med.is_unset() {
            map.serialize_entry("aggregate_med", &self.aggregate_med)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpAggregate {
    pub fn builder() -> BgpAggregateBuilder {
        <BgpAggregateBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpAggregateBuilder {
    aggregate_med: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl BgpAggregateBuilder {
    pub fn aggregate_med(mut self, value: Patch<bool>) -> Self {
        self.aggregate_med = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpAggregate> {
        Ok(BgpAggregate {
            aggregate_med: self.aggregate_med,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpAggregateBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAggregateBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpAggregate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAggregate([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BgpAggregateRoute`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpAggregateRoute {
    #[serde(rename = "as_set", default)]
    pub as_set: Patch<bool>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "same_med", default)]
    pub same_med: Patch<bool>,
    #[serde(rename = "summary_only", default)]
    pub summary_only: Patch<bool>,
    #[serde(rename = "type", default)]
    pub r#type: Patch<BgpAggregateRouteType>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpAggregateRoute {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "as_set",
            "description",
            "enable",
            "name",
            "same_med",
            "summary_only",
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
        if !self.as_set.is_unset() {
            map.serialize_entry("as_set", &self.as_set)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.enable.is_unset() {
            map.serialize_entry("enable", &self.enable)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.same_med.is_unset() {
            map.serialize_entry("same_med", &self.same_med)?;
        }
        if !self.summary_only.is_unset() {
            map.serialize_entry("summary_only", &self.summary_only)?;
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
impl BgpAggregateRoute {
    pub fn builder() -> BgpAggregateRouteBuilder {
        <BgpAggregateRouteBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpAggregateRouteBuilder {
    as_set: Patch<bool>,
    description: Patch<String>,
    enable: Patch<bool>,
    name: Option<String>,
    same_med: Patch<bool>,
    summary_only: Patch<bool>,
    r#type: Patch<BgpAggregateRouteType>,
    extensions: Extensions<JsonValue>,
}
impl BgpAggregateRouteBuilder {
    pub fn as_set(mut self, value: Patch<bool>) -> Self {
        self.as_set = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn same_med(mut self, value: Patch<bool>) -> Self {
        self.same_med = value;
        self
    }
    pub fn summary_only(mut self, value: Patch<bool>) -> Self {
        self.summary_only = value;
        self
    }
    pub fn r#type(mut self, value: Patch<BgpAggregateRouteType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpAggregateRoute> {
        Ok(BgpAggregateRoute {
            as_set: self.as_set,
            description: self.description,
            enable: self.enable,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            same_med: self.same_med,
            summary_only: self.summary_only,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpAggregateRouteBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAggregateRouteBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpAggregateRoute {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAggregateRoute([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BgpAggregateRouteType`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpAggregateRouteType {
    #[serde(rename = "ipv4", default)]
    pub ipv4: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "ipv6", default)]
    pub ipv6: Patch<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpAggregateRouteType {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ipv4", "ipv6"];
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
        if !self.ipv6.is_unset() {
            map.serialize_entry("ipv6", &self.ipv6)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpAggregateRouteType {
    pub fn builder() -> BgpAggregateRouteTypeBuilder {
        <BgpAggregateRouteTypeBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpAggregateRouteTypeBuilder {
    ipv4: Patch<TypedMap<JsonValue>>,
    ipv6: Patch<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl BgpAggregateRouteTypeBuilder {
    pub fn ipv4(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.ipv4 = value;
        self
    }
    pub fn ipv6(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.ipv6 = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpAggregateRouteType> {
        Ok(BgpAggregateRouteType {
            ipv4: self.ipv4,
            ipv6: self.ipv6,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpAggregateRouteTypeBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAggregateRouteTypeBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpAggregateRouteType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpAggregateRouteType([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BgpConfig`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpConfig {
    #[serde(rename = "advertise_network", default)]
    pub advertise_network: Patch<BgpAdvertiseNetwork>,
    #[serde(rename = "aggregate", default)]
    pub aggregate: Patch<BgpAggregate>,
    #[serde(rename = "aggregate_routes", default)]
    pub aggregate_routes: Patch<Vec<BgpAggregateRoute>>,
    #[serde(rename = "allow_redist_default_route", default)]
    pub allow_redist_default_route: Patch<bool>,
    #[serde(rename = "always_advertise_network_route", default)]
    pub always_advertise_network_route: Patch<bool>,
    #[serde(rename = "as_format", default)]
    pub as_format: Patch<String>,
    #[serde(rename = "confederation_member_as", default)]
    pub confederation_member_as: Patch<String>,
    #[serde(rename = "default_local_preference", default)]
    pub default_local_preference: Patch<i64>,
    #[serde(rename = "ecmp_multi_as", default)]
    pub ecmp_multi_as: Patch<bool>,
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(rename = "enforce_first_as", default)]
    pub enforce_first_as: Patch<bool>,
    #[serde(rename = "fast_external_failover", default)]
    pub fast_external_failover: Patch<bool>,
    #[serde(rename = "global_bfd", default)]
    pub global_bfd: Patch<BfdProfile>,
    #[serde(rename = "graceful_restart", default)]
    pub graceful_restart: Patch<BgpGracefulRestart>,
    #[serde(rename = "graceful_shutdown", default)]
    pub graceful_shutdown: Patch<bool>,
    #[serde(rename = "install_route", default)]
    pub install_route: Patch<bool>,
    #[serde(rename = "local_as", default)]
    pub local_as: Patch<String>,
    #[serde(rename = "med", default)]
    pub med: Patch<BgpMed>,
    #[serde(rename = "peer_group", default)]
    pub peer_group: Patch<Vec<BgpPeerGroup>>,
    #[serde(rename = "policy", default)]
    pub policy: Patch<BgpPolicy>,
    #[serde(rename = "redist_rules", default)]
    pub redist_rules: Patch<Vec<BgpRedistRule>>,
    #[serde(rename = "redistribution_profile", default)]
    pub redistribution_profile: Patch<BgpRedistProfile>,
    #[serde(rename = "reject_default_route", default)]
    pub reject_default_route: Patch<bool>,
    #[serde(rename = "router_id", default)]
    pub router_id: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "advertise_network",
            "aggregate",
            "aggregate_routes",
            "allow_redist_default_route",
            "always_advertise_network_route",
            "as_format",
            "confederation_member_as",
            "default_local_preference",
            "ecmp_multi_as",
            "enable",
            "enforce_first_as",
            "fast_external_failover",
            "global_bfd",
            "graceful_restart",
            "graceful_shutdown",
            "install_route",
            "local_as",
            "med",
            "peer_group",
            "policy",
            "redist_rules",
            "redistribution_profile",
            "reject_default_route",
            "router_id",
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
        if !self.advertise_network.is_unset() {
            map.serialize_entry("advertise_network", &self.advertise_network)?;
        }
        if !self.aggregate.is_unset() {
            map.serialize_entry("aggregate", &self.aggregate)?;
        }
        if !self.aggregate_routes.is_unset() {
            map.serialize_entry("aggregate_routes", &self.aggregate_routes)?;
        }
        if !self.allow_redist_default_route.is_unset() {
            map.serialize_entry(
                "allow_redist_default_route",
                &self.allow_redist_default_route,
            )?;
        }
        if !self.always_advertise_network_route.is_unset() {
            map.serialize_entry(
                "always_advertise_network_route",
                &self.always_advertise_network_route,
            )?;
        }
        if !self.as_format.is_unset() {
            map.serialize_entry("as_format", &self.as_format)?;
        }
        if !self.confederation_member_as.is_unset() {
            map.serialize_entry("confederation_member_as", &self.confederation_member_as)?;
        }
        if !self.default_local_preference.is_unset() {
            map.serialize_entry("default_local_preference", &self.default_local_preference)?;
        }
        if !self.ecmp_multi_as.is_unset() {
            map.serialize_entry("ecmp_multi_as", &self.ecmp_multi_as)?;
        }
        if !self.enable.is_unset() {
            map.serialize_entry("enable", &self.enable)?;
        }
        if !self.enforce_first_as.is_unset() {
            map.serialize_entry("enforce_first_as", &self.enforce_first_as)?;
        }
        if !self.fast_external_failover.is_unset() {
            map.serialize_entry("fast_external_failover", &self.fast_external_failover)?;
        }
        if !self.global_bfd.is_unset() {
            map.serialize_entry("global_bfd", &self.global_bfd)?;
        }
        if !self.graceful_restart.is_unset() {
            map.serialize_entry("graceful_restart", &self.graceful_restart)?;
        }
        if !self.graceful_shutdown.is_unset() {
            map.serialize_entry("graceful_shutdown", &self.graceful_shutdown)?;
        }
        if !self.install_route.is_unset() {
            map.serialize_entry("install_route", &self.install_route)?;
        }
        if !self.local_as.is_unset() {
            map.serialize_entry("local_as", &self.local_as)?;
        }
        if !self.med.is_unset() {
            map.serialize_entry("med", &self.med)?;
        }
        if !self.peer_group.is_unset() {
            map.serialize_entry("peer_group", &self.peer_group)?;
        }
        if !self.policy.is_unset() {
            map.serialize_entry("policy", &self.policy)?;
        }
        if !self.redist_rules.is_unset() {
            map.serialize_entry("redist_rules", &self.redist_rules)?;
        }
        if !self.redistribution_profile.is_unset() {
            map.serialize_entry("redistribution_profile", &self.redistribution_profile)?;
        }
        if !self.reject_default_route.is_unset() {
            map.serialize_entry("reject_default_route", &self.reject_default_route)?;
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
impl BgpConfig {
    pub fn builder() -> BgpConfigBuilder {
        <BgpConfigBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpConfigBuilder {
    advertise_network: Patch<BgpAdvertiseNetwork>,
    aggregate: Patch<BgpAggregate>,
    aggregate_routes: Patch<Vec<BgpAggregateRoute>>,
    allow_redist_default_route: Patch<bool>,
    always_advertise_network_route: Patch<bool>,
    as_format: Patch<String>,
    confederation_member_as: Patch<String>,
    default_local_preference: Patch<i64>,
    ecmp_multi_as: Patch<bool>,
    enable: Patch<bool>,
    enforce_first_as: Patch<bool>,
    fast_external_failover: Patch<bool>,
    global_bfd: Patch<BfdProfile>,
    graceful_restart: Patch<BgpGracefulRestart>,
    graceful_shutdown: Patch<bool>,
    install_route: Patch<bool>,
    local_as: Patch<String>,
    med: Patch<BgpMed>,
    peer_group: Patch<Vec<BgpPeerGroup>>,
    policy: Patch<BgpPolicy>,
    redist_rules: Patch<Vec<BgpRedistRule>>,
    redistribution_profile: Patch<BgpRedistProfile>,
    reject_default_route: Patch<bool>,
    router_id: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpConfigBuilder {
    pub fn advertise_network(mut self, value: Patch<BgpAdvertiseNetwork>) -> Self {
        self.advertise_network = value;
        self
    }
    pub fn aggregate(mut self, value: Patch<BgpAggregate>) -> Self {
        self.aggregate = value;
        self
    }
    pub fn aggregate_routes(mut self, value: Patch<Vec<BgpAggregateRoute>>) -> Self {
        self.aggregate_routes = value;
        self
    }
    pub fn allow_redist_default_route(mut self, value: Patch<bool>) -> Self {
        self.allow_redist_default_route = value;
        self
    }
    pub fn always_advertise_network_route(mut self, value: Patch<bool>) -> Self {
        self.always_advertise_network_route = value;
        self
    }
    pub fn as_format(mut self, value: Patch<String>) -> Self {
        self.as_format = value;
        self
    }
    pub fn confederation_member_as(mut self, value: Patch<String>) -> Self {
        self.confederation_member_as = value;
        self
    }
    pub fn default_local_preference(mut self, value: Patch<i64>) -> Self {
        self.default_local_preference = value;
        self
    }
    pub fn ecmp_multi_as(mut self, value: Patch<bool>) -> Self {
        self.ecmp_multi_as = value;
        self
    }
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn enforce_first_as(mut self, value: Patch<bool>) -> Self {
        self.enforce_first_as = value;
        self
    }
    pub fn fast_external_failover(mut self, value: Patch<bool>) -> Self {
        self.fast_external_failover = value;
        self
    }
    pub fn global_bfd(mut self, value: Patch<BfdProfile>) -> Self {
        self.global_bfd = value;
        self
    }
    pub fn graceful_restart(mut self, value: Patch<BgpGracefulRestart>) -> Self {
        self.graceful_restart = value;
        self
    }
    pub fn graceful_shutdown(mut self, value: Patch<bool>) -> Self {
        self.graceful_shutdown = value;
        self
    }
    pub fn install_route(mut self, value: Patch<bool>) -> Self {
        self.install_route = value;
        self
    }
    pub fn local_as(mut self, value: Patch<String>) -> Self {
        self.local_as = value;
        self
    }
    pub fn med(mut self, value: Patch<BgpMed>) -> Self {
        self.med = value;
        self
    }
    pub fn peer_group(mut self, value: Patch<Vec<BgpPeerGroup>>) -> Self {
        self.peer_group = value;
        self
    }
    pub fn policy(mut self, value: Patch<BgpPolicy>) -> Self {
        self.policy = value;
        self
    }
    pub fn redist_rules(mut self, value: Patch<Vec<BgpRedistRule>>) -> Self {
        self.redist_rules = value;
        self
    }
    pub fn redistribution_profile(mut self, value: Patch<BgpRedistProfile>) -> Self {
        self.redistribution_profile = value;
        self
    }
    pub fn reject_default_route(mut self, value: Patch<bool>) -> Self {
        self.reject_default_route = value;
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
    pub fn build(self) -> crate::Result<BgpConfig> {
        Ok(BgpConfig {
            advertise_network: self.advertise_network,
            aggregate: self.aggregate,
            aggregate_routes: self.aggregate_routes,
            allow_redist_default_route: self.allow_redist_default_route,
            always_advertise_network_route: self.always_advertise_network_route,
            as_format: self.as_format,
            confederation_member_as: self.confederation_member_as,
            default_local_preference: self.default_local_preference,
            ecmp_multi_as: self.ecmp_multi_as,
            enable: self.enable,
            enforce_first_as: self.enforce_first_as,
            fast_external_failover: self.fast_external_failover,
            global_bfd: self.global_bfd,
            graceful_restart: self.graceful_restart,
            graceful_shutdown: self.graceful_shutdown,
            install_route: self.install_route,
            local_as: self.local_as,
            med: self.med,
            peer_group: self.peer_group,
            policy: self.policy,
            redist_rules: self.redist_rules,
            redistribution_profile: self.redistribution_profile,
            reject_default_route: self.reject_default_route,
            router_id: self.router_id,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpConfig([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BgpGracefulRestart`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpGracefulRestart {
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(rename = "local_restart_time", default)]
    pub local_restart_time: Patch<i64>,
    #[serde(rename = "max_peer_restart_time", default)]
    pub max_peer_restart_time: Patch<i64>,
    #[serde(rename = "stale_route_time", default)]
    pub stale_route_time: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpGracefulRestart {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "enable",
            "local_restart_time",
            "max_peer_restart_time",
            "stale_route_time",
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
        if !self.enable.is_unset() {
            map.serialize_entry("enable", &self.enable)?;
        }
        if !self.local_restart_time.is_unset() {
            map.serialize_entry("local_restart_time", &self.local_restart_time)?;
        }
        if !self.max_peer_restart_time.is_unset() {
            map.serialize_entry("max_peer_restart_time", &self.max_peer_restart_time)?;
        }
        if !self.stale_route_time.is_unset() {
            map.serialize_entry("stale_route_time", &self.stale_route_time)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpGracefulRestart {
    pub fn builder() -> BgpGracefulRestartBuilder {
        <BgpGracefulRestartBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpGracefulRestartBuilder {
    enable: Patch<bool>,
    local_restart_time: Patch<i64>,
    max_peer_restart_time: Patch<i64>,
    stale_route_time: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl BgpGracefulRestartBuilder {
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn local_restart_time(mut self, value: Patch<i64>) -> Self {
        self.local_restart_time = value;
        self
    }
    pub fn max_peer_restart_time(mut self, value: Patch<i64>) -> Self {
        self.max_peer_restart_time = value;
        self
    }
    pub fn stale_route_time(mut self, value: Patch<i64>) -> Self {
        self.stale_route_time = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpGracefulRestart> {
        Ok(BgpGracefulRestart {
            enable: self.enable,
            local_restart_time: self.local_restart_time,
            max_peer_restart_time: self.max_peer_restart_time,
            stale_route_time: self.stale_route_time,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpGracefulRestartBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpGracefulRestartBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpGracefulRestart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpGracefulRestart([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BgpMed`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpMed {
    #[serde(rename = "always_compare_med", default)]
    pub always_compare_med: Patch<bool>,
    #[serde(rename = "deterministic_med_comparison", default)]
    pub deterministic_med_comparison: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpMed {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["always_compare_med", "deterministic_med_comparison"];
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
        if !self.always_compare_med.is_unset() {
            map.serialize_entry("always_compare_med", &self.always_compare_med)?;
        }
        if !self.deterministic_med_comparison.is_unset() {
            map.serialize_entry(
                "deterministic_med_comparison",
                &self.deterministic_med_comparison,
            )?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpMed {
    pub fn builder() -> BgpMedBuilder {
        <BgpMedBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpMedBuilder {
    always_compare_med: Patch<bool>,
    deterministic_med_comparison: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl BgpMedBuilder {
    pub fn always_compare_med(mut self, value: Patch<bool>) -> Self {
        self.always_compare_med = value;
        self
    }
    pub fn deterministic_med_comparison(mut self, value: Patch<bool>) -> Self {
        self.deterministic_med_comparison = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpMed> {
        Ok(BgpMed {
            always_compare_med: self.always_compare_med,
            deterministic_med_comparison: self.deterministic_med_comparison,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpMedBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpMedBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpMed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpMed([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BgpPeer`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpPeer {
    #[serde(rename = "bfd", default)]
    pub bfd: Patch<BgpPeerBfd>,
    #[serde(rename = "connection_options", default)]
    pub connection_options: Patch<BgpPeerConnectionOptions>,
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(rename = "enable_mp_bgp", default)]
    pub enable_mp_bgp: Patch<bool>,
    #[serde(rename = "enable_sender_side_loop_detection", default)]
    pub enable_sender_side_loop_detection: Patch<bool>,
    #[serde(rename = "inherit", default)]
    pub inherit: Patch<BgpPeerInherit>,
    #[serde(rename = "local_address", default)]
    pub local_address: Patch<BgpPeerLocalAddress>,
    #[serde(rename = "max_prefixes", default)]
    pub max_prefixes: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "passive", default)]
    pub passive: Patch<bool>,
    #[serde(rename = "peer_address", default)]
    pub peer_address: Patch<BgpPeerAddress>,
    #[serde(rename = "peer_as", default)]
    pub peer_as: Patch<String>,
    #[serde(rename = "peering_type", default)]
    pub peering_type: Patch<String>,
    #[serde(rename = "reflector_client", default)]
    pub reflector_client: Patch<String>,
    #[serde(rename = "subsequent_address_family_identifier", default)]
    pub subsequent_address_family_identifier: Patch<BgpPeerSubsequentAfi>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpPeer {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "bfd",
            "connection_options",
            "enable",
            "enable_mp_bgp",
            "enable_sender_side_loop_detection",
            "inherit",
            "local_address",
            "max_prefixes",
            "name",
            "passive",
            "peer_address",
            "peer_as",
            "peering_type",
            "reflector_client",
            "subsequent_address_family_identifier",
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
        if !self.bfd.is_unset() {
            map.serialize_entry("bfd", &self.bfd)?;
        }
        if !self.connection_options.is_unset() {
            map.serialize_entry("connection_options", &self.connection_options)?;
        }
        if !self.enable.is_unset() {
            map.serialize_entry("enable", &self.enable)?;
        }
        if !self.enable_mp_bgp.is_unset() {
            map.serialize_entry("enable_mp_bgp", &self.enable_mp_bgp)?;
        }
        if !self.enable_sender_side_loop_detection.is_unset() {
            map.serialize_entry(
                "enable_sender_side_loop_detection",
                &self.enable_sender_side_loop_detection,
            )?;
        }
        if !self.inherit.is_unset() {
            map.serialize_entry("inherit", &self.inherit)?;
        }
        if !self.local_address.is_unset() {
            map.serialize_entry("local_address", &self.local_address)?;
        }
        if !self.max_prefixes.is_unset() {
            map.serialize_entry("max_prefixes", &self.max_prefixes)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.passive.is_unset() {
            map.serialize_entry("passive", &self.passive)?;
        }
        if !self.peer_address.is_unset() {
            map.serialize_entry("peer_address", &self.peer_address)?;
        }
        if !self.peer_as.is_unset() {
            map.serialize_entry("peer_as", &self.peer_as)?;
        }
        if !self.peering_type.is_unset() {
            map.serialize_entry("peering_type", &self.peering_type)?;
        }
        if !self.reflector_client.is_unset() {
            map.serialize_entry("reflector_client", &self.reflector_client)?;
        }
        if !self.subsequent_address_family_identifier.is_unset() {
            map.serialize_entry(
                "subsequent_address_family_identifier",
                &self.subsequent_address_family_identifier,
            )?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpPeer {
    pub fn builder() -> BgpPeerBuilder {
        <BgpPeerBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpPeerBuilder {
    bfd: Patch<BgpPeerBfd>,
    connection_options: Patch<BgpPeerConnectionOptions>,
    enable: Patch<bool>,
    enable_mp_bgp: Patch<bool>,
    enable_sender_side_loop_detection: Patch<bool>,
    inherit: Patch<BgpPeerInherit>,
    local_address: Patch<BgpPeerLocalAddress>,
    max_prefixes: Patch<String>,
    name: Option<String>,
    passive: Patch<bool>,
    peer_address: Patch<BgpPeerAddress>,
    peer_as: Patch<String>,
    peering_type: Patch<String>,
    reflector_client: Patch<String>,
    subsequent_address_family_identifier: Patch<BgpPeerSubsequentAfi>,
    extensions: Extensions<JsonValue>,
}
impl BgpPeerBuilder {
    pub fn bfd(mut self, value: Patch<BgpPeerBfd>) -> Self {
        self.bfd = value;
        self
    }
    pub fn connection_options(mut self, value: Patch<BgpPeerConnectionOptions>) -> Self {
        self.connection_options = value;
        self
    }
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn enable_mp_bgp(mut self, value: Patch<bool>) -> Self {
        self.enable_mp_bgp = value;
        self
    }
    pub fn enable_sender_side_loop_detection(mut self, value: Patch<bool>) -> Self {
        self.enable_sender_side_loop_detection = value;
        self
    }
    pub fn inherit(mut self, value: Patch<BgpPeerInherit>) -> Self {
        self.inherit = value;
        self
    }
    pub fn local_address(mut self, value: Patch<BgpPeerLocalAddress>) -> Self {
        self.local_address = value;
        self
    }
    pub fn max_prefixes(mut self, value: Patch<String>) -> Self {
        self.max_prefixes = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn passive(mut self, value: Patch<bool>) -> Self {
        self.passive = value;
        self
    }
    pub fn peer_address(mut self, value: Patch<BgpPeerAddress>) -> Self {
        self.peer_address = value;
        self
    }
    pub fn peer_as(mut self, value: Patch<String>) -> Self {
        self.peer_as = value;
        self
    }
    pub fn peering_type(mut self, value: Patch<String>) -> Self {
        self.peering_type = value;
        self
    }
    pub fn reflector_client(mut self, value: Patch<String>) -> Self {
        self.reflector_client = value;
        self
    }
    pub fn subsequent_address_family_identifier(
        mut self,
        value: Patch<BgpPeerSubsequentAfi>,
    ) -> Self {
        self.subsequent_address_family_identifier = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpPeer> {
        Ok(BgpPeer {
            bfd: self.bfd,
            connection_options: self.connection_options,
            enable: self.enable,
            enable_mp_bgp: self.enable_mp_bgp,
            enable_sender_side_loop_detection: self.enable_sender_side_loop_detection,
            inherit: self.inherit,
            local_address: self.local_address,
            max_prefixes: self.max_prefixes,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            passive: self.passive,
            peer_address: self.peer_address,
            peer_as: self.peer_as,
            peering_type: self.peering_type,
            reflector_client: self.reflector_client,
            subsequent_address_family_identifier: self.subsequent_address_family_identifier,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpPeerBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPeerBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpPeer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPeer([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BgpPeerAddress`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpPeerAddress {
    #[serde(rename = "fqdn", default)]
    pub fqdn: Patch<String>,
    #[serde(rename = "ip", default)]
    pub ip: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpPeerAddress {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["fqdn", "ip"];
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
        if !self.fqdn.is_unset() {
            map.serialize_entry("fqdn", &self.fqdn)?;
        }
        if !self.ip.is_unset() {
            map.serialize_entry("ip", &self.ip)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpPeerAddress {
    pub fn builder() -> BgpPeerAddressBuilder {
        <BgpPeerAddressBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpPeerAddressBuilder {
    fqdn: Patch<String>,
    ip: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpPeerAddressBuilder {
    pub fn fqdn(mut self, value: Patch<String>) -> Self {
        self.fqdn = value;
        self
    }
    pub fn ip(mut self, value: Patch<String>) -> Self {
        self.ip = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpPeerAddress> {
        Ok(BgpPeerAddress {
            fqdn: self.fqdn,
            ip: self.ip,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpPeerAddressBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPeerAddressBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpPeerAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPeerAddress([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BgpPeerBfd`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpPeerBfd {
    #[serde(rename = "multihop", default)]
    pub multihop: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "profile", default)]
    pub profile: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpPeerBfd {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["multihop", "profile"];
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
        if !self.multihop.is_unset() {
            map.serialize_entry("multihop", &self.multihop)?;
        }
        if !self.profile.is_unset() {
            map.serialize_entry("profile", &self.profile)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpPeerBfd {
    pub fn builder() -> BgpPeerBfdBuilder {
        <BgpPeerBfdBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpPeerBfdBuilder {
    multihop: Patch<TypedMap<JsonValue>>,
    profile: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpPeerBfdBuilder {
    pub fn multihop(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.multihop = value;
        self
    }
    pub fn profile(mut self, value: Patch<String>) -> Self {
        self.profile = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpPeerBfd> {
        Ok(BgpPeerBfd {
            multihop: self.multihop,
            profile: self.profile,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpPeerBfdBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPeerBfdBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpPeerBfd {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPeerBfd([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BgpPeerConnectionOptions`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpPeerConnectionOptions {
    #[serde(rename = "authentication", default)]
    pub authentication: Patch<String>,
    #[serde(rename = "dampening", default)]
    pub dampening: Patch<String>,
    #[serde(rename = "hold_time", default)]
    pub hold_time: Patch<i64>,
    #[serde(rename = "idle_hold_time", default)]
    pub idle_hold_time: Patch<i64>,
    #[serde(rename = "incoming_bgp_connection", default)]
    pub incoming_bgp_connection: Patch<BgpPeerIncomingBgpConnection>,
    #[serde(rename = "keep_alive_interval", default)]
    pub keep_alive_interval: Patch<i64>,
    #[serde(rename = "min_route_adv_interval", default)]
    pub min_route_adv_interval: Patch<i64>,
    #[serde(rename = "multihop", default)]
    pub multihop: Patch<String>,
    #[serde(rename = "open_delay_time", default)]
    pub open_delay_time: Patch<i64>,
    #[serde(rename = "outgoing_bgp_connection", default)]
    pub outgoing_bgp_connection: Patch<BgpPeerOutgoingBgpConnection>,
    #[serde(rename = "timers", default)]
    pub timers: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpPeerConnectionOptions {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "authentication",
            "dampening",
            "hold_time",
            "idle_hold_time",
            "incoming_bgp_connection",
            "keep_alive_interval",
            "min_route_adv_interval",
            "multihop",
            "open_delay_time",
            "outgoing_bgp_connection",
            "timers",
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
        if !self.authentication.is_unset() {
            map.serialize_entry("authentication", &self.authentication)?;
        }
        if !self.dampening.is_unset() {
            map.serialize_entry("dampening", &self.dampening)?;
        }
        if !self.hold_time.is_unset() {
            map.serialize_entry("hold_time", &self.hold_time)?;
        }
        if !self.idle_hold_time.is_unset() {
            map.serialize_entry("idle_hold_time", &self.idle_hold_time)?;
        }
        if !self.incoming_bgp_connection.is_unset() {
            map.serialize_entry("incoming_bgp_connection", &self.incoming_bgp_connection)?;
        }
        if !self.keep_alive_interval.is_unset() {
            map.serialize_entry("keep_alive_interval", &self.keep_alive_interval)?;
        }
        if !self.min_route_adv_interval.is_unset() {
            map.serialize_entry("min_route_adv_interval", &self.min_route_adv_interval)?;
        }
        if !self.multihop.is_unset() {
            map.serialize_entry("multihop", &self.multihop)?;
        }
        if !self.open_delay_time.is_unset() {
            map.serialize_entry("open_delay_time", &self.open_delay_time)?;
        }
        if !self.outgoing_bgp_connection.is_unset() {
            map.serialize_entry("outgoing_bgp_connection", &self.outgoing_bgp_connection)?;
        }
        if !self.timers.is_unset() {
            map.serialize_entry("timers", &self.timers)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpPeerConnectionOptions {
    pub fn builder() -> BgpPeerConnectionOptionsBuilder {
        <BgpPeerConnectionOptionsBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpPeerConnectionOptionsBuilder {
    authentication: Patch<String>,
    dampening: Patch<String>,
    hold_time: Patch<i64>,
    idle_hold_time: Patch<i64>,
    incoming_bgp_connection: Patch<BgpPeerIncomingBgpConnection>,
    keep_alive_interval: Patch<i64>,
    min_route_adv_interval: Patch<i64>,
    multihop: Patch<String>,
    open_delay_time: Patch<i64>,
    outgoing_bgp_connection: Patch<BgpPeerOutgoingBgpConnection>,
    timers: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpPeerConnectionOptionsBuilder {
    pub fn authentication(mut self, value: Patch<String>) -> Self {
        self.authentication = value;
        self
    }
    pub fn dampening(mut self, value: Patch<String>) -> Self {
        self.dampening = value;
        self
    }
    pub fn hold_time(mut self, value: Patch<i64>) -> Self {
        self.hold_time = value;
        self
    }
    pub fn idle_hold_time(mut self, value: Patch<i64>) -> Self {
        self.idle_hold_time = value;
        self
    }
    pub fn incoming_bgp_connection(mut self, value: Patch<BgpPeerIncomingBgpConnection>) -> Self {
        self.incoming_bgp_connection = value;
        self
    }
    pub fn keep_alive_interval(mut self, value: Patch<i64>) -> Self {
        self.keep_alive_interval = value;
        self
    }
    pub fn min_route_adv_interval(mut self, value: Patch<i64>) -> Self {
        self.min_route_adv_interval = value;
        self
    }
    pub fn multihop(mut self, value: Patch<String>) -> Self {
        self.multihop = value;
        self
    }
    pub fn open_delay_time(mut self, value: Patch<i64>) -> Self {
        self.open_delay_time = value;
        self
    }
    pub fn outgoing_bgp_connection(mut self, value: Patch<BgpPeerOutgoingBgpConnection>) -> Self {
        self.outgoing_bgp_connection = value;
        self
    }
    pub fn timers(mut self, value: Patch<String>) -> Self {
        self.timers = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpPeerConnectionOptions> {
        Ok(BgpPeerConnectionOptions {
            authentication: self.authentication,
            dampening: self.dampening,
            hold_time: self.hold_time,
            idle_hold_time: self.idle_hold_time,
            incoming_bgp_connection: self.incoming_bgp_connection,
            keep_alive_interval: self.keep_alive_interval,
            min_route_adv_interval: self.min_route_adv_interval,
            multihop: self.multihop,
            open_delay_time: self.open_delay_time,
            outgoing_bgp_connection: self.outgoing_bgp_connection,
            timers: self.timers,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpPeerConnectionOptionsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPeerConnectionOptionsBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpPeerConnectionOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPeerConnectionOptions([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BgpPeerGroup`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpPeerGroup {
    #[serde(rename = "address_family", default)]
    pub address_family: Patch<BgpPeerGroupAddressFamily>,
    #[serde(rename = "aggregated_confed_as_path", default)]
    pub aggregated_confed_as_path: Patch<bool>,
    #[serde(rename = "connection_options", default)]
    pub connection_options: Patch<BgpPeerGroupConnectionOptions>,
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(rename = "filtering_profile", default)]
    pub filtering_profile: Patch<BgpPeerGroupFilteringProfile>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "peer", default)]
    pub peer: Patch<Vec<BgpPeer>>,
    #[serde(rename = "soft_reset_with_stored_info", default)]
    pub soft_reset_with_stored_info: Patch<bool>,
    #[serde(rename = "type", default)]
    pub r#type: Patch<BgpPeerGroupType>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpPeerGroup {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "address_family",
            "aggregated_confed_as_path",
            "connection_options",
            "enable",
            "filtering_profile",
            "name",
            "peer",
            "soft_reset_with_stored_info",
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
        if !self.address_family.is_unset() {
            map.serialize_entry("address_family", &self.address_family)?;
        }
        if !self.aggregated_confed_as_path.is_unset() {
            map.serialize_entry("aggregated_confed_as_path", &self.aggregated_confed_as_path)?;
        }
        if !self.connection_options.is_unset() {
            map.serialize_entry("connection_options", &self.connection_options)?;
        }
        if !self.enable.is_unset() {
            map.serialize_entry("enable", &self.enable)?;
        }
        if !self.filtering_profile.is_unset() {
            map.serialize_entry("filtering_profile", &self.filtering_profile)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.peer.is_unset() {
            map.serialize_entry("peer", &self.peer)?;
        }
        if !self.soft_reset_with_stored_info.is_unset() {
            map.serialize_entry(
                "soft_reset_with_stored_info",
                &self.soft_reset_with_stored_info,
            )?;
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
impl BgpPeerGroup {
    pub fn builder() -> BgpPeerGroupBuilder {
        <BgpPeerGroupBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpPeerGroupBuilder {
    address_family: Patch<BgpPeerGroupAddressFamily>,
    aggregated_confed_as_path: Patch<bool>,
    connection_options: Patch<BgpPeerGroupConnectionOptions>,
    enable: Patch<bool>,
    filtering_profile: Patch<BgpPeerGroupFilteringProfile>,
    name: Option<String>,
    peer: Patch<Vec<BgpPeer>>,
    soft_reset_with_stored_info: Patch<bool>,
    r#type: Patch<BgpPeerGroupType>,
    extensions: Extensions<JsonValue>,
}
impl BgpPeerGroupBuilder {
    pub fn address_family(mut self, value: Patch<BgpPeerGroupAddressFamily>) -> Self {
        self.address_family = value;
        self
    }
    pub fn aggregated_confed_as_path(mut self, value: Patch<bool>) -> Self {
        self.aggregated_confed_as_path = value;
        self
    }
    pub fn connection_options(mut self, value: Patch<BgpPeerGroupConnectionOptions>) -> Self {
        self.connection_options = value;
        self
    }
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn filtering_profile(mut self, value: Patch<BgpPeerGroupFilteringProfile>) -> Self {
        self.filtering_profile = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn peer(mut self, value: Patch<Vec<BgpPeer>>) -> Self {
        self.peer = value;
        self
    }
    pub fn soft_reset_with_stored_info(mut self, value: Patch<bool>) -> Self {
        self.soft_reset_with_stored_info = value;
        self
    }
    pub fn r#type(mut self, value: Patch<BgpPeerGroupType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpPeerGroup> {
        Ok(BgpPeerGroup {
            address_family: self.address_family,
            aggregated_confed_as_path: self.aggregated_confed_as_path,
            connection_options: self.connection_options,
            enable: self.enable,
            filtering_profile: self.filtering_profile,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            peer: self.peer,
            soft_reset_with_stored_info: self.soft_reset_with_stored_info,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpPeerGroupBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPeerGroupBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpPeerGroup {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPeerGroup([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BgpPeerGroupAddressFamily`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpPeerGroupAddressFamily {
    #[serde(rename = "ipv4", default)]
    pub ipv4: Patch<String>,
    #[serde(rename = "ipv6", default)]
    pub ipv6: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpPeerGroupAddressFamily {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ipv4", "ipv6"];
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
        if !self.ipv6.is_unset() {
            map.serialize_entry("ipv6", &self.ipv6)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpPeerGroupAddressFamily {
    pub fn builder() -> BgpPeerGroupAddressFamilyBuilder {
        <BgpPeerGroupAddressFamilyBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpPeerGroupAddressFamilyBuilder {
    ipv4: Patch<String>,
    ipv6: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpPeerGroupAddressFamilyBuilder {
    pub fn ipv4(mut self, value: Patch<String>) -> Self {
        self.ipv4 = value;
        self
    }
    pub fn ipv6(mut self, value: Patch<String>) -> Self {
        self.ipv6 = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpPeerGroupAddressFamily> {
        Ok(BgpPeerGroupAddressFamily {
            ipv4: self.ipv4,
            ipv6: self.ipv6,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpPeerGroupAddressFamilyBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPeerGroupAddressFamilyBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpPeerGroupAddressFamily {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPeerGroupAddressFamily([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BgpPeerGroupConnectionOptions`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpPeerGroupConnectionOptions {
    #[serde(rename = "authentication", default)]
    pub authentication: Patch<String>,
    #[serde(rename = "dampening", default)]
    pub dampening: Patch<String>,
    #[serde(rename = "multihop", default)]
    pub multihop: Patch<i64>,
    #[serde(rename = "timers", default)]
    pub timers: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpPeerGroupConnectionOptions {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["authentication", "dampening", "multihop", "timers"];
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
        if !self.authentication.is_unset() {
            map.serialize_entry("authentication", &self.authentication)?;
        }
        if !self.dampening.is_unset() {
            map.serialize_entry("dampening", &self.dampening)?;
        }
        if !self.multihop.is_unset() {
            map.serialize_entry("multihop", &self.multihop)?;
        }
        if !self.timers.is_unset() {
            map.serialize_entry("timers", &self.timers)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpPeerGroupConnectionOptions {
    pub fn builder() -> BgpPeerGroupConnectionOptionsBuilder {
        <BgpPeerGroupConnectionOptionsBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpPeerGroupConnectionOptionsBuilder {
    authentication: Patch<String>,
    dampening: Patch<String>,
    multihop: Patch<i64>,
    timers: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpPeerGroupConnectionOptionsBuilder {
    pub fn authentication(mut self, value: Patch<String>) -> Self {
        self.authentication = value;
        self
    }
    pub fn dampening(mut self, value: Patch<String>) -> Self {
        self.dampening = value;
        self
    }
    pub fn multihop(mut self, value: Patch<i64>) -> Self {
        self.multihop = value;
        self
    }
    pub fn timers(mut self, value: Patch<String>) -> Self {
        self.timers = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpPeerGroupConnectionOptions> {
        Ok(BgpPeerGroupConnectionOptions {
            authentication: self.authentication,
            dampening: self.dampening,
            multihop: self.multihop,
            timers: self.timers,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpPeerGroupConnectionOptionsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPeerGroupConnectionOptionsBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpPeerGroupConnectionOptions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPeerGroupConnectionOptions([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BgpPeerGroupFilteringProfile`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpPeerGroupFilteringProfile {
    #[serde(rename = "ipv4", default)]
    pub ipv4: Patch<String>,
    #[serde(rename = "ipv6", default)]
    pub ipv6: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpPeerGroupFilteringProfile {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ipv4", "ipv6"];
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
        if !self.ipv6.is_unset() {
            map.serialize_entry("ipv6", &self.ipv6)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpPeerGroupFilteringProfile {
    pub fn builder() -> BgpPeerGroupFilteringProfileBuilder {
        <BgpPeerGroupFilteringProfileBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpPeerGroupFilteringProfileBuilder {
    ipv4: Patch<String>,
    ipv6: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpPeerGroupFilteringProfileBuilder {
    pub fn ipv4(mut self, value: Patch<String>) -> Self {
        self.ipv4 = value;
        self
    }
    pub fn ipv6(mut self, value: Patch<String>) -> Self {
        self.ipv6 = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpPeerGroupFilteringProfile> {
        Ok(BgpPeerGroupFilteringProfile {
            ipv4: self.ipv4,
            ipv6: self.ipv6,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpPeerGroupFilteringProfileBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPeerGroupFilteringProfileBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpPeerGroupFilteringProfile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPeerGroupFilteringProfile([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BgpPeerGroupType`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpPeerGroupType {
    #[serde(rename = "ebgp", default)]
    pub ebgp: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "ebgp_confed", default)]
    pub ebgp_confed: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "ibgp", default)]
    pub ibgp: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "ibgp_confed", default)]
    pub ibgp_confed: Patch<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpPeerGroupType {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ebgp", "ebgp_confed", "ibgp", "ibgp_confed"];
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
        if !self.ebgp.is_unset() {
            map.serialize_entry("ebgp", &self.ebgp)?;
        }
        if !self.ebgp_confed.is_unset() {
            map.serialize_entry("ebgp_confed", &self.ebgp_confed)?;
        }
        if !self.ibgp.is_unset() {
            map.serialize_entry("ibgp", &self.ibgp)?;
        }
        if !self.ibgp_confed.is_unset() {
            map.serialize_entry("ibgp_confed", &self.ibgp_confed)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpPeerGroupType {
    pub fn builder() -> BgpPeerGroupTypeBuilder {
        <BgpPeerGroupTypeBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpPeerGroupTypeBuilder {
    ebgp: Patch<TypedMap<JsonValue>>,
    ebgp_confed: Patch<TypedMap<JsonValue>>,
    ibgp: Patch<TypedMap<JsonValue>>,
    ibgp_confed: Patch<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl BgpPeerGroupTypeBuilder {
    pub fn ebgp(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.ebgp = value;
        self
    }
    pub fn ebgp_confed(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.ebgp_confed = value;
        self
    }
    pub fn ibgp(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.ibgp = value;
        self
    }
    pub fn ibgp_confed(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.ibgp_confed = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpPeerGroupType> {
        Ok(BgpPeerGroupType {
            ebgp: self.ebgp,
            ebgp_confed: self.ebgp_confed,
            ibgp: self.ibgp,
            ibgp_confed: self.ibgp_confed,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpPeerGroupTypeBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPeerGroupTypeBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpPeerGroupType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPeerGroupType([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BgpPeerIncomingBgpConnection`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpPeerIncomingBgpConnection {
    #[serde(rename = "allow", default)]
    pub allow: Patch<bool>,
    #[serde(rename = "remote_port", default)]
    pub remote_port: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpPeerIncomingBgpConnection {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["allow", "remote_port"];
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
        if !self.allow.is_unset() {
            map.serialize_entry("allow", &self.allow)?;
        }
        if !self.remote_port.is_unset() {
            map.serialize_entry("remote_port", &self.remote_port)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpPeerIncomingBgpConnection {
    pub fn builder() -> BgpPeerIncomingBgpConnectionBuilder {
        <BgpPeerIncomingBgpConnectionBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpPeerIncomingBgpConnectionBuilder {
    allow: Patch<bool>,
    remote_port: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl BgpPeerIncomingBgpConnectionBuilder {
    pub fn allow(mut self, value: Patch<bool>) -> Self {
        self.allow = value;
        self
    }
    pub fn remote_port(mut self, value: Patch<i64>) -> Self {
        self.remote_port = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpPeerIncomingBgpConnection> {
        Ok(BgpPeerIncomingBgpConnection {
            allow: self.allow,
            remote_port: self.remote_port,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpPeerIncomingBgpConnectionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPeerIncomingBgpConnectionBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpPeerIncomingBgpConnection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPeerIncomingBgpConnection([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BgpPeerInherit`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpPeerInherit {
    #[serde(rename = "ipv4", default)]
    pub ipv4: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "no", default)]
    pub no: Patch<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpPeerInherit {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ipv4", "no"];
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
        if !self.no.is_unset() {
            map.serialize_entry("no", &self.no)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpPeerInherit {
    pub fn builder() -> BgpPeerInheritBuilder {
        <BgpPeerInheritBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpPeerInheritBuilder {
    ipv4: Patch<TypedMap<JsonValue>>,
    no: Patch<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl BgpPeerInheritBuilder {
    pub fn ipv4(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.ipv4 = value;
        self
    }
    pub fn no(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.no = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpPeerInherit> {
        Ok(BgpPeerInherit {
            ipv4: self.ipv4,
            no: self.no,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpPeerInheritBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPeerInheritBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpPeerInherit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPeerInherit([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BgpPeerLocalAddress`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpPeerLocalAddress {
    #[serde(rename = "interface", default)]
    pub interface: Patch<String>,
    #[serde(rename = "ip", default)]
    pub ip: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpPeerLocalAddress {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["interface", "ip"];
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
        if !self.ip.is_unset() {
            map.serialize_entry("ip", &self.ip)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpPeerLocalAddress {
    pub fn builder() -> BgpPeerLocalAddressBuilder {
        <BgpPeerLocalAddressBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpPeerLocalAddressBuilder {
    interface: Patch<String>,
    ip: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpPeerLocalAddressBuilder {
    pub fn interface(mut self, value: Patch<String>) -> Self {
        self.interface = value;
        self
    }
    pub fn ip(mut self, value: Patch<String>) -> Self {
        self.ip = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpPeerLocalAddress> {
        Ok(BgpPeerLocalAddress {
            interface: self.interface,
            ip: self.ip,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpPeerLocalAddressBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPeerLocalAddressBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpPeerLocalAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPeerLocalAddress([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BgpPeerOutgoingBgpConnection`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpPeerOutgoingBgpConnection {
    #[serde(rename = "allow", default)]
    pub allow: Patch<bool>,
    #[serde(rename = "local_port", default)]
    pub local_port: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpPeerOutgoingBgpConnection {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["allow", "local_port"];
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
        if !self.allow.is_unset() {
            map.serialize_entry("allow", &self.allow)?;
        }
        if !self.local_port.is_unset() {
            map.serialize_entry("local_port", &self.local_port)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpPeerOutgoingBgpConnection {
    pub fn builder() -> BgpPeerOutgoingBgpConnectionBuilder {
        <BgpPeerOutgoingBgpConnectionBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpPeerOutgoingBgpConnectionBuilder {
    allow: Patch<bool>,
    local_port: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl BgpPeerOutgoingBgpConnectionBuilder {
    pub fn allow(mut self, value: Patch<bool>) -> Self {
        self.allow = value;
        self
    }
    pub fn local_port(mut self, value: Patch<i64>) -> Self {
        self.local_port = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpPeerOutgoingBgpConnection> {
        Ok(BgpPeerOutgoingBgpConnection {
            allow: self.allow,
            local_port: self.local_port,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpPeerOutgoingBgpConnectionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPeerOutgoingBgpConnectionBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpPeerOutgoingBgpConnection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPeerOutgoingBgpConnection([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BgpPeerSubsequentAfi`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpPeerSubsequentAfi {
    #[serde(rename = "multicast", default)]
    pub multicast: Patch<bool>,
    #[serde(rename = "unicast", default)]
    pub unicast: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpPeerSubsequentAfi {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["multicast", "unicast"];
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
        if !self.multicast.is_unset() {
            map.serialize_entry("multicast", &self.multicast)?;
        }
        if !self.unicast.is_unset() {
            map.serialize_entry("unicast", &self.unicast)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpPeerSubsequentAfi {
    pub fn builder() -> BgpPeerSubsequentAfiBuilder {
        <BgpPeerSubsequentAfiBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpPeerSubsequentAfiBuilder {
    multicast: Patch<bool>,
    unicast: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl BgpPeerSubsequentAfiBuilder {
    pub fn multicast(mut self, value: Patch<bool>) -> Self {
        self.multicast = value;
        self
    }
    pub fn unicast(mut self, value: Patch<bool>) -> Self {
        self.unicast = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpPeerSubsequentAfi> {
        Ok(BgpPeerSubsequentAfi {
            multicast: self.multicast,
            unicast: self.unicast,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpPeerSubsequentAfiBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPeerSubsequentAfiBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpPeerSubsequentAfi {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPeerSubsequentAfi([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BgpPolicy`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpPolicy {
    #[serde(rename = "aggregation", default)]
    pub aggregation: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "conditional_advertisement", default)]
    pub conditional_advertisement: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "export", default)]
    pub export: Patch<BgpPolicyImportExport>,
    #[serde(rename = "import", default)]
    pub import: Patch<BgpPolicyImportExport>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpPolicy {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "aggregation",
            "conditional_advertisement",
            "export",
            "import",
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
        if !self.aggregation.is_unset() {
            map.serialize_entry("aggregation", &self.aggregation)?;
        }
        if !self.conditional_advertisement.is_unset() {
            map.serialize_entry("conditional_advertisement", &self.conditional_advertisement)?;
        }
        if !self.export.is_unset() {
            map.serialize_entry("export", &self.export)?;
        }
        if !self.import.is_unset() {
            map.serialize_entry("import", &self.import)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpPolicy {
    pub fn builder() -> BgpPolicyBuilder {
        <BgpPolicyBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpPolicyBuilder {
    aggregation: Patch<TypedMap<JsonValue>>,
    conditional_advertisement: Patch<TypedMap<JsonValue>>,
    export: Patch<BgpPolicyImportExport>,
    import: Patch<BgpPolicyImportExport>,
    extensions: Extensions<JsonValue>,
}
impl BgpPolicyBuilder {
    pub fn aggregation(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.aggregation = value;
        self
    }
    pub fn conditional_advertisement(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.conditional_advertisement = value;
        self
    }
    pub fn export(mut self, value: Patch<BgpPolicyImportExport>) -> Self {
        self.export = value;
        self
    }
    pub fn import(mut self, value: Patch<BgpPolicyImportExport>) -> Self {
        self.import = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpPolicy> {
        Ok(BgpPolicy {
            aggregation: self.aggregation,
            conditional_advertisement: self.conditional_advertisement,
            export: self.export,
            import: self.import,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpPolicyBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPolicyBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpPolicy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPolicy([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BgpPolicyAction`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpPolicyAction {
    #[serde(rename = "allow", default)]
    pub allow: Patch<BgpPolicyActionAllow>,
    #[serde(rename = "deny", default)]
    pub deny: Patch<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpPolicyAction {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["allow", "deny"];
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
        if !self.allow.is_unset() {
            map.serialize_entry("allow", &self.allow)?;
        }
        if !self.deny.is_unset() {
            map.serialize_entry("deny", &self.deny)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpPolicyAction {
    pub fn builder() -> BgpPolicyActionBuilder {
        <BgpPolicyActionBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpPolicyActionBuilder {
    allow: Patch<BgpPolicyActionAllow>,
    deny: Patch<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl BgpPolicyActionBuilder {
    pub fn allow(mut self, value: Patch<BgpPolicyActionAllow>) -> Self {
        self.allow = value;
        self
    }
    pub fn deny(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.deny = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpPolicyAction> {
        Ok(BgpPolicyAction {
            allow: self.allow,
            deny: self.deny,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpPolicyActionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPolicyActionBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpPolicyAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPolicyAction([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BgpPolicyActionAllow`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpPolicyActionAllow {
    #[serde(rename = "update", default)]
    pub update: Patch<BgpPolicyUpdate>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpPolicyActionAllow {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["update"];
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
        if !self.update.is_unset() {
            map.serialize_entry("update", &self.update)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpPolicyActionAllow {
    pub fn builder() -> BgpPolicyActionAllowBuilder {
        <BgpPolicyActionAllowBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpPolicyActionAllowBuilder {
    update: Patch<BgpPolicyUpdate>,
    extensions: Extensions<JsonValue>,
}
impl BgpPolicyActionAllowBuilder {
    pub fn update(mut self, value: Patch<BgpPolicyUpdate>) -> Self {
        self.update = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpPolicyActionAllow> {
        Ok(BgpPolicyActionAllow {
            update: self.update,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpPolicyActionAllowBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPolicyActionAllowBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpPolicyActionAllow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPolicyActionAllow([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BgpPolicyImportExport`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpPolicyImportExport {
    #[serde(rename = "rules", default)]
    pub rules: Patch<Vec<BgpPolicyRule>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpPolicyImportExport {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["rules"];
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
        if !self.rules.is_unset() {
            map.serialize_entry("rules", &self.rules)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpPolicyImportExport {
    pub fn builder() -> BgpPolicyImportExportBuilder {
        <BgpPolicyImportExportBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpPolicyImportExportBuilder {
    rules: Patch<Vec<BgpPolicyRule>>,
    extensions: Extensions<JsonValue>,
}
impl BgpPolicyImportExportBuilder {
    pub fn rules(mut self, value: Patch<Vec<BgpPolicyRule>>) -> Self {
        self.rules = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpPolicyImportExport> {
        Ok(BgpPolicyImportExport {
            rules: self.rules,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpPolicyImportExportBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPolicyImportExportBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpPolicyImportExport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPolicyImportExport([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BgpPolicyMatch`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpPolicyMatch {
    #[serde(rename = "address_prefix", default)]
    pub address_prefix: Patch<Vec<BgpPolicyMatchAddressPrefix>>,
    #[serde(rename = "afi", default)]
    pub afi: Patch<String>,
    #[serde(rename = "as_path", default)]
    pub as_path: Patch<BgpPolicyMatchAsPath>,
    #[serde(rename = "community", default)]
    pub community: Patch<BgpPolicyMatchCommunity>,
    #[serde(rename = "extended_community", default)]
    pub extended_community: Patch<BgpPolicyMatchCommunity>,
    #[serde(rename = "from_peer", default)]
    pub from_peer: Patch<Vec<String>>,
    #[serde(rename = "med", default)]
    pub med: Patch<i64>,
    #[serde(rename = "nexthop", default)]
    pub nexthop: Patch<Vec<String>>,
    #[serde(rename = "route_table", default)]
    pub route_table: Patch<String>,
    #[serde(rename = "safi", default)]
    pub safi: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpPolicyMatch {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "address_prefix",
            "afi",
            "as_path",
            "community",
            "extended_community",
            "from_peer",
            "med",
            "nexthop",
            "route_table",
            "safi",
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
        if !self.address_prefix.is_unset() {
            map.serialize_entry("address_prefix", &self.address_prefix)?;
        }
        if !self.afi.is_unset() {
            map.serialize_entry("afi", &self.afi)?;
        }
        if !self.as_path.is_unset() {
            map.serialize_entry("as_path", &self.as_path)?;
        }
        if !self.community.is_unset() {
            map.serialize_entry("community", &self.community)?;
        }
        if !self.extended_community.is_unset() {
            map.serialize_entry("extended_community", &self.extended_community)?;
        }
        if !self.from_peer.is_unset() {
            map.serialize_entry("from_peer", &self.from_peer)?;
        }
        if !self.med.is_unset() {
            map.serialize_entry("med", &self.med)?;
        }
        if !self.nexthop.is_unset() {
            map.serialize_entry("nexthop", &self.nexthop)?;
        }
        if !self.route_table.is_unset() {
            map.serialize_entry("route_table", &self.route_table)?;
        }
        if !self.safi.is_unset() {
            map.serialize_entry("safi", &self.safi)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpPolicyMatch {
    pub fn builder() -> BgpPolicyMatchBuilder {
        <BgpPolicyMatchBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpPolicyMatchBuilder {
    address_prefix: Patch<Vec<BgpPolicyMatchAddressPrefix>>,
    afi: Patch<String>,
    as_path: Patch<BgpPolicyMatchAsPath>,
    community: Patch<BgpPolicyMatchCommunity>,
    extended_community: Patch<BgpPolicyMatchCommunity>,
    from_peer: Patch<Vec<String>>,
    med: Patch<i64>,
    nexthop: Patch<Vec<String>>,
    route_table: Patch<String>,
    safi: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpPolicyMatchBuilder {
    pub fn address_prefix(mut self, value: Patch<Vec<BgpPolicyMatchAddressPrefix>>) -> Self {
        self.address_prefix = value;
        self
    }
    pub fn afi(mut self, value: Patch<String>) -> Self {
        self.afi = value;
        self
    }
    pub fn as_path(mut self, value: Patch<BgpPolicyMatchAsPath>) -> Self {
        self.as_path = value;
        self
    }
    pub fn community(mut self, value: Patch<BgpPolicyMatchCommunity>) -> Self {
        self.community = value;
        self
    }
    pub fn extended_community(mut self, value: Patch<BgpPolicyMatchCommunity>) -> Self {
        self.extended_community = value;
        self
    }
    pub fn from_peer(mut self, value: Patch<Vec<String>>) -> Self {
        self.from_peer = value;
        self
    }
    pub fn med(mut self, value: Patch<i64>) -> Self {
        self.med = value;
        self
    }
    pub fn nexthop(mut self, value: Patch<Vec<String>>) -> Self {
        self.nexthop = value;
        self
    }
    pub fn route_table(mut self, value: Patch<String>) -> Self {
        self.route_table = value;
        self
    }
    pub fn safi(mut self, value: Patch<String>) -> Self {
        self.safi = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpPolicyMatch> {
        Ok(BgpPolicyMatch {
            address_prefix: self.address_prefix,
            afi: self.afi,
            as_path: self.as_path,
            community: self.community,
            extended_community: self.extended_community,
            from_peer: self.from_peer,
            med: self.med,
            nexthop: self.nexthop,
            route_table: self.route_table,
            safi: self.safi,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpPolicyMatchBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPolicyMatchBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpPolicyMatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPolicyMatch([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BgpPolicyMatchAddressPrefix`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpPolicyMatchAddressPrefix {
    #[serde(rename = "exact", default)]
    pub exact: Patch<bool>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpPolicyMatchAddressPrefix {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["exact", "name"];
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
        if !self.exact.is_unset() {
            map.serialize_entry("exact", &self.exact)?;
        }
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpPolicyMatchAddressPrefix {
    pub fn builder() -> BgpPolicyMatchAddressPrefixBuilder {
        <BgpPolicyMatchAddressPrefixBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpPolicyMatchAddressPrefixBuilder {
    exact: Patch<bool>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpPolicyMatchAddressPrefixBuilder {
    pub fn exact(mut self, value: Patch<bool>) -> Self {
        self.exact = value;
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
    pub fn build(self) -> crate::Result<BgpPolicyMatchAddressPrefix> {
        Ok(BgpPolicyMatchAddressPrefix {
            exact: self.exact,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpPolicyMatchAddressPrefixBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPolicyMatchAddressPrefixBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpPolicyMatchAddressPrefix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPolicyMatchAddressPrefix([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BgpPolicyMatchAsPath`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpPolicyMatchAsPath {
    #[serde(rename = "regex", default)]
    pub regex: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpPolicyMatchAsPath {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["regex"];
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
        if !self.regex.is_unset() {
            map.serialize_entry("regex", &self.regex)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpPolicyMatchAsPath {
    pub fn builder() -> BgpPolicyMatchAsPathBuilder {
        <BgpPolicyMatchAsPathBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpPolicyMatchAsPathBuilder {
    regex: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpPolicyMatchAsPathBuilder {
    pub fn regex(mut self, value: Patch<String>) -> Self {
        self.regex = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpPolicyMatchAsPath> {
        Ok(BgpPolicyMatchAsPath {
            regex: self.regex,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpPolicyMatchAsPathBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPolicyMatchAsPathBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpPolicyMatchAsPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPolicyMatchAsPath([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BgpPolicyMatchCommunity`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpPolicyMatchCommunity {
    #[serde(rename = "regex", default)]
    pub regex: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpPolicyMatchCommunity {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["regex"];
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
        if !self.regex.is_unset() {
            map.serialize_entry("regex", &self.regex)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpPolicyMatchCommunity {
    pub fn builder() -> BgpPolicyMatchCommunityBuilder {
        <BgpPolicyMatchCommunityBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpPolicyMatchCommunityBuilder {
    regex: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpPolicyMatchCommunityBuilder {
    pub fn regex(mut self, value: Patch<String>) -> Self {
        self.regex = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpPolicyMatchCommunity> {
        Ok(BgpPolicyMatchCommunity {
            regex: self.regex,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpPolicyMatchCommunityBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPolicyMatchCommunityBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpPolicyMatchCommunity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPolicyMatchCommunity([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BgpPolicyRule`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpPolicyRule {
    #[serde(rename = "action", default)]
    pub action: Patch<BgpPolicyAction>,
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(rename = "match", default)]
    pub r#match: Patch<BgpPolicyMatch>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "used_by", default)]
    pub used_by: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpPolicyRule {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["action", "enable", "match", "name", "used_by"];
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
        if !self.enable.is_unset() {
            map.serialize_entry("enable", &self.enable)?;
        }
        if !self.r#match.is_unset() {
            map.serialize_entry("match", &self.r#match)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.used_by.is_unset() {
            map.serialize_entry("used_by", &self.used_by)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpPolicyRule {
    pub fn builder() -> BgpPolicyRuleBuilder {
        <BgpPolicyRuleBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpPolicyRuleBuilder {
    action: Patch<BgpPolicyAction>,
    enable: Patch<bool>,
    r#match: Patch<BgpPolicyMatch>,
    name: Option<String>,
    used_by: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl BgpPolicyRuleBuilder {
    pub fn action(mut self, value: Patch<BgpPolicyAction>) -> Self {
        self.action = value;
        self
    }
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn r#match(mut self, value: Patch<BgpPolicyMatch>) -> Self {
        self.r#match = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn used_by(mut self, value: Patch<Vec<String>>) -> Self {
        self.used_by = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpPolicyRule> {
        Ok(BgpPolicyRule {
            action: self.action,
            enable: self.enable,
            r#match: self.r#match,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            used_by: self.used_by,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpPolicyRuleBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPolicyRuleBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpPolicyRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPolicyRule([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BgpPolicyUpdate`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpPolicyUpdate {
    #[serde(rename = "as_path", default)]
    pub as_path: Patch<BgpPolicyUpdateAsPath>,
    #[serde(rename = "as_path_limit", default)]
    pub as_path_limit: Patch<i64>,
    #[serde(rename = "community", default)]
    pub community: Patch<BgpPolicyUpdateCommunity>,
    #[serde(rename = "dampening", default)]
    pub dampening: Patch<String>,
    #[serde(rename = "extended_community", default)]
    pub extended_community: Patch<BgpPolicyUpdateCommunity>,
    #[serde(rename = "local_preference", default)]
    pub local_preference: Patch<i64>,
    #[serde(rename = "med", default)]
    pub med: Patch<i64>,
    #[serde(rename = "nexthop", default)]
    pub nexthop: Patch<String>,
    #[serde(rename = "origin", default)]
    pub origin: Patch<String>,
    #[serde(rename = "weight", default)]
    pub weight: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpPolicyUpdate {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "as_path",
            "as_path_limit",
            "community",
            "dampening",
            "extended_community",
            "local_preference",
            "med",
            "nexthop",
            "origin",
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
        if !self.as_path.is_unset() {
            map.serialize_entry("as_path", &self.as_path)?;
        }
        if !self.as_path_limit.is_unset() {
            map.serialize_entry("as_path_limit", &self.as_path_limit)?;
        }
        if !self.community.is_unset() {
            map.serialize_entry("community", &self.community)?;
        }
        if !self.dampening.is_unset() {
            map.serialize_entry("dampening", &self.dampening)?;
        }
        if !self.extended_community.is_unset() {
            map.serialize_entry("extended_community", &self.extended_community)?;
        }
        if !self.local_preference.is_unset() {
            map.serialize_entry("local_preference", &self.local_preference)?;
        }
        if !self.med.is_unset() {
            map.serialize_entry("med", &self.med)?;
        }
        if !self.nexthop.is_unset() {
            map.serialize_entry("nexthop", &self.nexthop)?;
        }
        if !self.origin.is_unset() {
            map.serialize_entry("origin", &self.origin)?;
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
impl BgpPolicyUpdate {
    pub fn builder() -> BgpPolicyUpdateBuilder {
        <BgpPolicyUpdateBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpPolicyUpdateBuilder {
    as_path: Patch<BgpPolicyUpdateAsPath>,
    as_path_limit: Patch<i64>,
    community: Patch<BgpPolicyUpdateCommunity>,
    dampening: Patch<String>,
    extended_community: Patch<BgpPolicyUpdateCommunity>,
    local_preference: Patch<i64>,
    med: Patch<i64>,
    nexthop: Patch<String>,
    origin: Patch<String>,
    weight: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl BgpPolicyUpdateBuilder {
    pub fn as_path(mut self, value: Patch<BgpPolicyUpdateAsPath>) -> Self {
        self.as_path = value;
        self
    }
    pub fn as_path_limit(mut self, value: Patch<i64>) -> Self {
        self.as_path_limit = value;
        self
    }
    pub fn community(mut self, value: Patch<BgpPolicyUpdateCommunity>) -> Self {
        self.community = value;
        self
    }
    pub fn dampening(mut self, value: Patch<String>) -> Self {
        self.dampening = value;
        self
    }
    pub fn extended_community(mut self, value: Patch<BgpPolicyUpdateCommunity>) -> Self {
        self.extended_community = value;
        self
    }
    pub fn local_preference(mut self, value: Patch<i64>) -> Self {
        self.local_preference = value;
        self
    }
    pub fn med(mut self, value: Patch<i64>) -> Self {
        self.med = value;
        self
    }
    pub fn nexthop(mut self, value: Patch<String>) -> Self {
        self.nexthop = value;
        self
    }
    pub fn origin(mut self, value: Patch<String>) -> Self {
        self.origin = value;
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
    pub fn build(self) -> crate::Result<BgpPolicyUpdate> {
        Ok(BgpPolicyUpdate {
            as_path: self.as_path,
            as_path_limit: self.as_path_limit,
            community: self.community,
            dampening: self.dampening,
            extended_community: self.extended_community,
            local_preference: self.local_preference,
            med: self.med,
            nexthop: self.nexthop,
            origin: self.origin,
            weight: self.weight,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpPolicyUpdateBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPolicyUpdateBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpPolicyUpdate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPolicyUpdate([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BgpPolicyUpdateAsPath`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpPolicyUpdateAsPath {
    #[serde(rename = "none", default)]
    pub none: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "prepend", default)]
    pub prepend: Patch<i64>,
    #[serde(rename = "remove", default)]
    pub remove: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "remove_and_prepend", default)]
    pub remove_and_prepend: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpPolicyUpdateAsPath {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["none", "prepend", "remove", "remove_and_prepend"];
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
        if !self.none.is_unset() {
            map.serialize_entry("none", &self.none)?;
        }
        if !self.prepend.is_unset() {
            map.serialize_entry("prepend", &self.prepend)?;
        }
        if !self.remove.is_unset() {
            map.serialize_entry("remove", &self.remove)?;
        }
        if !self.remove_and_prepend.is_unset() {
            map.serialize_entry("remove_and_prepend", &self.remove_and_prepend)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpPolicyUpdateAsPath {
    pub fn builder() -> BgpPolicyUpdateAsPathBuilder {
        <BgpPolicyUpdateAsPathBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpPolicyUpdateAsPathBuilder {
    none: Patch<TypedMap<JsonValue>>,
    prepend: Patch<i64>,
    remove: Patch<TypedMap<JsonValue>>,
    remove_and_prepend: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl BgpPolicyUpdateAsPathBuilder {
    pub fn none(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.none = value;
        self
    }
    pub fn prepend(mut self, value: Patch<i64>) -> Self {
        self.prepend = value;
        self
    }
    pub fn remove(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.remove = value;
        self
    }
    pub fn remove_and_prepend(mut self, value: Patch<i64>) -> Self {
        self.remove_and_prepend = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpPolicyUpdateAsPath> {
        Ok(BgpPolicyUpdateAsPath {
            none: self.none,
            prepend: self.prepend,
            remove: self.remove,
            remove_and_prepend: self.remove_and_prepend,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpPolicyUpdateAsPathBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPolicyUpdateAsPathBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpPolicyUpdateAsPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPolicyUpdateAsPath([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BgpPolicyUpdateCommunity`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpPolicyUpdateCommunity {
    #[serde(rename = "append", default)]
    pub append: Patch<Vec<String>>,
    #[serde(rename = "none", default)]
    pub none: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "overwrite", default)]
    pub overwrite: Patch<Vec<String>>,
    #[serde(rename = "remove_all", default)]
    pub remove_all: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "remove_regex", default)]
    pub remove_regex: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpPolicyUpdateCommunity {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["append", "none", "overwrite", "remove_all", "remove_regex"];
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
        if !self.append.is_unset() {
            map.serialize_entry("append", &self.append)?;
        }
        if !self.none.is_unset() {
            map.serialize_entry("none", &self.none)?;
        }
        if !self.overwrite.is_unset() {
            map.serialize_entry("overwrite", &self.overwrite)?;
        }
        if !self.remove_all.is_unset() {
            map.serialize_entry("remove_all", &self.remove_all)?;
        }
        if !self.remove_regex.is_unset() {
            map.serialize_entry("remove_regex", &self.remove_regex)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpPolicyUpdateCommunity {
    pub fn builder() -> BgpPolicyUpdateCommunityBuilder {
        <BgpPolicyUpdateCommunityBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpPolicyUpdateCommunityBuilder {
    append: Patch<Vec<String>>,
    none: Patch<TypedMap<JsonValue>>,
    overwrite: Patch<Vec<String>>,
    remove_all: Patch<TypedMap<JsonValue>>,
    remove_regex: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpPolicyUpdateCommunityBuilder {
    pub fn append(mut self, value: Patch<Vec<String>>) -> Self {
        self.append = value;
        self
    }
    pub fn none(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.none = value;
        self
    }
    pub fn overwrite(mut self, value: Patch<Vec<String>>) -> Self {
        self.overwrite = value;
        self
    }
    pub fn remove_all(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.remove_all = value;
        self
    }
    pub fn remove_regex(mut self, value: Patch<String>) -> Self {
        self.remove_regex = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpPolicyUpdateCommunity> {
        Ok(BgpPolicyUpdateCommunity {
            append: self.append,
            none: self.none,
            overwrite: self.overwrite,
            remove_all: self.remove_all,
            remove_regex: self.remove_regex,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpPolicyUpdateCommunityBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPolicyUpdateCommunityBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpPolicyUpdateCommunity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPolicyUpdateCommunity([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BgpRedistProfile`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRedistProfile {
    #[serde(rename = "ipv4", default)]
    pub ipv4: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "ipv6", default)]
    pub ipv6: Patch<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRedistProfile {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ipv4", "ipv6"];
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
        if !self.ipv6.is_unset() {
            map.serialize_entry("ipv6", &self.ipv6)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpRedistProfile {
    pub fn builder() -> BgpRedistProfileBuilder {
        <BgpRedistProfileBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRedistProfileBuilder {
    ipv4: Patch<TypedMap<JsonValue>>,
    ipv6: Patch<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl BgpRedistProfileBuilder {
    pub fn ipv4(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.ipv4 = value;
        self
    }
    pub fn ipv6(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.ipv6 = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpRedistProfile> {
        Ok(BgpRedistProfile {
            ipv4: self.ipv4,
            ipv6: self.ipv6,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRedistProfileBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRedistProfileBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRedistProfile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRedistProfile([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.BgpRedistRule`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRedistRule {
    #[serde(rename = "address_family_identifier", default)]
    pub address_family_identifier: Patch<String>,
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(rename = "metric", default)]
    pub metric: Patch<i64>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "route_table", default)]
    pub route_table: Patch<String>,
    #[serde(rename = "set_as_path_limit", default)]
    pub set_as_path_limit: Patch<i64>,
    #[serde(rename = "set_community", default)]
    pub set_community: Patch<Vec<String>>,
    #[serde(rename = "set_extended_community", default)]
    pub set_extended_community: Patch<Vec<String>>,
    #[serde(rename = "set_local_preference", default)]
    pub set_local_preference: Patch<i64>,
    #[serde(rename = "set_med", default)]
    pub set_med: Patch<i64>,
    #[serde(rename = "set_origin", default)]
    pub set_origin: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRedistRule {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "address_family_identifier",
            "enable",
            "metric",
            "name",
            "route_table",
            "set_as_path_limit",
            "set_community",
            "set_extended_community",
            "set_local_preference",
            "set_med",
            "set_origin",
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
        if !self.address_family_identifier.is_unset() {
            map.serialize_entry("address_family_identifier", &self.address_family_identifier)?;
        }
        if !self.enable.is_unset() {
            map.serialize_entry("enable", &self.enable)?;
        }
        if !self.metric.is_unset() {
            map.serialize_entry("metric", &self.metric)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.route_table.is_unset() {
            map.serialize_entry("route_table", &self.route_table)?;
        }
        if !self.set_as_path_limit.is_unset() {
            map.serialize_entry("set_as_path_limit", &self.set_as_path_limit)?;
        }
        if !self.set_community.is_unset() {
            map.serialize_entry("set_community", &self.set_community)?;
        }
        if !self.set_extended_community.is_unset() {
            map.serialize_entry("set_extended_community", &self.set_extended_community)?;
        }
        if !self.set_local_preference.is_unset() {
            map.serialize_entry("set_local_preference", &self.set_local_preference)?;
        }
        if !self.set_med.is_unset() {
            map.serialize_entry("set_med", &self.set_med)?;
        }
        if !self.set_origin.is_unset() {
            map.serialize_entry("set_origin", &self.set_origin)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpRedistRule {
    pub fn builder() -> BgpRedistRuleBuilder {
        <BgpRedistRuleBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRedistRuleBuilder {
    address_family_identifier: Patch<String>,
    enable: Patch<bool>,
    metric: Patch<i64>,
    name: Option<String>,
    route_table: Patch<String>,
    set_as_path_limit: Patch<i64>,
    set_community: Patch<Vec<String>>,
    set_extended_community: Patch<Vec<String>>,
    set_local_preference: Patch<i64>,
    set_med: Patch<i64>,
    set_origin: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpRedistRuleBuilder {
    pub fn address_family_identifier(mut self, value: Patch<String>) -> Self {
        self.address_family_identifier = value;
        self
    }
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn metric(mut self, value: Patch<i64>) -> Self {
        self.metric = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn route_table(mut self, value: Patch<String>) -> Self {
        self.route_table = value;
        self
    }
    pub fn set_as_path_limit(mut self, value: Patch<i64>) -> Self {
        self.set_as_path_limit = value;
        self
    }
    pub fn set_community(mut self, value: Patch<Vec<String>>) -> Self {
        self.set_community = value;
        self
    }
    pub fn set_extended_community(mut self, value: Patch<Vec<String>>) -> Self {
        self.set_extended_community = value;
        self
    }
    pub fn set_local_preference(mut self, value: Patch<i64>) -> Self {
        self.set_local_preference = value;
        self
    }
    pub fn set_med(mut self, value: Patch<i64>) -> Self {
        self.set_med = value;
        self
    }
    pub fn set_origin(mut self, value: Patch<String>) -> Self {
        self.set_origin = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpRedistRule> {
        Ok(BgpRedistRule {
            address_family_identifier: self.address_family_identifier,
            enable: self.enable,
            metric: self.metric,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            route_table: self.route_table,
            set_as_path_limit: self.set_as_path_limit,
            set_community: self.set_community,
            set_extended_community: self.set_extended_community,
            set_local_preference: self.set_local_preference,
            set_med: self.set_med,
            set_origin: self.set_origin,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRedistRuleBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRedistRuleBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRedistRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRedistRule([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.EcmpAlgorithm`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct EcmpAlgorithm {
    #[serde(rename = "balanced_round_robin", default)]
    pub balanced_round_robin: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "ip_hash", default)]
    pub ip_hash: Patch<EcmpIpHash>,
    #[serde(rename = "ip_modulo", default)]
    pub ip_modulo: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "weighted_round_robin", default)]
    pub weighted_round_robin: Patch<EcmpWeightedRoundRobin>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for EcmpAlgorithm {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "balanced_round_robin",
            "ip_hash",
            "ip_modulo",
            "weighted_round_robin",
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
        if !self.balanced_round_robin.is_unset() {
            map.serialize_entry("balanced_round_robin", &self.balanced_round_robin)?;
        }
        if !self.ip_hash.is_unset() {
            map.serialize_entry("ip_hash", &self.ip_hash)?;
        }
        if !self.ip_modulo.is_unset() {
            map.serialize_entry("ip_modulo", &self.ip_modulo)?;
        }
        if !self.weighted_round_robin.is_unset() {
            map.serialize_entry("weighted_round_robin", &self.weighted_round_robin)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl EcmpAlgorithm {
    pub fn builder() -> EcmpAlgorithmBuilder {
        <EcmpAlgorithmBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct EcmpAlgorithmBuilder {
    balanced_round_robin: Patch<TypedMap<JsonValue>>,
    ip_hash: Patch<EcmpIpHash>,
    ip_modulo: Patch<TypedMap<JsonValue>>,
    weighted_round_robin: Patch<EcmpWeightedRoundRobin>,
    extensions: Extensions<JsonValue>,
}
impl EcmpAlgorithmBuilder {
    pub fn balanced_round_robin(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.balanced_round_robin = value;
        self
    }
    pub fn ip_hash(mut self, value: Patch<EcmpIpHash>) -> Self {
        self.ip_hash = value;
        self
    }
    pub fn ip_modulo(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.ip_modulo = value;
        self
    }
    pub fn weighted_round_robin(mut self, value: Patch<EcmpWeightedRoundRobin>) -> Self {
        self.weighted_round_robin = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<EcmpAlgorithm> {
        Ok(EcmpAlgorithm {
            balanced_round_robin: self.balanced_round_robin,
            ip_hash: self.ip_hash,
            ip_modulo: self.ip_modulo,
            weighted_round_robin: self.weighted_round_robin,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for EcmpAlgorithmBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EcmpAlgorithmBuilder([REDACTED])")
    }
}
impl fmt::Debug for EcmpAlgorithm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EcmpAlgorithm([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.EcmpConfig`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct EcmpConfig {
    #[serde(rename = "algorithm", default)]
    pub algorithm: Patch<EcmpAlgorithm>,
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(rename = "max_path", default)]
    pub max_path: Patch<i64>,
    #[serde(rename = "strict_source_path", default)]
    pub strict_source_path: Patch<bool>,
    #[serde(rename = "symmetric_return", default)]
    pub symmetric_return: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for EcmpConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "algorithm",
            "enable",
            "max_path",
            "strict_source_path",
            "symmetric_return",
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
        if !self.algorithm.is_unset() {
            map.serialize_entry("algorithm", &self.algorithm)?;
        }
        if !self.enable.is_unset() {
            map.serialize_entry("enable", &self.enable)?;
        }
        if !self.max_path.is_unset() {
            map.serialize_entry("max_path", &self.max_path)?;
        }
        if !self.strict_source_path.is_unset() {
            map.serialize_entry("strict_source_path", &self.strict_source_path)?;
        }
        if !self.symmetric_return.is_unset() {
            map.serialize_entry("symmetric_return", &self.symmetric_return)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl EcmpConfig {
    pub fn builder() -> EcmpConfigBuilder {
        <EcmpConfigBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct EcmpConfigBuilder {
    algorithm: Patch<EcmpAlgorithm>,
    enable: Patch<bool>,
    max_path: Patch<i64>,
    strict_source_path: Patch<bool>,
    symmetric_return: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl EcmpConfigBuilder {
    pub fn algorithm(mut self, value: Patch<EcmpAlgorithm>) -> Self {
        self.algorithm = value;
        self
    }
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn max_path(mut self, value: Patch<i64>) -> Self {
        self.max_path = value;
        self
    }
    pub fn strict_source_path(mut self, value: Patch<bool>) -> Self {
        self.strict_source_path = value;
        self
    }
    pub fn symmetric_return(mut self, value: Patch<bool>) -> Self {
        self.symmetric_return = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<EcmpConfig> {
        Ok(EcmpConfig {
            algorithm: self.algorithm,
            enable: self.enable,
            max_path: self.max_path,
            strict_source_path: self.strict_source_path,
            symmetric_return: self.symmetric_return,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for EcmpConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EcmpConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for EcmpConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EcmpConfig([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.EcmpIpHash`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct EcmpIpHash {
    #[serde(rename = "hash_seed", default)]
    pub hash_seed: Patch<i64>,
    #[serde(rename = "src_only", default)]
    pub src_only: Patch<bool>,
    #[serde(rename = "use_port", default)]
    pub use_port: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for EcmpIpHash {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["hash_seed", "src_only", "use_port"];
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
        if !self.hash_seed.is_unset() {
            map.serialize_entry("hash_seed", &self.hash_seed)?;
        }
        if !self.src_only.is_unset() {
            map.serialize_entry("src_only", &self.src_only)?;
        }
        if !self.use_port.is_unset() {
            map.serialize_entry("use_port", &self.use_port)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl EcmpIpHash {
    pub fn builder() -> EcmpIpHashBuilder {
        <EcmpIpHashBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct EcmpIpHashBuilder {
    hash_seed: Patch<i64>,
    src_only: Patch<bool>,
    use_port: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl EcmpIpHashBuilder {
    pub fn hash_seed(mut self, value: Patch<i64>) -> Self {
        self.hash_seed = value;
        self
    }
    pub fn src_only(mut self, value: Patch<bool>) -> Self {
        self.src_only = value;
        self
    }
    pub fn use_port(mut self, value: Patch<bool>) -> Self {
        self.use_port = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<EcmpIpHash> {
        Ok(EcmpIpHash {
            hash_seed: self.hash_seed,
            src_only: self.src_only,
            use_port: self.use_port,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for EcmpIpHashBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EcmpIpHashBuilder([REDACTED])")
    }
}
impl fmt::Debug for EcmpIpHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EcmpIpHash([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.EcmpWeightedInterface`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct EcmpWeightedInterface {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "weight", default)]
    pub weight: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for EcmpWeightedInterface {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "weight"];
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
        map.serialize_entry("name", &self.name)?;
        if !self.weight.is_unset() {
            map.serialize_entry("weight", &self.weight)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl EcmpWeightedInterface {
    pub fn builder() -> EcmpWeightedInterfaceBuilder {
        <EcmpWeightedInterfaceBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct EcmpWeightedInterfaceBuilder {
    name: Option<String>,
    weight: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl EcmpWeightedInterfaceBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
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
    pub fn build(self) -> crate::Result<EcmpWeightedInterface> {
        Ok(EcmpWeightedInterface {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            weight: self.weight,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for EcmpWeightedInterfaceBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EcmpWeightedInterfaceBuilder([REDACTED])")
    }
}
impl fmt::Debug for EcmpWeightedInterface {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EcmpWeightedInterface([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.EcmpWeightedRoundRobin`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct EcmpWeightedRoundRobin {
    #[serde(rename = "interface", default)]
    pub interface: Patch<Vec<EcmpWeightedInterface>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for EcmpWeightedRoundRobin {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["interface"];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl EcmpWeightedRoundRobin {
    pub fn builder() -> EcmpWeightedRoundRobinBuilder {
        <EcmpWeightedRoundRobinBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct EcmpWeightedRoundRobinBuilder {
    interface: Patch<Vec<EcmpWeightedInterface>>,
    extensions: Extensions<JsonValue>,
}
impl EcmpWeightedRoundRobinBuilder {
    pub fn interface(mut self, value: Patch<Vec<EcmpWeightedInterface>>) -> Self {
        self.interface = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<EcmpWeightedRoundRobin> {
        Ok(EcmpWeightedRoundRobin {
            interface: self.interface,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for EcmpWeightedRoundRobinBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EcmpWeightedRoundRobinBuilder([REDACTED])")
    }
}
impl fmt::Debug for EcmpWeightedRoundRobin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EcmpWeightedRoundRobin([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.IPv4Nexthop`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IPv4Nexthop {
    #[serde(rename = "discard", default)]
    pub discard: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "fqdn", default)]
    pub fqdn: Patch<String>,
    #[serde(rename = "ip_address", default)]
    pub ip_address: Patch<String>,
    #[serde(rename = "ipv6_address", default)]
    pub ipv6_address: Patch<String>,
    #[serde(rename = "next_lr", default)]
    pub next_lr: Patch<String>,
    #[serde(rename = "next_vr", default)]
    pub next_vr: Patch<String>,
    #[serde(rename = "receive", default)]
    pub receive: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "tunnel", default)]
    pub tunnel: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IPv4Nexthop {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "discard",
            "fqdn",
            "ip_address",
            "ipv6_address",
            "next_lr",
            "next_vr",
            "receive",
            "tunnel",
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
        if !self.discard.is_unset() {
            map.serialize_entry("discard", &self.discard)?;
        }
        if !self.fqdn.is_unset() {
            map.serialize_entry("fqdn", &self.fqdn)?;
        }
        if !self.ip_address.is_unset() {
            map.serialize_entry("ip_address", &self.ip_address)?;
        }
        if !self.ipv6_address.is_unset() {
            map.serialize_entry("ipv6_address", &self.ipv6_address)?;
        }
        if !self.next_lr.is_unset() {
            map.serialize_entry("next_lr", &self.next_lr)?;
        }
        if !self.next_vr.is_unset() {
            map.serialize_entry("next_vr", &self.next_vr)?;
        }
        if !self.receive.is_unset() {
            map.serialize_entry("receive", &self.receive)?;
        }
        if !self.tunnel.is_unset() {
            map.serialize_entry("tunnel", &self.tunnel)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IPv4Nexthop {
    pub fn builder() -> IPv4NexthopBuilder {
        <IPv4NexthopBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct IPv4NexthopBuilder {
    discard: Patch<TypedMap<JsonValue>>,
    fqdn: Patch<String>,
    ip_address: Patch<String>,
    ipv6_address: Patch<String>,
    next_lr: Patch<String>,
    next_vr: Patch<String>,
    receive: Patch<TypedMap<JsonValue>>,
    tunnel: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl IPv4NexthopBuilder {
    pub fn discard(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.discard = value;
        self
    }
    pub fn fqdn(mut self, value: Patch<String>) -> Self {
        self.fqdn = value;
        self
    }
    pub fn ip_address(mut self, value: Patch<String>) -> Self {
        self.ip_address = value;
        self
    }
    pub fn ipv6_address(mut self, value: Patch<String>) -> Self {
        self.ipv6_address = value;
        self
    }
    pub fn next_lr(mut self, value: Patch<String>) -> Self {
        self.next_lr = value;
        self
    }
    pub fn next_vr(mut self, value: Patch<String>) -> Self {
        self.next_vr = value;
        self
    }
    pub fn receive(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.receive = value;
        self
    }
    pub fn tunnel(mut self, value: Patch<String>) -> Self {
        self.tunnel = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IPv4Nexthop> {
        Ok(IPv4Nexthop {
            discard: self.discard,
            fqdn: self.fqdn,
            ip_address: self.ip_address,
            ipv6_address: self.ipv6_address,
            next_lr: self.next_lr,
            next_vr: self.next_vr,
            receive: self.receive,
            tunnel: self.tunnel,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for IPv4NexthopBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IPv4NexthopBuilder([REDACTED])")
    }
}
impl fmt::Debug for IPv4Nexthop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IPv4Nexthop([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.IPv4RouteTable`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IPv4RouteTable {
    #[serde(rename = "both", default)]
    pub both: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "multicast", default)]
    pub multicast: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "no_install", default)]
    pub no_install: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "unicast", default)]
    pub unicast: Patch<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IPv4RouteTable {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["both", "multicast", "no_install", "unicast"];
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
        if !self.both.is_unset() {
            map.serialize_entry("both", &self.both)?;
        }
        if !self.multicast.is_unset() {
            map.serialize_entry("multicast", &self.multicast)?;
        }
        if !self.no_install.is_unset() {
            map.serialize_entry("no_install", &self.no_install)?;
        }
        if !self.unicast.is_unset() {
            map.serialize_entry("unicast", &self.unicast)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IPv4RouteTable {
    pub fn builder() -> IPv4RouteTableBuilder {
        <IPv4RouteTableBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct IPv4RouteTableBuilder {
    both: Patch<TypedMap<JsonValue>>,
    multicast: Patch<TypedMap<JsonValue>>,
    no_install: Patch<TypedMap<JsonValue>>,
    unicast: Patch<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl IPv4RouteTableBuilder {
    pub fn both(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.both = value;
        self
    }
    pub fn multicast(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.multicast = value;
        self
    }
    pub fn no_install(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.no_install = value;
        self
    }
    pub fn unicast(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.unicast = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IPv4RouteTable> {
        Ok(IPv4RouteTable {
            both: self.both,
            multicast: self.multicast,
            no_install: self.no_install,
            unicast: self.unicast,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for IPv4RouteTableBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IPv4RouteTableBuilder([REDACTED])")
    }
}
impl fmt::Debug for IPv4RouteTable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IPv4RouteTable([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.IPv4StaticRoute`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IPv4StaticRoute {
    #[serde(rename = "admin_dist", default)]
    pub admin_dist: Patch<i64>,
    #[serde(rename = "bfd", default)]
    pub bfd: Patch<BfdProfile>,
    #[serde(rename = "destination", default)]
    pub destination: Patch<String>,
    #[serde(rename = "interface", default)]
    pub interface: Patch<String>,
    #[serde(rename = "metric", default)]
    pub metric: Patch<i64>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "nexthop", default)]
    pub nexthop: Patch<IPv4Nexthop>,
    #[serde(rename = "path_monitor", default)]
    pub path_monitor: Patch<PathMonitor>,
    #[serde(rename = "route_table", default)]
    pub route_table: Patch<IPv4RouteTable>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IPv4StaticRoute {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "admin_dist",
            "bfd",
            "destination",
            "interface",
            "metric",
            "name",
            "nexthop",
            "path_monitor",
            "route_table",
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
        if !self.admin_dist.is_unset() {
            map.serialize_entry("admin_dist", &self.admin_dist)?;
        }
        if !self.bfd.is_unset() {
            map.serialize_entry("bfd", &self.bfd)?;
        }
        if !self.destination.is_unset() {
            map.serialize_entry("destination", &self.destination)?;
        }
        if !self.interface.is_unset() {
            map.serialize_entry("interface", &self.interface)?;
        }
        if !self.metric.is_unset() {
            map.serialize_entry("metric", &self.metric)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.nexthop.is_unset() {
            map.serialize_entry("nexthop", &self.nexthop)?;
        }
        if !self.path_monitor.is_unset() {
            map.serialize_entry("path_monitor", &self.path_monitor)?;
        }
        if !self.route_table.is_unset() {
            map.serialize_entry("route_table", &self.route_table)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IPv4StaticRoute {
    pub fn builder() -> IPv4StaticRouteBuilder {
        <IPv4StaticRouteBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct IPv4StaticRouteBuilder {
    admin_dist: Patch<i64>,
    bfd: Patch<BfdProfile>,
    destination: Patch<String>,
    interface: Patch<String>,
    metric: Patch<i64>,
    name: Option<String>,
    nexthop: Patch<IPv4Nexthop>,
    path_monitor: Patch<PathMonitor>,
    route_table: Patch<IPv4RouteTable>,
    extensions: Extensions<JsonValue>,
}
impl IPv4StaticRouteBuilder {
    pub fn admin_dist(mut self, value: Patch<i64>) -> Self {
        self.admin_dist = value;
        self
    }
    pub fn bfd(mut self, value: Patch<BfdProfile>) -> Self {
        self.bfd = value;
        self
    }
    pub fn destination(mut self, value: Patch<String>) -> Self {
        self.destination = value;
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
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn nexthop(mut self, value: Patch<IPv4Nexthop>) -> Self {
        self.nexthop = value;
        self
    }
    pub fn path_monitor(mut self, value: Patch<PathMonitor>) -> Self {
        self.path_monitor = value;
        self
    }
    pub fn route_table(mut self, value: Patch<IPv4RouteTable>) -> Self {
        self.route_table = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IPv4StaticRoute> {
        Ok(IPv4StaticRoute {
            admin_dist: self.admin_dist,
            bfd: self.bfd,
            destination: self.destination,
            interface: self.interface,
            metric: self.metric,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            nexthop: self.nexthop,
            path_monitor: self.path_monitor,
            route_table: self.route_table,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for IPv4StaticRouteBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IPv4StaticRouteBuilder([REDACTED])")
    }
}
impl fmt::Debug for IPv4StaticRoute {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IPv4StaticRoute([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.IPv6Nexthop`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IPv6Nexthop {
    #[serde(rename = "discard", default)]
    pub discard: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "fqdn", default)]
    pub fqdn: Patch<String>,
    #[serde(rename = "ipv6_address", default)]
    pub ipv6_address: Patch<String>,
    #[serde(rename = "next_lr", default)]
    pub next_lr: Patch<String>,
    #[serde(rename = "next_vr", default)]
    pub next_vr: Patch<String>,
    #[serde(rename = "receive", default)]
    pub receive: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "tunnel", default)]
    pub tunnel: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IPv6Nexthop {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "discard",
            "fqdn",
            "ipv6_address",
            "next_lr",
            "next_vr",
            "receive",
            "tunnel",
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
        if !self.discard.is_unset() {
            map.serialize_entry("discard", &self.discard)?;
        }
        if !self.fqdn.is_unset() {
            map.serialize_entry("fqdn", &self.fqdn)?;
        }
        if !self.ipv6_address.is_unset() {
            map.serialize_entry("ipv6_address", &self.ipv6_address)?;
        }
        if !self.next_lr.is_unset() {
            map.serialize_entry("next_lr", &self.next_lr)?;
        }
        if !self.next_vr.is_unset() {
            map.serialize_entry("next_vr", &self.next_vr)?;
        }
        if !self.receive.is_unset() {
            map.serialize_entry("receive", &self.receive)?;
        }
        if !self.tunnel.is_unset() {
            map.serialize_entry("tunnel", &self.tunnel)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IPv6Nexthop {
    pub fn builder() -> IPv6NexthopBuilder {
        <IPv6NexthopBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct IPv6NexthopBuilder {
    discard: Patch<TypedMap<JsonValue>>,
    fqdn: Patch<String>,
    ipv6_address: Patch<String>,
    next_lr: Patch<String>,
    next_vr: Patch<String>,
    receive: Patch<TypedMap<JsonValue>>,
    tunnel: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl IPv6NexthopBuilder {
    pub fn discard(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.discard = value;
        self
    }
    pub fn fqdn(mut self, value: Patch<String>) -> Self {
        self.fqdn = value;
        self
    }
    pub fn ipv6_address(mut self, value: Patch<String>) -> Self {
        self.ipv6_address = value;
        self
    }
    pub fn next_lr(mut self, value: Patch<String>) -> Self {
        self.next_lr = value;
        self
    }
    pub fn next_vr(mut self, value: Patch<String>) -> Self {
        self.next_vr = value;
        self
    }
    pub fn receive(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.receive = value;
        self
    }
    pub fn tunnel(mut self, value: Patch<String>) -> Self {
        self.tunnel = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IPv6Nexthop> {
        Ok(IPv6Nexthop {
            discard: self.discard,
            fqdn: self.fqdn,
            ipv6_address: self.ipv6_address,
            next_lr: self.next_lr,
            next_vr: self.next_vr,
            receive: self.receive,
            tunnel: self.tunnel,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for IPv6NexthopBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IPv6NexthopBuilder([REDACTED])")
    }
}
impl fmt::Debug for IPv6Nexthop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IPv6Nexthop([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.IPv6RouteTable`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IPv6RouteTable {
    #[serde(rename = "both", default)]
    pub both: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "multicast", default)]
    pub multicast: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "no_install", default)]
    pub no_install: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "unicast", default)]
    pub unicast: Patch<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IPv6RouteTable {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["both", "multicast", "no_install", "unicast"];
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
        if !self.both.is_unset() {
            map.serialize_entry("both", &self.both)?;
        }
        if !self.multicast.is_unset() {
            map.serialize_entry("multicast", &self.multicast)?;
        }
        if !self.no_install.is_unset() {
            map.serialize_entry("no_install", &self.no_install)?;
        }
        if !self.unicast.is_unset() {
            map.serialize_entry("unicast", &self.unicast)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IPv6RouteTable {
    pub fn builder() -> IPv6RouteTableBuilder {
        <IPv6RouteTableBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct IPv6RouteTableBuilder {
    both: Patch<TypedMap<JsonValue>>,
    multicast: Patch<TypedMap<JsonValue>>,
    no_install: Patch<TypedMap<JsonValue>>,
    unicast: Patch<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl IPv6RouteTableBuilder {
    pub fn both(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.both = value;
        self
    }
    pub fn multicast(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.multicast = value;
        self
    }
    pub fn no_install(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.no_install = value;
        self
    }
    pub fn unicast(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.unicast = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IPv6RouteTable> {
        Ok(IPv6RouteTable {
            both: self.both,
            multicast: self.multicast,
            no_install: self.no_install,
            unicast: self.unicast,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for IPv6RouteTableBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IPv6RouteTableBuilder([REDACTED])")
    }
}
impl fmt::Debug for IPv6RouteTable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IPv6RouteTable([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.IPv6StaticRoute`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IPv6StaticRoute {
    #[serde(rename = "admin_dist", default)]
    pub admin_dist: Patch<i64>,
    #[serde(rename = "bfd", default)]
    pub bfd: Patch<BfdProfile>,
    #[serde(rename = "destination", default)]
    pub destination: Patch<String>,
    #[serde(rename = "interface", default)]
    pub interface: Patch<String>,
    #[serde(rename = "metric", default)]
    pub metric: Patch<i64>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "nexthop", default)]
    pub nexthop: Patch<IPv6Nexthop>,
    #[serde(rename = "option", default)]
    pub option: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "path_monitor", default)]
    pub path_monitor: Patch<PathMonitor>,
    #[serde(rename = "route_table", default)]
    pub route_table: Patch<IPv6RouteTable>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IPv6StaticRoute {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "admin_dist",
            "bfd",
            "destination",
            "interface",
            "metric",
            "name",
            "nexthop",
            "option",
            "path_monitor",
            "route_table",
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
        if !self.admin_dist.is_unset() {
            map.serialize_entry("admin_dist", &self.admin_dist)?;
        }
        if !self.bfd.is_unset() {
            map.serialize_entry("bfd", &self.bfd)?;
        }
        if !self.destination.is_unset() {
            map.serialize_entry("destination", &self.destination)?;
        }
        if !self.interface.is_unset() {
            map.serialize_entry("interface", &self.interface)?;
        }
        if !self.metric.is_unset() {
            map.serialize_entry("metric", &self.metric)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.nexthop.is_unset() {
            map.serialize_entry("nexthop", &self.nexthop)?;
        }
        if !self.option.is_unset() {
            map.serialize_entry("option", &self.option)?;
        }
        if !self.path_monitor.is_unset() {
            map.serialize_entry("path_monitor", &self.path_monitor)?;
        }
        if !self.route_table.is_unset() {
            map.serialize_entry("route_table", &self.route_table)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IPv6StaticRoute {
    pub fn builder() -> IPv6StaticRouteBuilder {
        <IPv6StaticRouteBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct IPv6StaticRouteBuilder {
    admin_dist: Patch<i64>,
    bfd: Patch<BfdProfile>,
    destination: Patch<String>,
    interface: Patch<String>,
    metric: Patch<i64>,
    name: Option<String>,
    nexthop: Patch<IPv6Nexthop>,
    option: Patch<TypedMap<JsonValue>>,
    path_monitor: Patch<PathMonitor>,
    route_table: Patch<IPv6RouteTable>,
    extensions: Extensions<JsonValue>,
}
impl IPv6StaticRouteBuilder {
    pub fn admin_dist(mut self, value: Patch<i64>) -> Self {
        self.admin_dist = value;
        self
    }
    pub fn bfd(mut self, value: Patch<BfdProfile>) -> Self {
        self.bfd = value;
        self
    }
    pub fn destination(mut self, value: Patch<String>) -> Self {
        self.destination = value;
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
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn nexthop(mut self, value: Patch<IPv6Nexthop>) -> Self {
        self.nexthop = value;
        self
    }
    pub fn option(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.option = value;
        self
    }
    pub fn path_monitor(mut self, value: Patch<PathMonitor>) -> Self {
        self.path_monitor = value;
        self
    }
    pub fn route_table(mut self, value: Patch<IPv6RouteTable>) -> Self {
        self.route_table = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IPv6StaticRoute> {
        Ok(IPv6StaticRoute {
            admin_dist: self.admin_dist,
            bfd: self.bfd,
            destination: self.destination,
            interface: self.interface,
            metric: self.metric,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            nexthop: self.nexthop,
            option: self.option,
            path_monitor: self.path_monitor,
            route_table: self.route_table,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for IPv6StaticRouteBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IPv6StaticRouteBuilder([REDACTED])")
    }
}
impl fmt::Debug for IPv6StaticRoute {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IPv6StaticRoute([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.LogicalRouterBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LogicalRouterBaseModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "routing_stack", default)]
    pub routing_stack: Patch<RoutingStackEnum>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "vrf", default)]
    pub vrf: Patch<Vec<VrfConfig>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LogicalRouterBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "device",
            "folder",
            "name",
            "routing_stack",
            "snippet",
            "vrf",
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
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.routing_stack.is_unset() {
            map.serialize_entry("routing_stack", &self.routing_stack)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.vrf.is_unset() {
            map.serialize_entry("vrf", &self.vrf)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LogicalRouterBaseModel {
    pub fn builder() -> LogicalRouterBaseModelBuilder {
        <LogicalRouterBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct LogicalRouterBaseModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    name: Option<String>,
    routing_stack: Patch<RoutingStackEnum>,
    snippet: Patch<String>,
    vrf: Patch<Vec<VrfConfig>>,
    extensions: Extensions<JsonValue>,
}
impl LogicalRouterBaseModelBuilder {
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
    pub fn routing_stack(mut self, value: Patch<RoutingStackEnum>) -> Self {
        self.routing_stack = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn vrf(mut self, value: Patch<Vec<VrfConfig>>) -> Self {
        self.vrf = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LogicalRouterBaseModel> {
        Ok(LogicalRouterBaseModel {
            device: self.device,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            routing_stack: self.routing_stack,
            snippet: self.snippet,
            vrf: self.vrf,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for LogicalRouterBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LogicalRouterBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for LogicalRouterBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LogicalRouterBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.LogicalRouterCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LogicalRouterCreateModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "routing_stack", default)]
    pub routing_stack: Patch<RoutingStackEnum>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "vrf", default)]
    pub vrf: Patch<Vec<VrfConfig>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LogicalRouterCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "device",
            "folder",
            "name",
            "routing_stack",
            "snippet",
            "vrf",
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
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.routing_stack.is_unset() {
            map.serialize_entry("routing_stack", &self.routing_stack)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.vrf.is_unset() {
            map.serialize_entry("vrf", &self.vrf)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LogicalRouterCreateModel {
    pub fn builder() -> LogicalRouterCreateModelBuilder {
        <LogicalRouterCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct LogicalRouterCreateModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    name: Option<String>,
    routing_stack: Patch<RoutingStackEnum>,
    snippet: Patch<String>,
    vrf: Patch<Vec<VrfConfig>>,
    extensions: Extensions<JsonValue>,
}
impl LogicalRouterCreateModelBuilder {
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
    pub fn routing_stack(mut self, value: Patch<RoutingStackEnum>) -> Self {
        self.routing_stack = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn vrf(mut self, value: Patch<Vec<VrfConfig>>) -> Self {
        self.vrf = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LogicalRouterCreateModel> {
        Ok(LogicalRouterCreateModel {
            device: self.device,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            routing_stack: self.routing_stack,
            snippet: self.snippet,
            vrf: self.vrf,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for LogicalRouterCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LogicalRouterCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for LogicalRouterCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LogicalRouterCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.LogicalRouterResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LogicalRouterResponseModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "routing_stack", default)]
    pub routing_stack: Patch<RoutingStackEnum>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "vrf", default)]
    pub vrf: Patch<Vec<VrfConfig>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LogicalRouterResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "device",
            "folder",
            "id",
            "name",
            "routing_stack",
            "snippet",
            "vrf",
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
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        if !self.routing_stack.is_unset() {
            map.serialize_entry("routing_stack", &self.routing_stack)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.vrf.is_unset() {
            map.serialize_entry("vrf", &self.vrf)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LogicalRouterResponseModel {
    pub fn builder() -> LogicalRouterResponseModelBuilder {
        <LogicalRouterResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct LogicalRouterResponseModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    routing_stack: Patch<RoutingStackEnum>,
    snippet: Patch<String>,
    vrf: Patch<Vec<VrfConfig>>,
    extensions: Extensions<JsonValue>,
}
impl LogicalRouterResponseModelBuilder {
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
    pub fn routing_stack(mut self, value: Patch<RoutingStackEnum>) -> Self {
        self.routing_stack = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn vrf(mut self, value: Patch<Vec<VrfConfig>>) -> Self {
        self.vrf = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LogicalRouterResponseModel> {
        Ok(LogicalRouterResponseModel {
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            routing_stack: self.routing_stack,
            snippet: self.snippet,
            vrf: self.vrf,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for LogicalRouterResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LogicalRouterResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for LogicalRouterResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LogicalRouterResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.LogicalRouterUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LogicalRouterUpdateModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "routing_stack", default)]
    pub routing_stack: Patch<RoutingStackEnum>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "vrf", default)]
    pub vrf: Patch<Vec<VrfConfig>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LogicalRouterUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "device",
            "folder",
            "id",
            "name",
            "routing_stack",
            "snippet",
            "vrf",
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
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        if !self.routing_stack.is_unset() {
            map.serialize_entry("routing_stack", &self.routing_stack)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.vrf.is_unset() {
            map.serialize_entry("vrf", &self.vrf)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LogicalRouterUpdateModel {
    pub fn builder() -> LogicalRouterUpdateModelBuilder {
        <LogicalRouterUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct LogicalRouterUpdateModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    routing_stack: Patch<RoutingStackEnum>,
    snippet: Patch<String>,
    vrf: Patch<Vec<VrfConfig>>,
    extensions: Extensions<JsonValue>,
}
impl LogicalRouterUpdateModelBuilder {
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
    pub fn routing_stack(mut self, value: Patch<RoutingStackEnum>) -> Self {
        self.routing_stack = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn vrf(mut self, value: Patch<Vec<VrfConfig>>) -> Self {
        self.vrf = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LogicalRouterUpdateModel> {
        Ok(LogicalRouterUpdateModel {
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            routing_stack: self.routing_stack,
            snippet: self.snippet,
            vrf: self.vrf,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for LogicalRouterUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LogicalRouterUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for LogicalRouterUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LogicalRouterUpdateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.MonitorDestination`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct MonitorDestination {
    #[serde(rename = "count", default)]
    pub count: Patch<i64>,
    #[serde(rename = "destination", default)]
    pub destination: Patch<String>,
    #[serde(rename = "destination_fqdn", default)]
    pub destination_fqdn: Patch<String>,
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(rename = "interval", default)]
    pub interval: Patch<i64>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "source", default)]
    pub source: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for MonitorDestination {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "count",
            "destination",
            "destination_fqdn",
            "enable",
            "interval",
            "name",
            "source",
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
        if !self.count.is_unset() {
            map.serialize_entry("count", &self.count)?;
        }
        if !self.destination.is_unset() {
            map.serialize_entry("destination", &self.destination)?;
        }
        if !self.destination_fqdn.is_unset() {
            map.serialize_entry("destination_fqdn", &self.destination_fqdn)?;
        }
        if !self.enable.is_unset() {
            map.serialize_entry("enable", &self.enable)?;
        }
        if !self.interval.is_unset() {
            map.serialize_entry("interval", &self.interval)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.source.is_unset() {
            map.serialize_entry("source", &self.source)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl MonitorDestination {
    pub fn builder() -> MonitorDestinationBuilder {
        <MonitorDestinationBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct MonitorDestinationBuilder {
    count: Patch<i64>,
    destination: Patch<String>,
    destination_fqdn: Patch<String>,
    enable: Patch<bool>,
    interval: Patch<i64>,
    name: Option<String>,
    source: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl MonitorDestinationBuilder {
    pub fn count(mut self, value: Patch<i64>) -> Self {
        self.count = value;
        self
    }
    pub fn destination(mut self, value: Patch<String>) -> Self {
        self.destination = value;
        self
    }
    pub fn destination_fqdn(mut self, value: Patch<String>) -> Self {
        self.destination_fqdn = value;
        self
    }
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn interval(mut self, value: Patch<i64>) -> Self {
        self.interval = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn source(mut self, value: Patch<String>) -> Self {
        self.source = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<MonitorDestination> {
        Ok(MonitorDestination {
            count: self.count,
            destination: self.destination,
            destination_fqdn: self.destination_fqdn,
            enable: self.enable,
            interval: self.interval,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            source: self.source,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for MonitorDestinationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MonitorDestinationBuilder([REDACTED])")
    }
}
impl fmt::Debug for MonitorDestination {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MonitorDestination([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.OspfArea`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OspfArea {
    #[serde(rename = "authentication", default)]
    pub authentication: Patch<String>,
    #[serde(rename = "interface", default)]
    pub interface: Patch<Vec<OspfInterface>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "range", default)]
    pub range: Patch<Vec<OspfAreaRange>>,
    #[serde(rename = "type", default)]
    pub r#type: Patch<OspfAreaType>,
    #[serde(rename = "virtual_link", default)]
    pub virtual_link: Patch<Vec<OspfVirtualLink>>,
    #[serde(rename = "vr_range", default)]
    pub vr_range: Patch<Vec<OspfAreaVrRange>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OspfArea {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "authentication",
            "interface",
            "name",
            "range",
            "type",
            "virtual_link",
            "vr_range",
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
        if !self.authentication.is_unset() {
            map.serialize_entry("authentication", &self.authentication)?;
        }
        if !self.interface.is_unset() {
            map.serialize_entry("interface", &self.interface)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.range.is_unset() {
            map.serialize_entry("range", &self.range)?;
        }
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        if !self.virtual_link.is_unset() {
            map.serialize_entry("virtual_link", &self.virtual_link)?;
        }
        if !self.vr_range.is_unset() {
            map.serialize_entry("vr_range", &self.vr_range)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl OspfArea {
    pub fn builder() -> OspfAreaBuilder {
        <OspfAreaBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct OspfAreaBuilder {
    authentication: Patch<String>,
    interface: Patch<Vec<OspfInterface>>,
    name: Option<String>,
    range: Patch<Vec<OspfAreaRange>>,
    r#type: Patch<OspfAreaType>,
    virtual_link: Patch<Vec<OspfVirtualLink>>,
    vr_range: Patch<Vec<OspfAreaVrRange>>,
    extensions: Extensions<JsonValue>,
}
impl OspfAreaBuilder {
    pub fn authentication(mut self, value: Patch<String>) -> Self {
        self.authentication = value;
        self
    }
    pub fn interface(mut self, value: Patch<Vec<OspfInterface>>) -> Self {
        self.interface = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn range(mut self, value: Patch<Vec<OspfAreaRange>>) -> Self {
        self.range = value;
        self
    }
    pub fn r#type(mut self, value: Patch<OspfAreaType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn virtual_link(mut self, value: Patch<Vec<OspfVirtualLink>>) -> Self {
        self.virtual_link = value;
        self
    }
    pub fn vr_range(mut self, value: Patch<Vec<OspfAreaVrRange>>) -> Self {
        self.vr_range = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<OspfArea> {
        Ok(OspfArea {
            authentication: self.authentication,
            interface: self.interface,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            range: self.range,
            r#type: self.r#type,
            virtual_link: self.virtual_link,
            vr_range: self.vr_range,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for OspfAreaBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfAreaBuilder([REDACTED])")
    }
}
impl fmt::Debug for OspfArea {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfArea([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.OspfAreaRange`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OspfAreaRange {
    #[serde(rename = "advertise", default)]
    pub advertise: Patch<bool>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "substitute", default)]
    pub substitute: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OspfAreaRange {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["advertise", "name", "substitute"];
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
        if !self.advertise.is_unset() {
            map.serialize_entry("advertise", &self.advertise)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.substitute.is_unset() {
            map.serialize_entry("substitute", &self.substitute)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl OspfAreaRange {
    pub fn builder() -> OspfAreaRangeBuilder {
        <OspfAreaRangeBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct OspfAreaRangeBuilder {
    advertise: Patch<bool>,
    name: Option<String>,
    substitute: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl OspfAreaRangeBuilder {
    pub fn advertise(mut self, value: Patch<bool>) -> Self {
        self.advertise = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn substitute(mut self, value: Patch<String>) -> Self {
        self.substitute = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<OspfAreaRange> {
        Ok(OspfAreaRange {
            advertise: self.advertise,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            substitute: self.substitute,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for OspfAreaRangeBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfAreaRangeBuilder([REDACTED])")
    }
}
impl fmt::Debug for OspfAreaRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfAreaRange([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.OspfAreaType`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OspfAreaType {
    #[serde(rename = "normal", default)]
    pub normal: Patch<OspfNormalArea>,
    #[serde(rename = "nssa", default)]
    pub nssa: Patch<OspfNssaArea>,
    #[serde(rename = "stub", default)]
    pub stub: Patch<OspfStubArea>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OspfAreaType {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["normal", "nssa", "stub"];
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
        if !self.normal.is_unset() {
            map.serialize_entry("normal", &self.normal)?;
        }
        if !self.nssa.is_unset() {
            map.serialize_entry("nssa", &self.nssa)?;
        }
        if !self.stub.is_unset() {
            map.serialize_entry("stub", &self.stub)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl OspfAreaType {
    pub fn builder() -> OspfAreaTypeBuilder {
        <OspfAreaTypeBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct OspfAreaTypeBuilder {
    normal: Patch<OspfNormalArea>,
    nssa: Patch<OspfNssaArea>,
    stub: Patch<OspfStubArea>,
    extensions: Extensions<JsonValue>,
}
impl OspfAreaTypeBuilder {
    pub fn normal(mut self, value: Patch<OspfNormalArea>) -> Self {
        self.normal = value;
        self
    }
    pub fn nssa(mut self, value: Patch<OspfNssaArea>) -> Self {
        self.nssa = value;
        self
    }
    pub fn stub(mut self, value: Patch<OspfStubArea>) -> Self {
        self.stub = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<OspfAreaType> {
        Ok(OspfAreaType {
            normal: self.normal,
            nssa: self.nssa,
            stub: self.stub,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for OspfAreaTypeBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfAreaTypeBuilder([REDACTED])")
    }
}
impl fmt::Debug for OspfAreaType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfAreaType([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.OspfAreaVrRange`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OspfAreaVrRange {
    #[serde(rename = "advertise", default)]
    pub advertise: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "suppress", default)]
    pub suppress: Patch<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OspfAreaVrRange {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["advertise", "name", "suppress"];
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
        if !self.advertise.is_unset() {
            map.serialize_entry("advertise", &self.advertise)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.suppress.is_unset() {
            map.serialize_entry("suppress", &self.suppress)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl OspfAreaVrRange {
    pub fn builder() -> OspfAreaVrRangeBuilder {
        <OspfAreaVrRangeBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct OspfAreaVrRangeBuilder {
    advertise: Patch<TypedMap<JsonValue>>,
    name: Option<String>,
    suppress: Patch<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl OspfAreaVrRangeBuilder {
    pub fn advertise(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.advertise = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn suppress(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.suppress = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<OspfAreaVrRange> {
        Ok(OspfAreaVrRange {
            advertise: self.advertise,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            suppress: self.suppress,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for OspfAreaVrRangeBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfAreaVrRangeBuilder([REDACTED])")
    }
}
impl fmt::Debug for OspfAreaVrRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfAreaVrRange([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.OspfAuthProfile`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OspfAuthProfile {
    #[serde(rename = "md5", default)]
    pub md5: Patch<Vec<OspfMd5Key>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "password", default)]
    pub password: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OspfAuthProfile {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["md5", "name", "password"];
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
        if !self.md5.is_unset() {
            map.serialize_entry("md5", &self.md5)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.password.is_unset() {
            map.serialize_entry("password", &self.password)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl OspfAuthProfile {
    pub fn builder() -> OspfAuthProfileBuilder {
        <OspfAuthProfileBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct OspfAuthProfileBuilder {
    md5: Patch<Vec<OspfMd5Key>>,
    name: Option<String>,
    password: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl OspfAuthProfileBuilder {
    pub fn md5(mut self, value: Patch<Vec<OspfMd5Key>>) -> Self {
        self.md5 = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn password(mut self, value: Patch<String>) -> Self {
        self.password = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<OspfAuthProfile> {
        Ok(OspfAuthProfile {
            md5: self.md5,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            password: self.password,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for OspfAuthProfileBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfAuthProfileBuilder([REDACTED])")
    }
}
impl fmt::Debug for OspfAuthProfile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfAuthProfile([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.OspfConfig`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OspfConfig {
    #[serde(rename = "allow_redist_default_route", default)]
    pub allow_redist_default_route: Patch<bool>,
    #[serde(rename = "area", default)]
    pub area: Patch<Vec<OspfArea>>,
    #[serde(rename = "auth_profile", default)]
    pub auth_profile: Patch<Vec<OspfAuthProfile>>,
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(rename = "export_rules", default)]
    pub export_rules: Patch<Vec<OspfExportRule>>,
    #[serde(rename = "flood_prevention", default)]
    pub flood_prevention: Patch<OspfFloodPrevention>,
    #[serde(rename = "global_bfd", default)]
    pub global_bfd: Patch<BfdProfile>,
    #[serde(rename = "global_if_timer", default)]
    pub global_if_timer: Patch<String>,
    #[serde(rename = "graceful_restart", default)]
    pub graceful_restart: Patch<OspfGracefulRestart>,
    #[serde(rename = "redistribution_profile", default)]
    pub redistribution_profile: Patch<String>,
    #[serde(rename = "reject_default_route", default)]
    pub reject_default_route: Patch<bool>,
    #[serde(rename = "rfc1583", default)]
    pub rfc1583: Patch<bool>,
    #[serde(rename = "router_id", default)]
    pub router_id: Patch<String>,
    #[serde(rename = "spf_timer", default)]
    pub spf_timer: Patch<String>,
    #[serde(rename = "vr_timers", default)]
    pub vr_timers: Patch<OspfVrTimers>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OspfConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "allow_redist_default_route",
            "area",
            "auth_profile",
            "enable",
            "export_rules",
            "flood_prevention",
            "global_bfd",
            "global_if_timer",
            "graceful_restart",
            "redistribution_profile",
            "reject_default_route",
            "rfc1583",
            "router_id",
            "spf_timer",
            "vr_timers",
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
        if !self.allow_redist_default_route.is_unset() {
            map.serialize_entry(
                "allow_redist_default_route",
                &self.allow_redist_default_route,
            )?;
        }
        if !self.area.is_unset() {
            map.serialize_entry("area", &self.area)?;
        }
        if !self.auth_profile.is_unset() {
            map.serialize_entry("auth_profile", &self.auth_profile)?;
        }
        if !self.enable.is_unset() {
            map.serialize_entry("enable", &self.enable)?;
        }
        if !self.export_rules.is_unset() {
            map.serialize_entry("export_rules", &self.export_rules)?;
        }
        if !self.flood_prevention.is_unset() {
            map.serialize_entry("flood_prevention", &self.flood_prevention)?;
        }
        if !self.global_bfd.is_unset() {
            map.serialize_entry("global_bfd", &self.global_bfd)?;
        }
        if !self.global_if_timer.is_unset() {
            map.serialize_entry("global_if_timer", &self.global_if_timer)?;
        }
        if !self.graceful_restart.is_unset() {
            map.serialize_entry("graceful_restart", &self.graceful_restart)?;
        }
        if !self.redistribution_profile.is_unset() {
            map.serialize_entry("redistribution_profile", &self.redistribution_profile)?;
        }
        if !self.reject_default_route.is_unset() {
            map.serialize_entry("reject_default_route", &self.reject_default_route)?;
        }
        if !self.rfc1583.is_unset() {
            map.serialize_entry("rfc1583", &self.rfc1583)?;
        }
        if !self.router_id.is_unset() {
            map.serialize_entry("router_id", &self.router_id)?;
        }
        if !self.spf_timer.is_unset() {
            map.serialize_entry("spf_timer", &self.spf_timer)?;
        }
        if !self.vr_timers.is_unset() {
            map.serialize_entry("vr_timers", &self.vr_timers)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl OspfConfig {
    pub fn builder() -> OspfConfigBuilder {
        <OspfConfigBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct OspfConfigBuilder {
    allow_redist_default_route: Patch<bool>,
    area: Patch<Vec<OspfArea>>,
    auth_profile: Patch<Vec<OspfAuthProfile>>,
    enable: Patch<bool>,
    export_rules: Patch<Vec<OspfExportRule>>,
    flood_prevention: Patch<OspfFloodPrevention>,
    global_bfd: Patch<BfdProfile>,
    global_if_timer: Patch<String>,
    graceful_restart: Patch<OspfGracefulRestart>,
    redistribution_profile: Patch<String>,
    reject_default_route: Patch<bool>,
    rfc1583: Patch<bool>,
    router_id: Patch<String>,
    spf_timer: Patch<String>,
    vr_timers: Patch<OspfVrTimers>,
    extensions: Extensions<JsonValue>,
}
impl OspfConfigBuilder {
    pub fn allow_redist_default_route(mut self, value: Patch<bool>) -> Self {
        self.allow_redist_default_route = value;
        self
    }
    pub fn area(mut self, value: Patch<Vec<OspfArea>>) -> Self {
        self.area = value;
        self
    }
    pub fn auth_profile(mut self, value: Patch<Vec<OspfAuthProfile>>) -> Self {
        self.auth_profile = value;
        self
    }
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn export_rules(mut self, value: Patch<Vec<OspfExportRule>>) -> Self {
        self.export_rules = value;
        self
    }
    pub fn flood_prevention(mut self, value: Patch<OspfFloodPrevention>) -> Self {
        self.flood_prevention = value;
        self
    }
    pub fn global_bfd(mut self, value: Patch<BfdProfile>) -> Self {
        self.global_bfd = value;
        self
    }
    pub fn global_if_timer(mut self, value: Patch<String>) -> Self {
        self.global_if_timer = value;
        self
    }
    pub fn graceful_restart(mut self, value: Patch<OspfGracefulRestart>) -> Self {
        self.graceful_restart = value;
        self
    }
    pub fn redistribution_profile(mut self, value: Patch<String>) -> Self {
        self.redistribution_profile = value;
        self
    }
    pub fn reject_default_route(mut self, value: Patch<bool>) -> Self {
        self.reject_default_route = value;
        self
    }
    pub fn rfc1583(mut self, value: Patch<bool>) -> Self {
        self.rfc1583 = value;
        self
    }
    pub fn router_id(mut self, value: Patch<String>) -> Self {
        self.router_id = value;
        self
    }
    pub fn spf_timer(mut self, value: Patch<String>) -> Self {
        self.spf_timer = value;
        self
    }
    pub fn vr_timers(mut self, value: Patch<OspfVrTimers>) -> Self {
        self.vr_timers = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<OspfConfig> {
        Ok(OspfConfig {
            allow_redist_default_route: self.allow_redist_default_route,
            area: self.area,
            auth_profile: self.auth_profile,
            enable: self.enable,
            export_rules: self.export_rules,
            flood_prevention: self.flood_prevention,
            global_bfd: self.global_bfd,
            global_if_timer: self.global_if_timer,
            graceful_restart: self.graceful_restart,
            redistribution_profile: self.redistribution_profile,
            reject_default_route: self.reject_default_route,
            rfc1583: self.rfc1583,
            router_id: self.router_id,
            spf_timer: self.spf_timer,
            vr_timers: self.vr_timers,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for OspfConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for OspfConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfConfig([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.OspfExportRule`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OspfExportRule {
    #[serde(rename = "metric", default)]
    pub metric: Patch<i64>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "new_path_type", default)]
    pub new_path_type: Patch<String>,
    #[serde(rename = "new_tag", default)]
    pub new_tag: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OspfExportRule {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["metric", "name", "new_path_type", "new_tag"];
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
        map.serialize_entry("name", &self.name)?;
        if !self.new_path_type.is_unset() {
            map.serialize_entry("new_path_type", &self.new_path_type)?;
        }
        if !self.new_tag.is_unset() {
            map.serialize_entry("new_tag", &self.new_tag)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl OspfExportRule {
    pub fn builder() -> OspfExportRuleBuilder {
        <OspfExportRuleBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct OspfExportRuleBuilder {
    metric: Patch<i64>,
    name: Option<String>,
    new_path_type: Patch<String>,
    new_tag: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl OspfExportRuleBuilder {
    pub fn metric(mut self, value: Patch<i64>) -> Self {
        self.metric = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn new_path_type(mut self, value: Patch<String>) -> Self {
        self.new_path_type = value;
        self
    }
    pub fn new_tag(mut self, value: Patch<String>) -> Self {
        self.new_tag = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<OspfExportRule> {
        Ok(OspfExportRule {
            metric: self.metric,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            new_path_type: self.new_path_type,
            new_tag: self.new_tag,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for OspfExportRuleBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfExportRuleBuilder([REDACTED])")
    }
}
impl fmt::Debug for OspfExportRule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfExportRule([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.OspfFloodPrevention`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OspfFloodPrevention {
    #[serde(rename = "hello", default)]
    pub hello: Patch<OspfFloodPreventionEntry>,
    #[serde(rename = "lsa", default)]
    pub lsa: Patch<OspfFloodPreventionEntry>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OspfFloodPrevention {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["hello", "lsa"];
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
        if !self.hello.is_unset() {
            map.serialize_entry("hello", &self.hello)?;
        }
        if !self.lsa.is_unset() {
            map.serialize_entry("lsa", &self.lsa)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl OspfFloodPrevention {
    pub fn builder() -> OspfFloodPreventionBuilder {
        <OspfFloodPreventionBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct OspfFloodPreventionBuilder {
    hello: Patch<OspfFloodPreventionEntry>,
    lsa: Patch<OspfFloodPreventionEntry>,
    extensions: Extensions<JsonValue>,
}
impl OspfFloodPreventionBuilder {
    pub fn hello(mut self, value: Patch<OspfFloodPreventionEntry>) -> Self {
        self.hello = value;
        self
    }
    pub fn lsa(mut self, value: Patch<OspfFloodPreventionEntry>) -> Self {
        self.lsa = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<OspfFloodPrevention> {
        Ok(OspfFloodPrevention {
            hello: self.hello,
            lsa: self.lsa,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for OspfFloodPreventionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfFloodPreventionBuilder([REDACTED])")
    }
}
impl fmt::Debug for OspfFloodPrevention {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfFloodPrevention([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.OspfFloodPreventionEntry`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OspfFloodPreventionEntry {
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(rename = "max_packet", default)]
    pub max_packet: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OspfFloodPreventionEntry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["enable", "max_packet"];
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
        if !self.enable.is_unset() {
            map.serialize_entry("enable", &self.enable)?;
        }
        if !self.max_packet.is_unset() {
            map.serialize_entry("max_packet", &self.max_packet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl OspfFloodPreventionEntry {
    pub fn builder() -> OspfFloodPreventionEntryBuilder {
        <OspfFloodPreventionEntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct OspfFloodPreventionEntryBuilder {
    enable: Patch<bool>,
    max_packet: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl OspfFloodPreventionEntryBuilder {
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn max_packet(mut self, value: Patch<i64>) -> Self {
        self.max_packet = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<OspfFloodPreventionEntry> {
        Ok(OspfFloodPreventionEntry {
            enable: self.enable,
            max_packet: self.max_packet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for OspfFloodPreventionEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfFloodPreventionEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for OspfFloodPreventionEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfFloodPreventionEntry([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.OspfGracefulRestart`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OspfGracefulRestart {
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(rename = "grace_period", default)]
    pub grace_period: Patch<i64>,
    #[serde(rename = "helper_enable", default)]
    pub helper_enable: Patch<bool>,
    #[serde(rename = "max_neighbor_restart_time", default)]
    pub max_neighbor_restart_time: Patch<i64>,
    #[serde(rename = "strict_LSA_checking", default)]
    pub strict_lsa_checking: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OspfGracefulRestart {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "enable",
            "grace_period",
            "helper_enable",
            "max_neighbor_restart_time",
            "strict_LSA_checking",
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
        if !self.enable.is_unset() {
            map.serialize_entry("enable", &self.enable)?;
        }
        if !self.grace_period.is_unset() {
            map.serialize_entry("grace_period", &self.grace_period)?;
        }
        if !self.helper_enable.is_unset() {
            map.serialize_entry("helper_enable", &self.helper_enable)?;
        }
        if !self.max_neighbor_restart_time.is_unset() {
            map.serialize_entry("max_neighbor_restart_time", &self.max_neighbor_restart_time)?;
        }
        if !self.strict_lsa_checking.is_unset() {
            map.serialize_entry("strict_LSA_checking", &self.strict_lsa_checking)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl OspfGracefulRestart {
    pub fn builder() -> OspfGracefulRestartBuilder {
        <OspfGracefulRestartBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct OspfGracefulRestartBuilder {
    enable: Patch<bool>,
    grace_period: Patch<i64>,
    helper_enable: Patch<bool>,
    max_neighbor_restart_time: Patch<i64>,
    strict_lsa_checking: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl OspfGracefulRestartBuilder {
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn grace_period(mut self, value: Patch<i64>) -> Self {
        self.grace_period = value;
        self
    }
    pub fn helper_enable(mut self, value: Patch<bool>) -> Self {
        self.helper_enable = value;
        self
    }
    pub fn max_neighbor_restart_time(mut self, value: Patch<i64>) -> Self {
        self.max_neighbor_restart_time = value;
        self
    }
    pub fn strict_lsa_checking(mut self, value: Patch<bool>) -> Self {
        self.strict_lsa_checking = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<OspfGracefulRestart> {
        Ok(OspfGracefulRestart {
            enable: self.enable,
            grace_period: self.grace_period,
            helper_enable: self.helper_enable,
            max_neighbor_restart_time: self.max_neighbor_restart_time,
            strict_lsa_checking: self.strict_lsa_checking,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for OspfGracefulRestartBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfGracefulRestartBuilder([REDACTED])")
    }
}
impl fmt::Debug for OspfGracefulRestart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfGracefulRestart([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.OspfInterface`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OspfInterface {
    #[serde(rename = "authentication", default)]
    pub authentication: Patch<String>,
    #[serde(rename = "bfd", default)]
    pub bfd: Patch<BfdProfile>,
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(rename = "link_type", default)]
    pub link_type: Patch<OspfLinkType>,
    #[serde(rename = "metric", default)]
    pub metric: Patch<i64>,
    #[serde(rename = "mtu_ignore", default)]
    pub mtu_ignore: Patch<bool>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "passive", default)]
    pub passive: Patch<bool>,
    #[serde(rename = "priority", default)]
    pub priority: Patch<i64>,
    #[serde(rename = "timing", default)]
    pub timing: Patch<String>,
    #[serde(rename = "vr_timing", default)]
    pub vr_timing: Patch<OspfInterfaceVrTiming>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OspfInterface {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "authentication",
            "bfd",
            "enable",
            "link_type",
            "metric",
            "mtu_ignore",
            "name",
            "passive",
            "priority",
            "timing",
            "vr_timing",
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
        if !self.authentication.is_unset() {
            map.serialize_entry("authentication", &self.authentication)?;
        }
        if !self.bfd.is_unset() {
            map.serialize_entry("bfd", &self.bfd)?;
        }
        if !self.enable.is_unset() {
            map.serialize_entry("enable", &self.enable)?;
        }
        if !self.link_type.is_unset() {
            map.serialize_entry("link_type", &self.link_type)?;
        }
        if !self.metric.is_unset() {
            map.serialize_entry("metric", &self.metric)?;
        }
        if !self.mtu_ignore.is_unset() {
            map.serialize_entry("mtu_ignore", &self.mtu_ignore)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.passive.is_unset() {
            map.serialize_entry("passive", &self.passive)?;
        }
        if !self.priority.is_unset() {
            map.serialize_entry("priority", &self.priority)?;
        }
        if !self.timing.is_unset() {
            map.serialize_entry("timing", &self.timing)?;
        }
        if !self.vr_timing.is_unset() {
            map.serialize_entry("vr_timing", &self.vr_timing)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl OspfInterface {
    pub fn builder() -> OspfInterfaceBuilder {
        <OspfInterfaceBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct OspfInterfaceBuilder {
    authentication: Patch<String>,
    bfd: Patch<BfdProfile>,
    enable: Patch<bool>,
    link_type: Patch<OspfLinkType>,
    metric: Patch<i64>,
    mtu_ignore: Patch<bool>,
    name: Option<String>,
    passive: Patch<bool>,
    priority: Patch<i64>,
    timing: Patch<String>,
    vr_timing: Patch<OspfInterfaceVrTiming>,
    extensions: Extensions<JsonValue>,
}
impl OspfInterfaceBuilder {
    pub fn authentication(mut self, value: Patch<String>) -> Self {
        self.authentication = value;
        self
    }
    pub fn bfd(mut self, value: Patch<BfdProfile>) -> Self {
        self.bfd = value;
        self
    }
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn link_type(mut self, value: Patch<OspfLinkType>) -> Self {
        self.link_type = value;
        self
    }
    pub fn metric(mut self, value: Patch<i64>) -> Self {
        self.metric = value;
        self
    }
    pub fn mtu_ignore(mut self, value: Patch<bool>) -> Self {
        self.mtu_ignore = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn passive(mut self, value: Patch<bool>) -> Self {
        self.passive = value;
        self
    }
    pub fn priority(mut self, value: Patch<i64>) -> Self {
        self.priority = value;
        self
    }
    pub fn timing(mut self, value: Patch<String>) -> Self {
        self.timing = value;
        self
    }
    pub fn vr_timing(mut self, value: Patch<OspfInterfaceVrTiming>) -> Self {
        self.vr_timing = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<OspfInterface> {
        Ok(OspfInterface {
            authentication: self.authentication,
            bfd: self.bfd,
            enable: self.enable,
            link_type: self.link_type,
            metric: self.metric,
            mtu_ignore: self.mtu_ignore,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            passive: self.passive,
            priority: self.priority,
            timing: self.timing,
            vr_timing: self.vr_timing,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for OspfInterfaceBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfInterfaceBuilder([REDACTED])")
    }
}
impl fmt::Debug for OspfInterface {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfInterface([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.OspfInterfaceVrTiming`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OspfInterfaceVrTiming {
    #[serde(rename = "dead_counts", default)]
    pub dead_counts: Patch<i64>,
    #[serde(rename = "gr_delay", default)]
    pub gr_delay: Patch<i64>,
    #[serde(rename = "hello_interval", default)]
    pub hello_interval: Patch<i64>,
    #[serde(rename = "retransmit_interval", default)]
    pub retransmit_interval: Patch<i64>,
    #[serde(rename = "transit_delay", default)]
    pub transit_delay: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OspfInterfaceVrTiming {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "dead_counts",
            "gr_delay",
            "hello_interval",
            "retransmit_interval",
            "transit_delay",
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
        if !self.dead_counts.is_unset() {
            map.serialize_entry("dead_counts", &self.dead_counts)?;
        }
        if !self.gr_delay.is_unset() {
            map.serialize_entry("gr_delay", &self.gr_delay)?;
        }
        if !self.hello_interval.is_unset() {
            map.serialize_entry("hello_interval", &self.hello_interval)?;
        }
        if !self.retransmit_interval.is_unset() {
            map.serialize_entry("retransmit_interval", &self.retransmit_interval)?;
        }
        if !self.transit_delay.is_unset() {
            map.serialize_entry("transit_delay", &self.transit_delay)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl OspfInterfaceVrTiming {
    pub fn builder() -> OspfInterfaceVrTimingBuilder {
        <OspfInterfaceVrTimingBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct OspfInterfaceVrTimingBuilder {
    dead_counts: Patch<i64>,
    gr_delay: Patch<i64>,
    hello_interval: Patch<i64>,
    retransmit_interval: Patch<i64>,
    transit_delay: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl OspfInterfaceVrTimingBuilder {
    pub fn dead_counts(mut self, value: Patch<i64>) -> Self {
        self.dead_counts = value;
        self
    }
    pub fn gr_delay(mut self, value: Patch<i64>) -> Self {
        self.gr_delay = value;
        self
    }
    pub fn hello_interval(mut self, value: Patch<i64>) -> Self {
        self.hello_interval = value;
        self
    }
    pub fn retransmit_interval(mut self, value: Patch<i64>) -> Self {
        self.retransmit_interval = value;
        self
    }
    pub fn transit_delay(mut self, value: Patch<i64>) -> Self {
        self.transit_delay = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<OspfInterfaceVrTiming> {
        Ok(OspfInterfaceVrTiming {
            dead_counts: self.dead_counts,
            gr_delay: self.gr_delay,
            hello_interval: self.hello_interval,
            retransmit_interval: self.retransmit_interval,
            transit_delay: self.transit_delay,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for OspfInterfaceVrTimingBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfInterfaceVrTimingBuilder([REDACTED])")
    }
}
impl fmt::Debug for OspfInterfaceVrTiming {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfInterfaceVrTiming([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.OspfLinkType`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OspfLinkType {
    #[serde(rename = "broadcast", default)]
    pub broadcast: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "p2mp", default)]
    pub p2mp: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "p2p", default)]
    pub p2p: Patch<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OspfLinkType {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["broadcast", "p2mp", "p2p"];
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
        if !self.broadcast.is_unset() {
            map.serialize_entry("broadcast", &self.broadcast)?;
        }
        if !self.p2mp.is_unset() {
            map.serialize_entry("p2mp", &self.p2mp)?;
        }
        if !self.p2p.is_unset() {
            map.serialize_entry("p2p", &self.p2p)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl OspfLinkType {
    pub fn builder() -> OspfLinkTypeBuilder {
        <OspfLinkTypeBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct OspfLinkTypeBuilder {
    broadcast: Patch<TypedMap<JsonValue>>,
    p2mp: Patch<TypedMap<JsonValue>>,
    p2p: Patch<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl OspfLinkTypeBuilder {
    pub fn broadcast(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.broadcast = value;
        self
    }
    pub fn p2mp(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.p2mp = value;
        self
    }
    pub fn p2p(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.p2p = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<OspfLinkType> {
        Ok(OspfLinkType {
            broadcast: self.broadcast,
            p2mp: self.p2mp,
            p2p: self.p2p,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for OspfLinkTypeBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfLinkTypeBuilder([REDACTED])")
    }
}
impl fmt::Debug for OspfLinkType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfLinkType([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.OspfMd5Key`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OspfMd5Key {
    #[serde(rename = "key", default)]
    pub key: Patch<String>,
    #[serde(rename = "name")]
    pub name: i64,
    #[serde(rename = "preferred", default)]
    pub preferred: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OspfMd5Key {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["key", "name", "preferred"];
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
        if !self.key.is_unset() {
            map.serialize_entry("key", &self.key)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.preferred.is_unset() {
            map.serialize_entry("preferred", &self.preferred)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl OspfMd5Key {
    pub fn builder() -> OspfMd5KeyBuilder {
        <OspfMd5KeyBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct OspfMd5KeyBuilder {
    key: Patch<String>,
    name: Option<i64>,
    preferred: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl OspfMd5KeyBuilder {
    pub fn key(mut self, value: Patch<String>) -> Self {
        self.key = value;
        self
    }
    pub fn name(mut self, value: i64) -> Self {
        self.name = Some(value);
        self
    }
    pub fn preferred(mut self, value: Patch<bool>) -> Self {
        self.preferred = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<OspfMd5Key> {
        Ok(OspfMd5Key {
            key: self.key,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            preferred: self.preferred,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for OspfMd5KeyBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfMd5KeyBuilder([REDACTED])")
    }
}
impl fmt::Debug for OspfMd5Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfMd5Key([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.OspfNormalArea`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OspfNormalArea {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OspfNormalArea {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl OspfNormalArea {
    pub fn builder() -> OspfNormalAreaBuilder {
        <OspfNormalAreaBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct OspfNormalAreaBuilder {
    extensions: Extensions<JsonValue>,
}
impl OspfNormalAreaBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<OspfNormalArea> {
        Ok(OspfNormalArea {
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for OspfNormalAreaBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfNormalAreaBuilder([REDACTED])")
    }
}
impl fmt::Debug for OspfNormalArea {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfNormalArea([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.OspfNssaArea`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OspfNssaArea {
    #[serde(rename = "accept_summary", default)]
    pub accept_summary: Patch<bool>,
    #[serde(rename = "default_route", default)]
    pub default_route: Patch<OspfNssaDefaultRoute>,
    #[serde(rename = "nssa_ext_range", default)]
    pub nssa_ext_range: Patch<Vec<OspfNssaExtRange>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OspfNssaArea {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["accept_summary", "default_route", "nssa_ext_range"];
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
        if !self.accept_summary.is_unset() {
            map.serialize_entry("accept_summary", &self.accept_summary)?;
        }
        if !self.default_route.is_unset() {
            map.serialize_entry("default_route", &self.default_route)?;
        }
        if !self.nssa_ext_range.is_unset() {
            map.serialize_entry("nssa_ext_range", &self.nssa_ext_range)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl OspfNssaArea {
    pub fn builder() -> OspfNssaAreaBuilder {
        <OspfNssaAreaBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct OspfNssaAreaBuilder {
    accept_summary: Patch<bool>,
    default_route: Patch<OspfNssaDefaultRoute>,
    nssa_ext_range: Patch<Vec<OspfNssaExtRange>>,
    extensions: Extensions<JsonValue>,
}
impl OspfNssaAreaBuilder {
    pub fn accept_summary(mut self, value: Patch<bool>) -> Self {
        self.accept_summary = value;
        self
    }
    pub fn default_route(mut self, value: Patch<OspfNssaDefaultRoute>) -> Self {
        self.default_route = value;
        self
    }
    pub fn nssa_ext_range(mut self, value: Patch<Vec<OspfNssaExtRange>>) -> Self {
        self.nssa_ext_range = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<OspfNssaArea> {
        Ok(OspfNssaArea {
            accept_summary: self.accept_summary,
            default_route: self.default_route,
            nssa_ext_range: self.nssa_ext_range,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for OspfNssaAreaBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfNssaAreaBuilder([REDACTED])")
    }
}
impl fmt::Debug for OspfNssaArea {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfNssaArea([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.OspfNssaDefaultRoute`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OspfNssaDefaultRoute {
    #[serde(rename = "advertise", default)]
    pub advertise: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "disable", default)]
    pub disable: Patch<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OspfNssaDefaultRoute {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["advertise", "disable"];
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
        if !self.advertise.is_unset() {
            map.serialize_entry("advertise", &self.advertise)?;
        }
        if !self.disable.is_unset() {
            map.serialize_entry("disable", &self.disable)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl OspfNssaDefaultRoute {
    pub fn builder() -> OspfNssaDefaultRouteBuilder {
        <OspfNssaDefaultRouteBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct OspfNssaDefaultRouteBuilder {
    advertise: Patch<TypedMap<JsonValue>>,
    disable: Patch<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl OspfNssaDefaultRouteBuilder {
    pub fn advertise(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.advertise = value;
        self
    }
    pub fn disable(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.disable = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<OspfNssaDefaultRoute> {
        Ok(OspfNssaDefaultRoute {
            advertise: self.advertise,
            disable: self.disable,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for OspfNssaDefaultRouteBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfNssaDefaultRouteBuilder([REDACTED])")
    }
}
impl fmt::Debug for OspfNssaDefaultRoute {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfNssaDefaultRoute([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.OspfNssaExtRange`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OspfNssaExtRange {
    #[serde(rename = "advertise", default)]
    pub advertise: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "suppress", default)]
    pub suppress: Patch<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OspfNssaExtRange {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["advertise", "name", "suppress"];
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
        if !self.advertise.is_unset() {
            map.serialize_entry("advertise", &self.advertise)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.suppress.is_unset() {
            map.serialize_entry("suppress", &self.suppress)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl OspfNssaExtRange {
    pub fn builder() -> OspfNssaExtRangeBuilder {
        <OspfNssaExtRangeBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct OspfNssaExtRangeBuilder {
    advertise: Patch<TypedMap<JsonValue>>,
    name: Option<String>,
    suppress: Patch<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl OspfNssaExtRangeBuilder {
    pub fn advertise(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.advertise = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn suppress(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.suppress = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<OspfNssaExtRange> {
        Ok(OspfNssaExtRange {
            advertise: self.advertise,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            suppress: self.suppress,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for OspfNssaExtRangeBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfNssaExtRangeBuilder([REDACTED])")
    }
}
impl fmt::Debug for OspfNssaExtRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfNssaExtRange([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.OspfP2mpNeighbor`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OspfP2mpNeighbor {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "priority", default)]
    pub priority: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OspfP2mpNeighbor {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "priority"];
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
        map.serialize_entry("name", &self.name)?;
        if !self.priority.is_unset() {
            map.serialize_entry("priority", &self.priority)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl OspfP2mpNeighbor {
    pub fn builder() -> OspfP2mpNeighborBuilder {
        <OspfP2mpNeighborBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct OspfP2mpNeighborBuilder {
    name: Option<String>,
    priority: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl OspfP2mpNeighborBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn priority(mut self, value: Patch<i64>) -> Self {
        self.priority = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<OspfP2mpNeighbor> {
        Ok(OspfP2mpNeighbor {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            priority: self.priority,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for OspfP2mpNeighborBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfP2mpNeighborBuilder([REDACTED])")
    }
}
impl fmt::Debug for OspfP2mpNeighbor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfP2mpNeighbor([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.OspfStubArea`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OspfStubArea {
    #[serde(rename = "accept_summary", default)]
    pub accept_summary: Patch<bool>,
    #[serde(rename = "default_route", default)]
    pub default_route: Patch<OspfStubDefaultRoute>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OspfStubArea {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["accept_summary", "default_route"];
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
        if !self.accept_summary.is_unset() {
            map.serialize_entry("accept_summary", &self.accept_summary)?;
        }
        if !self.default_route.is_unset() {
            map.serialize_entry("default_route", &self.default_route)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl OspfStubArea {
    pub fn builder() -> OspfStubAreaBuilder {
        <OspfStubAreaBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct OspfStubAreaBuilder {
    accept_summary: Patch<bool>,
    default_route: Patch<OspfStubDefaultRoute>,
    extensions: Extensions<JsonValue>,
}
impl OspfStubAreaBuilder {
    pub fn accept_summary(mut self, value: Patch<bool>) -> Self {
        self.accept_summary = value;
        self
    }
    pub fn default_route(mut self, value: Patch<OspfStubDefaultRoute>) -> Self {
        self.default_route = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<OspfStubArea> {
        Ok(OspfStubArea {
            accept_summary: self.accept_summary,
            default_route: self.default_route,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for OspfStubAreaBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfStubAreaBuilder([REDACTED])")
    }
}
impl fmt::Debug for OspfStubArea {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfStubArea([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.OspfStubDefaultRoute`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OspfStubDefaultRoute {
    #[serde(rename = "advertise", default)]
    pub advertise: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "disable", default)]
    pub disable: Patch<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OspfStubDefaultRoute {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["advertise", "disable"];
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
        if !self.advertise.is_unset() {
            map.serialize_entry("advertise", &self.advertise)?;
        }
        if !self.disable.is_unset() {
            map.serialize_entry("disable", &self.disable)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl OspfStubDefaultRoute {
    pub fn builder() -> OspfStubDefaultRouteBuilder {
        <OspfStubDefaultRouteBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct OspfStubDefaultRouteBuilder {
    advertise: Patch<TypedMap<JsonValue>>,
    disable: Patch<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl OspfStubDefaultRouteBuilder {
    pub fn advertise(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.advertise = value;
        self
    }
    pub fn disable(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.disable = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<OspfStubDefaultRoute> {
        Ok(OspfStubDefaultRoute {
            advertise: self.advertise,
            disable: self.disable,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for OspfStubDefaultRouteBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfStubDefaultRouteBuilder([REDACTED])")
    }
}
impl fmt::Debug for OspfStubDefaultRoute {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfStubDefaultRoute([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.OspfVirtualLink`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OspfVirtualLink {
    #[serde(rename = "authentication", default)]
    pub authentication: Patch<String>,
    #[serde(rename = "bfd", default)]
    pub bfd: Patch<BfdProfile>,
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(rename = "instance_id", default)]
    pub instance_id: Patch<i64>,
    #[serde(rename = "interface_id", default)]
    pub interface_id: Patch<i64>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "neighbor_id", default)]
    pub neighbor_id: Patch<String>,
    #[serde(rename = "passive", default)]
    pub passive: Patch<bool>,
    #[serde(rename = "timing", default)]
    pub timing: Patch<String>,
    #[serde(rename = "transit_area_id", default)]
    pub transit_area_id: Patch<String>,
    #[serde(rename = "vr_timing", default)]
    pub vr_timing: Patch<OspfVirtualLinkVrTiming>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OspfVirtualLink {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "authentication",
            "bfd",
            "enable",
            "instance_id",
            "interface_id",
            "name",
            "neighbor_id",
            "passive",
            "timing",
            "transit_area_id",
            "vr_timing",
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
        if !self.authentication.is_unset() {
            map.serialize_entry("authentication", &self.authentication)?;
        }
        if !self.bfd.is_unset() {
            map.serialize_entry("bfd", &self.bfd)?;
        }
        if !self.enable.is_unset() {
            map.serialize_entry("enable", &self.enable)?;
        }
        if !self.instance_id.is_unset() {
            map.serialize_entry("instance_id", &self.instance_id)?;
        }
        if !self.interface_id.is_unset() {
            map.serialize_entry("interface_id", &self.interface_id)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.neighbor_id.is_unset() {
            map.serialize_entry("neighbor_id", &self.neighbor_id)?;
        }
        if !self.passive.is_unset() {
            map.serialize_entry("passive", &self.passive)?;
        }
        if !self.timing.is_unset() {
            map.serialize_entry("timing", &self.timing)?;
        }
        if !self.transit_area_id.is_unset() {
            map.serialize_entry("transit_area_id", &self.transit_area_id)?;
        }
        if !self.vr_timing.is_unset() {
            map.serialize_entry("vr_timing", &self.vr_timing)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl OspfVirtualLink {
    pub fn builder() -> OspfVirtualLinkBuilder {
        <OspfVirtualLinkBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct OspfVirtualLinkBuilder {
    authentication: Patch<String>,
    bfd: Patch<BfdProfile>,
    enable: Patch<bool>,
    instance_id: Patch<i64>,
    interface_id: Patch<i64>,
    name: Option<String>,
    neighbor_id: Patch<String>,
    passive: Patch<bool>,
    timing: Patch<String>,
    transit_area_id: Patch<String>,
    vr_timing: Patch<OspfVirtualLinkVrTiming>,
    extensions: Extensions<JsonValue>,
}
impl OspfVirtualLinkBuilder {
    pub fn authentication(mut self, value: Patch<String>) -> Self {
        self.authentication = value;
        self
    }
    pub fn bfd(mut self, value: Patch<BfdProfile>) -> Self {
        self.bfd = value;
        self
    }
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn instance_id(mut self, value: Patch<i64>) -> Self {
        self.instance_id = value;
        self
    }
    pub fn interface_id(mut self, value: Patch<i64>) -> Self {
        self.interface_id = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn neighbor_id(mut self, value: Patch<String>) -> Self {
        self.neighbor_id = value;
        self
    }
    pub fn passive(mut self, value: Patch<bool>) -> Self {
        self.passive = value;
        self
    }
    pub fn timing(mut self, value: Patch<String>) -> Self {
        self.timing = value;
        self
    }
    pub fn transit_area_id(mut self, value: Patch<String>) -> Self {
        self.transit_area_id = value;
        self
    }
    pub fn vr_timing(mut self, value: Patch<OspfVirtualLinkVrTiming>) -> Self {
        self.vr_timing = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<OspfVirtualLink> {
        Ok(OspfVirtualLink {
            authentication: self.authentication,
            bfd: self.bfd,
            enable: self.enable,
            instance_id: self.instance_id,
            interface_id: self.interface_id,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            neighbor_id: self.neighbor_id,
            passive: self.passive,
            timing: self.timing,
            transit_area_id: self.transit_area_id,
            vr_timing: self.vr_timing,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for OspfVirtualLinkBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfVirtualLinkBuilder([REDACTED])")
    }
}
impl fmt::Debug for OspfVirtualLink {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfVirtualLink([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.OspfVirtualLinkVrTiming`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OspfVirtualLinkVrTiming {
    #[serde(rename = "dead_counts", default)]
    pub dead_counts: Patch<i64>,
    #[serde(rename = "hello_interval", default)]
    pub hello_interval: Patch<i64>,
    #[serde(rename = "retransmit_interval", default)]
    pub retransmit_interval: Patch<i64>,
    #[serde(rename = "transit_delay", default)]
    pub transit_delay: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OspfVirtualLinkVrTiming {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "dead_counts",
            "hello_interval",
            "retransmit_interval",
            "transit_delay",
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
        if !self.dead_counts.is_unset() {
            map.serialize_entry("dead_counts", &self.dead_counts)?;
        }
        if !self.hello_interval.is_unset() {
            map.serialize_entry("hello_interval", &self.hello_interval)?;
        }
        if !self.retransmit_interval.is_unset() {
            map.serialize_entry("retransmit_interval", &self.retransmit_interval)?;
        }
        if !self.transit_delay.is_unset() {
            map.serialize_entry("transit_delay", &self.transit_delay)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl OspfVirtualLinkVrTiming {
    pub fn builder() -> OspfVirtualLinkVrTimingBuilder {
        <OspfVirtualLinkVrTimingBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct OspfVirtualLinkVrTimingBuilder {
    dead_counts: Patch<i64>,
    hello_interval: Patch<i64>,
    retransmit_interval: Patch<i64>,
    transit_delay: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl OspfVirtualLinkVrTimingBuilder {
    pub fn dead_counts(mut self, value: Patch<i64>) -> Self {
        self.dead_counts = value;
        self
    }
    pub fn hello_interval(mut self, value: Patch<i64>) -> Self {
        self.hello_interval = value;
        self
    }
    pub fn retransmit_interval(mut self, value: Patch<i64>) -> Self {
        self.retransmit_interval = value;
        self
    }
    pub fn transit_delay(mut self, value: Patch<i64>) -> Self {
        self.transit_delay = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<OspfVirtualLinkVrTiming> {
        Ok(OspfVirtualLinkVrTiming {
            dead_counts: self.dead_counts,
            hello_interval: self.hello_interval,
            retransmit_interval: self.retransmit_interval,
            transit_delay: self.transit_delay,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for OspfVirtualLinkVrTimingBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfVirtualLinkVrTimingBuilder([REDACTED])")
    }
}
impl fmt::Debug for OspfVirtualLinkVrTiming {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfVirtualLinkVrTiming([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.OspfVrTimers`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OspfVrTimers {
    #[serde(rename = "lsa_interval", default)]
    pub lsa_interval: Patch<i64>,
    #[serde(rename = "spf_calculation_delay", default)]
    pub spf_calculation_delay: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OspfVrTimers {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["lsa_interval", "spf_calculation_delay"];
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
        if !self.lsa_interval.is_unset() {
            map.serialize_entry("lsa_interval", &self.lsa_interval)?;
        }
        if !self.spf_calculation_delay.is_unset() {
            map.serialize_entry("spf_calculation_delay", &self.spf_calculation_delay)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl OspfVrTimers {
    pub fn builder() -> OspfVrTimersBuilder {
        <OspfVrTimersBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct OspfVrTimersBuilder {
    lsa_interval: Patch<i64>,
    spf_calculation_delay: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl OspfVrTimersBuilder {
    pub fn lsa_interval(mut self, value: Patch<i64>) -> Self {
        self.lsa_interval = value;
        self
    }
    pub fn spf_calculation_delay(mut self, value: Patch<i64>) -> Self {
        self.spf_calculation_delay = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<OspfVrTimers> {
        Ok(OspfVrTimers {
            lsa_interval: self.lsa_interval,
            spf_calculation_delay: self.spf_calculation_delay,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for OspfVrTimersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfVrTimersBuilder([REDACTED])")
    }
}
impl fmt::Debug for OspfVrTimers {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfVrTimers([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.PathMonitor`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PathMonitor {
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(rename = "failure_condition", default)]
    pub failure_condition: Patch<String>,
    #[serde(rename = "hold_time", default)]
    pub hold_time: Patch<i64>,
    #[serde(rename = "monitor_destinations", default)]
    pub monitor_destinations: Patch<Vec<MonitorDestination>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PathMonitor {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "enable",
            "failure_condition",
            "hold_time",
            "monitor_destinations",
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
        if !self.enable.is_unset() {
            map.serialize_entry("enable", &self.enable)?;
        }
        if !self.failure_condition.is_unset() {
            map.serialize_entry("failure_condition", &self.failure_condition)?;
        }
        if !self.hold_time.is_unset() {
            map.serialize_entry("hold_time", &self.hold_time)?;
        }
        if !self.monitor_destinations.is_unset() {
            map.serialize_entry("monitor_destinations", &self.monitor_destinations)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PathMonitor {
    pub fn builder() -> PathMonitorBuilder {
        <PathMonitorBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct PathMonitorBuilder {
    enable: Patch<bool>,
    failure_condition: Patch<String>,
    hold_time: Patch<i64>,
    monitor_destinations: Patch<Vec<MonitorDestination>>,
    extensions: Extensions<JsonValue>,
}
impl PathMonitorBuilder {
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn failure_condition(mut self, value: Patch<String>) -> Self {
        self.failure_condition = value;
        self
    }
    pub fn hold_time(mut self, value: Patch<i64>) -> Self {
        self.hold_time = value;
        self
    }
    pub fn monitor_destinations(mut self, value: Patch<Vec<MonitorDestination>>) -> Self {
        self.monitor_destinations = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PathMonitor> {
        Ok(PathMonitor {
            enable: self.enable,
            failure_condition: self.failure_condition,
            hold_time: self.hold_time,
            monitor_destinations: self.monitor_destinations,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for PathMonitorBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PathMonitorBuilder([REDACTED])")
    }
}
impl fmt::Debug for PathMonitor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PathMonitor([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.RibFilter`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RibFilter {
    #[serde(rename = "ipv4", default)]
    pub ipv4: Patch<RibFilterIpv4>,
    #[serde(rename = "ipv6", default)]
    pub ipv6: Patch<RibFilterIpv6>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RibFilter {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ipv4", "ipv6"];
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
        if !self.ipv6.is_unset() {
            map.serialize_entry("ipv6", &self.ipv6)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RibFilter {
    pub fn builder() -> RibFilterBuilder {
        <RibFilterBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RibFilterBuilder {
    ipv4: Patch<RibFilterIpv4>,
    ipv6: Patch<RibFilterIpv6>,
    extensions: Extensions<JsonValue>,
}
impl RibFilterBuilder {
    pub fn ipv4(mut self, value: Patch<RibFilterIpv4>) -> Self {
        self.ipv4 = value;
        self
    }
    pub fn ipv6(mut self, value: Patch<RibFilterIpv6>) -> Self {
        self.ipv6 = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RibFilter> {
        Ok(RibFilter {
            ipv4: self.ipv4,
            ipv6: self.ipv6,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RibFilterBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RibFilterBuilder([REDACTED])")
    }
}
impl fmt::Debug for RibFilter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RibFilter([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.RibFilterIpv4`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RibFilterIpv4 {
    #[serde(rename = "bgp", default)]
    pub bgp: Patch<RibFilterProtocol>,
    #[serde(rename = "ospf", default)]
    pub ospf: Patch<RibFilterProtocol>,
    #[serde(rename = "rip", default)]
    pub rip: Patch<RibFilterProtocol>,
    #[serde(rename = "static", default)]
    pub r#static: Patch<RibFilterProtocol>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RibFilterIpv4 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["bgp", "ospf", "rip", "static"];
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
        if !self.rip.is_unset() {
            map.serialize_entry("rip", &self.rip)?;
        }
        if !self.r#static.is_unset() {
            map.serialize_entry("static", &self.r#static)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RibFilterIpv4 {
    pub fn builder() -> RibFilterIpv4Builder {
        <RibFilterIpv4Builder as Default>::default()
    }
}
#[derive(Default)]
pub struct RibFilterIpv4Builder {
    bgp: Patch<RibFilterProtocol>,
    ospf: Patch<RibFilterProtocol>,
    rip: Patch<RibFilterProtocol>,
    r#static: Patch<RibFilterProtocol>,
    extensions: Extensions<JsonValue>,
}
impl RibFilterIpv4Builder {
    pub fn bgp(mut self, value: Patch<RibFilterProtocol>) -> Self {
        self.bgp = value;
        self
    }
    pub fn ospf(mut self, value: Patch<RibFilterProtocol>) -> Self {
        self.ospf = value;
        self
    }
    pub fn rip(mut self, value: Patch<RibFilterProtocol>) -> Self {
        self.rip = value;
        self
    }
    pub fn r#static(mut self, value: Patch<RibFilterProtocol>) -> Self {
        self.r#static = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RibFilterIpv4> {
        Ok(RibFilterIpv4 {
            bgp: self.bgp,
            ospf: self.ospf,
            rip: self.rip,
            r#static: self.r#static,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RibFilterIpv4Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RibFilterIpv4Builder([REDACTED])")
    }
}
impl fmt::Debug for RibFilterIpv4 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RibFilterIpv4([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.RibFilterIpv6`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RibFilterIpv6 {
    #[serde(rename = "bgp", default)]
    pub bgp: Patch<RibFilterProtocol>,
    #[serde(rename = "ospfv3", default)]
    pub ospfv3: Patch<RibFilterProtocol>,
    #[serde(rename = "static", default)]
    pub r#static: Patch<RibFilterProtocol>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RibFilterIpv6 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["bgp", "ospfv3", "static"];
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
        if !self.ospfv3.is_unset() {
            map.serialize_entry("ospfv3", &self.ospfv3)?;
        }
        if !self.r#static.is_unset() {
            map.serialize_entry("static", &self.r#static)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RibFilterIpv6 {
    pub fn builder() -> RibFilterIpv6Builder {
        <RibFilterIpv6Builder as Default>::default()
    }
}
#[derive(Default)]
pub struct RibFilterIpv6Builder {
    bgp: Patch<RibFilterProtocol>,
    ospfv3: Patch<RibFilterProtocol>,
    r#static: Patch<RibFilterProtocol>,
    extensions: Extensions<JsonValue>,
}
impl RibFilterIpv6Builder {
    pub fn bgp(mut self, value: Patch<RibFilterProtocol>) -> Self {
        self.bgp = value;
        self
    }
    pub fn ospfv3(mut self, value: Patch<RibFilterProtocol>) -> Self {
        self.ospfv3 = value;
        self
    }
    pub fn r#static(mut self, value: Patch<RibFilterProtocol>) -> Self {
        self.r#static = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RibFilterIpv6> {
        Ok(RibFilterIpv6 {
            bgp: self.bgp,
            ospfv3: self.ospfv3,
            r#static: self.r#static,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RibFilterIpv6Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RibFilterIpv6Builder([REDACTED])")
    }
}
impl fmt::Debug for RibFilterIpv6 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RibFilterIpv6([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.RibFilterProtocol`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RibFilterProtocol {
    #[serde(rename = "route_map", default)]
    pub route_map: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RibFilterProtocol {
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
impl RibFilterProtocol {
    pub fn builder() -> RibFilterProtocolBuilder {
        <RibFilterProtocolBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RibFilterProtocolBuilder {
    route_map: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl RibFilterProtocolBuilder {
    pub fn route_map(mut self, value: Patch<String>) -> Self {
        self.route_map = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RibFilterProtocol> {
        Ok(RibFilterProtocol {
            route_map: self.route_map,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RibFilterProtocolBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RibFilterProtocolBuilder([REDACTED])")
    }
}
impl fmt::Debug for RibFilterProtocol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RibFilterProtocol([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.RipConfig`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RipConfig {
    #[serde(rename = "auth_profile", default)]
    pub auth_profile: Patch<String>,
    #[serde(rename = "default_information_originate", default)]
    pub default_information_originate: Patch<bool>,
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(rename = "global_bfd", default)]
    pub global_bfd: Patch<BfdProfile>,
    #[serde(rename = "global_inbound_distribute_list", default)]
    pub global_inbound_distribute_list: Patch<RipDistributeList>,
    #[serde(rename = "global_outbound_distribute_list", default)]
    pub global_outbound_distribute_list: Patch<RipDistributeList>,
    #[serde(rename = "global_timer", default)]
    pub global_timer: Patch<String>,
    #[serde(rename = "interface", default)]
    pub interface: Patch<Vec<RipInterface>>,
    #[serde(rename = "redistribution_profile", default)]
    pub redistribution_profile: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RipConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "auth_profile",
            "default_information_originate",
            "enable",
            "global_bfd",
            "global_inbound_distribute_list",
            "global_outbound_distribute_list",
            "global_timer",
            "interface",
            "redistribution_profile",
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
        if !self.auth_profile.is_unset() {
            map.serialize_entry("auth_profile", &self.auth_profile)?;
        }
        if !self.default_information_originate.is_unset() {
            map.serialize_entry(
                "default_information_originate",
                &self.default_information_originate,
            )?;
        }
        if !self.enable.is_unset() {
            map.serialize_entry("enable", &self.enable)?;
        }
        if !self.global_bfd.is_unset() {
            map.serialize_entry("global_bfd", &self.global_bfd)?;
        }
        if !self.global_inbound_distribute_list.is_unset() {
            map.serialize_entry(
                "global_inbound_distribute_list",
                &self.global_inbound_distribute_list,
            )?;
        }
        if !self.global_outbound_distribute_list.is_unset() {
            map.serialize_entry(
                "global_outbound_distribute_list",
                &self.global_outbound_distribute_list,
            )?;
        }
        if !self.global_timer.is_unset() {
            map.serialize_entry("global_timer", &self.global_timer)?;
        }
        if !self.interface.is_unset() {
            map.serialize_entry("interface", &self.interface)?;
        }
        if !self.redistribution_profile.is_unset() {
            map.serialize_entry("redistribution_profile", &self.redistribution_profile)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RipConfig {
    pub fn builder() -> RipConfigBuilder {
        <RipConfigBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RipConfigBuilder {
    auth_profile: Patch<String>,
    default_information_originate: Patch<bool>,
    enable: Patch<bool>,
    global_bfd: Patch<BfdProfile>,
    global_inbound_distribute_list: Patch<RipDistributeList>,
    global_outbound_distribute_list: Patch<RipDistributeList>,
    global_timer: Patch<String>,
    interface: Patch<Vec<RipInterface>>,
    redistribution_profile: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl RipConfigBuilder {
    pub fn auth_profile(mut self, value: Patch<String>) -> Self {
        self.auth_profile = value;
        self
    }
    pub fn default_information_originate(mut self, value: Patch<bool>) -> Self {
        self.default_information_originate = value;
        self
    }
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn global_bfd(mut self, value: Patch<BfdProfile>) -> Self {
        self.global_bfd = value;
        self
    }
    pub fn global_inbound_distribute_list(mut self, value: Patch<RipDistributeList>) -> Self {
        self.global_inbound_distribute_list = value;
        self
    }
    pub fn global_outbound_distribute_list(mut self, value: Patch<RipDistributeList>) -> Self {
        self.global_outbound_distribute_list = value;
        self
    }
    pub fn global_timer(mut self, value: Patch<String>) -> Self {
        self.global_timer = value;
        self
    }
    pub fn interface(mut self, value: Patch<Vec<RipInterface>>) -> Self {
        self.interface = value;
        self
    }
    pub fn redistribution_profile(mut self, value: Patch<String>) -> Self {
        self.redistribution_profile = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RipConfig> {
        Ok(RipConfig {
            auth_profile: self.auth_profile,
            default_information_originate: self.default_information_originate,
            enable: self.enable,
            global_bfd: self.global_bfd,
            global_inbound_distribute_list: self.global_inbound_distribute_list,
            global_outbound_distribute_list: self.global_outbound_distribute_list,
            global_timer: self.global_timer,
            interface: self.interface,
            redistribution_profile: self.redistribution_profile,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RipConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RipConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for RipConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RipConfig([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.RipDistributeList`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RipDistributeList {
    #[serde(rename = "access_list", default)]
    pub access_list: Patch<String>,
    #[serde(rename = "metric", default)]
    pub metric: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RipDistributeList {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["access_list", "metric"];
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
        if !self.metric.is_unset() {
            map.serialize_entry("metric", &self.metric)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RipDistributeList {
    pub fn builder() -> RipDistributeListBuilder {
        <RipDistributeListBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RipDistributeListBuilder {
    access_list: Patch<String>,
    metric: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl RipDistributeListBuilder {
    pub fn access_list(mut self, value: Patch<String>) -> Self {
        self.access_list = value;
        self
    }
    pub fn metric(mut self, value: Patch<i64>) -> Self {
        self.metric = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RipDistributeList> {
        Ok(RipDistributeList {
            access_list: self.access_list,
            metric: self.metric,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RipDistributeListBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RipDistributeListBuilder([REDACTED])")
    }
}
impl fmt::Debug for RipDistributeList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RipDistributeList([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.RipInterface`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RipInterface {
    #[serde(rename = "authentication", default)]
    pub authentication: Patch<String>,
    #[serde(rename = "bfd", default)]
    pub bfd: Patch<BfdProfile>,
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(rename = "interface_inbound_distribute_list", default)]
    pub interface_inbound_distribute_list: Patch<RipDistributeList>,
    #[serde(rename = "interface_outbound_distribute_list", default)]
    pub interface_outbound_distribute_list: Patch<RipDistributeList>,
    #[serde(rename = "mode", default)]
    pub mode: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "split_horizon", default)]
    pub split_horizon: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RipInterface {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "authentication",
            "bfd",
            "enable",
            "interface_inbound_distribute_list",
            "interface_outbound_distribute_list",
            "mode",
            "name",
            "split_horizon",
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
        if !self.authentication.is_unset() {
            map.serialize_entry("authentication", &self.authentication)?;
        }
        if !self.bfd.is_unset() {
            map.serialize_entry("bfd", &self.bfd)?;
        }
        if !self.enable.is_unset() {
            map.serialize_entry("enable", &self.enable)?;
        }
        if !self.interface_inbound_distribute_list.is_unset() {
            map.serialize_entry(
                "interface_inbound_distribute_list",
                &self.interface_inbound_distribute_list,
            )?;
        }
        if !self.interface_outbound_distribute_list.is_unset() {
            map.serialize_entry(
                "interface_outbound_distribute_list",
                &self.interface_outbound_distribute_list,
            )?;
        }
        if !self.mode.is_unset() {
            map.serialize_entry("mode", &self.mode)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.split_horizon.is_unset() {
            map.serialize_entry("split_horizon", &self.split_horizon)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RipInterface {
    pub fn builder() -> RipInterfaceBuilder {
        <RipInterfaceBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RipInterfaceBuilder {
    authentication: Patch<String>,
    bfd: Patch<BfdProfile>,
    enable: Patch<bool>,
    interface_inbound_distribute_list: Patch<RipDistributeList>,
    interface_outbound_distribute_list: Patch<RipDistributeList>,
    mode: Patch<String>,
    name: Option<String>,
    split_horizon: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl RipInterfaceBuilder {
    pub fn authentication(mut self, value: Patch<String>) -> Self {
        self.authentication = value;
        self
    }
    pub fn bfd(mut self, value: Patch<BfdProfile>) -> Self {
        self.bfd = value;
        self
    }
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn interface_inbound_distribute_list(mut self, value: Patch<RipDistributeList>) -> Self {
        self.interface_inbound_distribute_list = value;
        self
    }
    pub fn interface_outbound_distribute_list(mut self, value: Patch<RipDistributeList>) -> Self {
        self.interface_outbound_distribute_list = value;
        self
    }
    pub fn mode(mut self, value: Patch<String>) -> Self {
        self.mode = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn split_horizon(mut self, value: Patch<String>) -> Self {
        self.split_horizon = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RipInterface> {
        Ok(RipInterface {
            authentication: self.authentication,
            bfd: self.bfd,
            enable: self.enable,
            interface_inbound_distribute_list: self.interface_inbound_distribute_list,
            interface_outbound_distribute_list: self.interface_outbound_distribute_list,
            mode: self.mode,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            split_horizon: self.split_horizon,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RipInterfaceBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RipInterfaceBuilder([REDACTED])")
    }
}
impl fmt::Debug for RipInterface {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RipInterface([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.RoutingTable`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RoutingTable {
    #[serde(rename = "ip", default)]
    pub ip: Patch<RoutingTableIp>,
    #[serde(rename = "ipv6", default)]
    pub ipv6: Patch<RoutingTableIpv6>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RoutingTable {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ip", "ipv6"];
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
        if !self.ip.is_unset() {
            map.serialize_entry("ip", &self.ip)?;
        }
        if !self.ipv6.is_unset() {
            map.serialize_entry("ipv6", &self.ipv6)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RoutingTable {
    pub fn builder() -> RoutingTableBuilder {
        <RoutingTableBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RoutingTableBuilder {
    ip: Patch<RoutingTableIp>,
    ipv6: Patch<RoutingTableIpv6>,
    extensions: Extensions<JsonValue>,
}
impl RoutingTableBuilder {
    pub fn ip(mut self, value: Patch<RoutingTableIp>) -> Self {
        self.ip = value;
        self
    }
    pub fn ipv6(mut self, value: Patch<RoutingTableIpv6>) -> Self {
        self.ipv6 = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RoutingTable> {
        Ok(RoutingTable {
            ip: self.ip,
            ipv6: self.ipv6,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RoutingTableBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RoutingTableBuilder([REDACTED])")
    }
}
impl fmt::Debug for RoutingTable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RoutingTable([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.RoutingTableIp`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RoutingTableIp {
    #[serde(rename = "static_route", default)]
    pub static_route: Patch<Vec<IPv4StaticRoute>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RoutingTableIp {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["static_route"];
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
        if !self.static_route.is_unset() {
            map.serialize_entry("static_route", &self.static_route)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RoutingTableIp {
    pub fn builder() -> RoutingTableIpBuilder {
        <RoutingTableIpBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RoutingTableIpBuilder {
    static_route: Patch<Vec<IPv4StaticRoute>>,
    extensions: Extensions<JsonValue>,
}
impl RoutingTableIpBuilder {
    pub fn static_route(mut self, value: Patch<Vec<IPv4StaticRoute>>) -> Self {
        self.static_route = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RoutingTableIp> {
        Ok(RoutingTableIp {
            static_route: self.static_route,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RoutingTableIpBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RoutingTableIpBuilder([REDACTED])")
    }
}
impl fmt::Debug for RoutingTableIp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RoutingTableIp([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.RoutingTableIpv6`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RoutingTableIpv6 {
    #[serde(rename = "static_route", default)]
    pub static_route: Patch<Vec<IPv6StaticRoute>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RoutingTableIpv6 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["static_route"];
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
        if !self.static_route.is_unset() {
            map.serialize_entry("static_route", &self.static_route)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RoutingTableIpv6 {
    pub fn builder() -> RoutingTableIpv6Builder {
        <RoutingTableIpv6Builder as Default>::default()
    }
}
#[derive(Default)]
pub struct RoutingTableIpv6Builder {
    static_route: Patch<Vec<IPv6StaticRoute>>,
    extensions: Extensions<JsonValue>,
}
impl RoutingTableIpv6Builder {
    pub fn static_route(mut self, value: Patch<Vec<IPv6StaticRoute>>) -> Self {
        self.static_route = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RoutingTableIpv6> {
        Ok(RoutingTableIpv6 {
            static_route: self.static_route,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RoutingTableIpv6Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RoutingTableIpv6Builder([REDACTED])")
    }
}
impl fmt::Debug for RoutingTableIpv6 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RoutingTableIpv6([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.VrAdminDists`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct VrAdminDists {
    #[serde(rename = "ebgp", default)]
    pub ebgp: Patch<i64>,
    #[serde(rename = "ibgp", default)]
    pub ibgp: Patch<i64>,
    #[serde(rename = "ospf_ext", default)]
    pub ospf_ext: Patch<i64>,
    #[serde(rename = "ospf_int", default)]
    pub ospf_int: Patch<i64>,
    #[serde(rename = "ospfv3_ext", default)]
    pub ospfv3_ext: Patch<i64>,
    #[serde(rename = "ospfv3_int", default)]
    pub ospfv3_int: Patch<i64>,
    #[serde(rename = "rip", default)]
    pub rip: Patch<i64>,
    #[serde(rename = "static", default)]
    pub r#static: Patch<i64>,
    #[serde(rename = "static_ipv6", default)]
    pub static_ipv6: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for VrAdminDists {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "ebgp",
            "ibgp",
            "ospf_ext",
            "ospf_int",
            "ospfv3_ext",
            "ospfv3_int",
            "rip",
            "static",
            "static_ipv6",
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
        if !self.ebgp.is_unset() {
            map.serialize_entry("ebgp", &self.ebgp)?;
        }
        if !self.ibgp.is_unset() {
            map.serialize_entry("ibgp", &self.ibgp)?;
        }
        if !self.ospf_ext.is_unset() {
            map.serialize_entry("ospf_ext", &self.ospf_ext)?;
        }
        if !self.ospf_int.is_unset() {
            map.serialize_entry("ospf_int", &self.ospf_int)?;
        }
        if !self.ospfv3_ext.is_unset() {
            map.serialize_entry("ospfv3_ext", &self.ospfv3_ext)?;
        }
        if !self.ospfv3_int.is_unset() {
            map.serialize_entry("ospfv3_int", &self.ospfv3_int)?;
        }
        if !self.rip.is_unset() {
            map.serialize_entry("rip", &self.rip)?;
        }
        if !self.r#static.is_unset() {
            map.serialize_entry("static", &self.r#static)?;
        }
        if !self.static_ipv6.is_unset() {
            map.serialize_entry("static_ipv6", &self.static_ipv6)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl VrAdminDists {
    pub fn builder() -> VrAdminDistsBuilder {
        <VrAdminDistsBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct VrAdminDistsBuilder {
    ebgp: Patch<i64>,
    ibgp: Patch<i64>,
    ospf_ext: Patch<i64>,
    ospf_int: Patch<i64>,
    ospfv3_ext: Patch<i64>,
    ospfv3_int: Patch<i64>,
    rip: Patch<i64>,
    r#static: Patch<i64>,
    static_ipv6: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl VrAdminDistsBuilder {
    pub fn ebgp(mut self, value: Patch<i64>) -> Self {
        self.ebgp = value;
        self
    }
    pub fn ibgp(mut self, value: Patch<i64>) -> Self {
        self.ibgp = value;
        self
    }
    pub fn ospf_ext(mut self, value: Patch<i64>) -> Self {
        self.ospf_ext = value;
        self
    }
    pub fn ospf_int(mut self, value: Patch<i64>) -> Self {
        self.ospf_int = value;
        self
    }
    pub fn ospfv3_ext(mut self, value: Patch<i64>) -> Self {
        self.ospfv3_ext = value;
        self
    }
    pub fn ospfv3_int(mut self, value: Patch<i64>) -> Self {
        self.ospfv3_int = value;
        self
    }
    pub fn rip(mut self, value: Patch<i64>) -> Self {
        self.rip = value;
        self
    }
    pub fn r#static(mut self, value: Patch<i64>) -> Self {
        self.r#static = value;
        self
    }
    pub fn static_ipv6(mut self, value: Patch<i64>) -> Self {
        self.static_ipv6 = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<VrAdminDists> {
        Ok(VrAdminDists {
            ebgp: self.ebgp,
            ibgp: self.ibgp,
            ospf_ext: self.ospf_ext,
            ospf_int: self.ospf_int,
            ospfv3_ext: self.ospfv3_ext,
            ospfv3_int: self.ospfv3_int,
            rip: self.rip,
            r#static: self.r#static,
            static_ipv6: self.static_ipv6,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for VrAdminDistsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("VrAdminDistsBuilder([REDACTED])")
    }
}
impl fmt::Debug for VrAdminDists {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("VrAdminDists([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.logical_router.VrfConfig`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct VrfConfig {
    #[serde(rename = "admin_dists", default)]
    pub admin_dists: Patch<AdminDists>,
    #[serde(rename = "bgp", default)]
    pub bgp: Patch<BgpConfig>,
    #[serde(rename = "ecmp", default)]
    pub ecmp: Patch<EcmpConfig>,
    #[serde(rename = "global_vrid", default)]
    pub global_vrid: Patch<i64>,
    #[serde(rename = "interface", default)]
    pub interface: Patch<Vec<String>>,
    #[serde(rename = "multicast", default)]
    pub multicast: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "ospf", default)]
    pub ospf: Patch<OspfConfig>,
    #[serde(rename = "ospfv3", default)]
    pub ospfv3: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "rib_filter", default)]
    pub rib_filter: Patch<RibFilter>,
    #[serde(rename = "rip", default)]
    pub rip: Patch<RipConfig>,
    #[serde(rename = "routing_table", default)]
    pub routing_table: Patch<RoutingTable>,
    #[serde(rename = "sdwan_type", default)]
    pub sdwan_type: Patch<String>,
    #[serde(rename = "vr_admin_dists", default)]
    pub vr_admin_dists: Patch<VrAdminDists>,
    #[serde(rename = "zone_name", default)]
    pub zone_name: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for VrfConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "admin_dists",
            "bgp",
            "ecmp",
            "global_vrid",
            "interface",
            "multicast",
            "name",
            "ospf",
            "ospfv3",
            "rib_filter",
            "rip",
            "routing_table",
            "sdwan_type",
            "vr_admin_dists",
            "zone_name",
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
        if !self.admin_dists.is_unset() {
            map.serialize_entry("admin_dists", &self.admin_dists)?;
        }
        if !self.bgp.is_unset() {
            map.serialize_entry("bgp", &self.bgp)?;
        }
        if !self.ecmp.is_unset() {
            map.serialize_entry("ecmp", &self.ecmp)?;
        }
        if !self.global_vrid.is_unset() {
            map.serialize_entry("global_vrid", &self.global_vrid)?;
        }
        if !self.interface.is_unset() {
            map.serialize_entry("interface", &self.interface)?;
        }
        if !self.multicast.is_unset() {
            map.serialize_entry("multicast", &self.multicast)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.ospf.is_unset() {
            map.serialize_entry("ospf", &self.ospf)?;
        }
        if !self.ospfv3.is_unset() {
            map.serialize_entry("ospfv3", &self.ospfv3)?;
        }
        if !self.rib_filter.is_unset() {
            map.serialize_entry("rib_filter", &self.rib_filter)?;
        }
        if !self.rip.is_unset() {
            map.serialize_entry("rip", &self.rip)?;
        }
        if !self.routing_table.is_unset() {
            map.serialize_entry("routing_table", &self.routing_table)?;
        }
        if !self.sdwan_type.is_unset() {
            map.serialize_entry("sdwan_type", &self.sdwan_type)?;
        }
        if !self.vr_admin_dists.is_unset() {
            map.serialize_entry("vr_admin_dists", &self.vr_admin_dists)?;
        }
        if !self.zone_name.is_unset() {
            map.serialize_entry("zone_name", &self.zone_name)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl VrfConfig {
    pub fn builder() -> VrfConfigBuilder {
        <VrfConfigBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct VrfConfigBuilder {
    admin_dists: Patch<AdminDists>,
    bgp: Patch<BgpConfig>,
    ecmp: Patch<EcmpConfig>,
    global_vrid: Patch<i64>,
    interface: Patch<Vec<String>>,
    multicast: Patch<TypedMap<JsonValue>>,
    name: Option<String>,
    ospf: Patch<OspfConfig>,
    ospfv3: Patch<TypedMap<JsonValue>>,
    rib_filter: Patch<RibFilter>,
    rip: Patch<RipConfig>,
    routing_table: Patch<RoutingTable>,
    sdwan_type: Patch<String>,
    vr_admin_dists: Patch<VrAdminDists>,
    zone_name: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl VrfConfigBuilder {
    pub fn admin_dists(mut self, value: Patch<AdminDists>) -> Self {
        self.admin_dists = value;
        self
    }
    pub fn bgp(mut self, value: Patch<BgpConfig>) -> Self {
        self.bgp = value;
        self
    }
    pub fn ecmp(mut self, value: Patch<EcmpConfig>) -> Self {
        self.ecmp = value;
        self
    }
    pub fn global_vrid(mut self, value: Patch<i64>) -> Self {
        self.global_vrid = value;
        self
    }
    pub fn interface(mut self, value: Patch<Vec<String>>) -> Self {
        self.interface = value;
        self
    }
    pub fn multicast(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.multicast = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn ospf(mut self, value: Patch<OspfConfig>) -> Self {
        self.ospf = value;
        self
    }
    pub fn ospfv3(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.ospfv3 = value;
        self
    }
    pub fn rib_filter(mut self, value: Patch<RibFilter>) -> Self {
        self.rib_filter = value;
        self
    }
    pub fn rip(mut self, value: Patch<RipConfig>) -> Self {
        self.rip = value;
        self
    }
    pub fn routing_table(mut self, value: Patch<RoutingTable>) -> Self {
        self.routing_table = value;
        self
    }
    pub fn sdwan_type(mut self, value: Patch<String>) -> Self {
        self.sdwan_type = value;
        self
    }
    pub fn vr_admin_dists(mut self, value: Patch<VrAdminDists>) -> Self {
        self.vr_admin_dists = value;
        self
    }
    pub fn zone_name(mut self, value: Patch<String>) -> Self {
        self.zone_name = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<VrfConfig> {
        Ok(VrfConfig {
            admin_dists: self.admin_dists,
            bgp: self.bgp,
            ecmp: self.ecmp,
            global_vrid: self.global_vrid,
            interface: self.interface,
            multicast: self.multicast,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ospf: self.ospf,
            ospfv3: self.ospfv3,
            rib_filter: self.rib_filter,
            rip: self.rip,
            routing_table: self.routing_table,
            sdwan_type: self.sdwan_type,
            vr_admin_dists: self.vr_admin_dists,
            zone_name: self.zone_name,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for VrfConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("VrfConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for VrfConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("VrfConfig([REDACTED])")
    }
}
