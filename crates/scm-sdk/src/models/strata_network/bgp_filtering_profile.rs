//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.network.bgp_filtering_profile`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_filtering_profile.BgpConditionalAdvertisement`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpConditionalAdvertisement {
    #[serde(rename = "exist", default)]
    pub exist: Patch<BgpConditionalAdvertisementCondition>,
    #[serde(rename = "non_exist", default)]
    pub non_exist: Patch<BgpConditionalAdvertisementCondition>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpConditionalAdvertisement {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["exist", "non_exist"];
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
        if !self.exist.is_unset() {
            map.serialize_entry("exist", &self.exist)?;
        }
        if !self.non_exist.is_unset() {
            map.serialize_entry("non_exist", &self.non_exist)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpConditionalAdvertisement {
    pub fn builder() -> BgpConditionalAdvertisementBuilder {
        <BgpConditionalAdvertisementBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpConditionalAdvertisementBuilder {
    exist: Patch<BgpConditionalAdvertisementCondition>,
    non_exist: Patch<BgpConditionalAdvertisementCondition>,
    extensions: Extensions<JsonValue>,
}
impl BgpConditionalAdvertisementBuilder {
    pub fn exist(mut self, value: Patch<BgpConditionalAdvertisementCondition>) -> Self {
        self.exist = value;
        self
    }
    pub fn non_exist(mut self, value: Patch<BgpConditionalAdvertisementCondition>) -> Self {
        self.non_exist = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpConditionalAdvertisement> {
        Ok(BgpConditionalAdvertisement {
            exist: self.exist,
            non_exist: self.non_exist,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpConditionalAdvertisementBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpConditionalAdvertisementBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpConditionalAdvertisement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpConditionalAdvertisement([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_filtering_profile.BgpConditionalAdvertisementCondition`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpConditionalAdvertisementCondition {
    #[serde(rename = "advertise_map", default)]
    pub advertise_map: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpConditionalAdvertisementCondition {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["advertise_map"];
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
        if !self.advertise_map.is_unset() {
            map.serialize_entry("advertise_map", &self.advertise_map)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpConditionalAdvertisementCondition {
    pub fn builder() -> BgpConditionalAdvertisementConditionBuilder {
        <BgpConditionalAdvertisementConditionBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpConditionalAdvertisementConditionBuilder {
    advertise_map: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpConditionalAdvertisementConditionBuilder {
    pub fn advertise_map(mut self, value: Patch<String>) -> Self {
        self.advertise_map = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpConditionalAdvertisementCondition> {
        Ok(BgpConditionalAdvertisementCondition {
            advertise_map: self.advertise_map,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpConditionalAdvertisementConditionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpConditionalAdvertisementConditionBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpConditionalAdvertisementCondition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpConditionalAdvertisementCondition([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_filtering_profile.BgpFilter`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpFilter {
    #[serde(rename = "conditional_advertisement", default)]
    pub conditional_advertisement: Patch<BgpConditionalAdvertisement>,
    #[serde(rename = "filter_list", default)]
    pub filter_list: Patch<BgpFilterList>,
    #[serde(rename = "inbound_network_filters", default)]
    pub inbound_network_filters: Patch<BgpNetworkFilters>,
    #[serde(rename = "outbound_network_filters", default)]
    pub outbound_network_filters: Patch<BgpNetworkFilters>,
    #[serde(rename = "route_maps", default)]
    pub route_maps: Patch<BgpRouteMaps>,
    #[serde(rename = "unsuppress_map", default)]
    pub unsuppress_map: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpFilter {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "conditional_advertisement",
            "filter_list",
            "inbound_network_filters",
            "outbound_network_filters",
            "route_maps",
            "unsuppress_map",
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
        if !self.conditional_advertisement.is_unset() {
            map.serialize_entry("conditional_advertisement", &self.conditional_advertisement)?;
        }
        if !self.filter_list.is_unset() {
            map.serialize_entry("filter_list", &self.filter_list)?;
        }
        if !self.inbound_network_filters.is_unset() {
            map.serialize_entry("inbound_network_filters", &self.inbound_network_filters)?;
        }
        if !self.outbound_network_filters.is_unset() {
            map.serialize_entry("outbound_network_filters", &self.outbound_network_filters)?;
        }
        if !self.route_maps.is_unset() {
            map.serialize_entry("route_maps", &self.route_maps)?;
        }
        if !self.unsuppress_map.is_unset() {
            map.serialize_entry("unsuppress_map", &self.unsuppress_map)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpFilter {
    pub fn builder() -> BgpFilterBuilder {
        <BgpFilterBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpFilterBuilder {
    conditional_advertisement: Patch<BgpConditionalAdvertisement>,
    filter_list: Patch<BgpFilterList>,
    inbound_network_filters: Patch<BgpNetworkFilters>,
    outbound_network_filters: Patch<BgpNetworkFilters>,
    route_maps: Patch<BgpRouteMaps>,
    unsuppress_map: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpFilterBuilder {
    pub fn conditional_advertisement(mut self, value: Patch<BgpConditionalAdvertisement>) -> Self {
        self.conditional_advertisement = value;
        self
    }
    pub fn filter_list(mut self, value: Patch<BgpFilterList>) -> Self {
        self.filter_list = value;
        self
    }
    pub fn inbound_network_filters(mut self, value: Patch<BgpNetworkFilters>) -> Self {
        self.inbound_network_filters = value;
        self
    }
    pub fn outbound_network_filters(mut self, value: Patch<BgpNetworkFilters>) -> Self {
        self.outbound_network_filters = value;
        self
    }
    pub fn route_maps(mut self, value: Patch<BgpRouteMaps>) -> Self {
        self.route_maps = value;
        self
    }
    pub fn unsuppress_map(mut self, value: Patch<String>) -> Self {
        self.unsuppress_map = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpFilter> {
        Ok(BgpFilter {
            conditional_advertisement: self.conditional_advertisement,
            filter_list: self.filter_list,
            inbound_network_filters: self.inbound_network_filters,
            outbound_network_filters: self.outbound_network_filters,
            route_maps: self.route_maps,
            unsuppress_map: self.unsuppress_map,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpFilterBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpFilterBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpFilter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpFilter([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_filtering_profile.BgpFilterList`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpFilterList {
    #[serde(rename = "inbound", default)]
    pub inbound: Patch<String>,
    #[serde(rename = "outbound", default)]
    pub outbound: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpFilterList {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["inbound", "outbound"];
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
        if !self.inbound.is_unset() {
            map.serialize_entry("inbound", &self.inbound)?;
        }
        if !self.outbound.is_unset() {
            map.serialize_entry("outbound", &self.outbound)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpFilterList {
    pub fn builder() -> BgpFilterListBuilder {
        <BgpFilterListBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpFilterListBuilder {
    inbound: Patch<String>,
    outbound: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpFilterListBuilder {
    pub fn inbound(mut self, value: Patch<String>) -> Self {
        self.inbound = value;
        self
    }
    pub fn outbound(mut self, value: Patch<String>) -> Self {
        self.outbound = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpFilterList> {
        Ok(BgpFilterList {
            inbound: self.inbound,
            outbound: self.outbound,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpFilterListBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpFilterListBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpFilterList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpFilterList([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_filtering_profile.BgpFilteringProfileBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpFilteringProfileBaseModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "ipv4", default)]
    pub ipv4: Patch<BgpFilteringProfileIpv4>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpFilteringProfileBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["device", "folder", "ipv4", "name", "snippet"];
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
        if !self.ipv4.is_unset() {
            map.serialize_entry("ipv4", &self.ipv4)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpFilteringProfileBaseModel {
    pub fn builder() -> BgpFilteringProfileBaseModelBuilder {
        <BgpFilteringProfileBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpFilteringProfileBaseModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    ipv4: Patch<BgpFilteringProfileIpv4>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpFilteringProfileBaseModelBuilder {
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn ipv4(mut self, value: Patch<BgpFilteringProfileIpv4>) -> Self {
        self.ipv4 = value;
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
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpFilteringProfileBaseModel> {
        Ok(BgpFilteringProfileBaseModel {
            device: self.device,
            folder: self.folder,
            ipv4: self.ipv4,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpFilteringProfileBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpFilteringProfileBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpFilteringProfileBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpFilteringProfileBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_filtering_profile.BgpFilteringProfileCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpFilteringProfileCreateModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "ipv4", default)]
    pub ipv4: Patch<BgpFilteringProfileIpv4>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpFilteringProfileCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["device", "folder", "ipv4", "name", "snippet"];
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
        if !self.ipv4.is_unset() {
            map.serialize_entry("ipv4", &self.ipv4)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpFilteringProfileCreateModel {
    pub fn builder() -> BgpFilteringProfileCreateModelBuilder {
        <BgpFilteringProfileCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpFilteringProfileCreateModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    ipv4: Patch<BgpFilteringProfileIpv4>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpFilteringProfileCreateModelBuilder {
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn ipv4(mut self, value: Patch<BgpFilteringProfileIpv4>) -> Self {
        self.ipv4 = value;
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
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpFilteringProfileCreateModel> {
        Ok(BgpFilteringProfileCreateModel {
            device: self.device,
            folder: self.folder,
            ipv4: self.ipv4,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpFilteringProfileCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpFilteringProfileCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpFilteringProfileCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpFilteringProfileCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_filtering_profile.BgpFilteringProfileIpv4`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpFilteringProfileIpv4 {
    #[serde(rename = "multicast", default)]
    pub multicast: Patch<BgpFilteringProfileMulticast>,
    #[serde(rename = "unicast", default)]
    pub unicast: Patch<BgpFilter>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpFilteringProfileIpv4 {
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
impl BgpFilteringProfileIpv4 {
    pub fn builder() -> BgpFilteringProfileIpv4Builder {
        <BgpFilteringProfileIpv4Builder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpFilteringProfileIpv4Builder {
    multicast: Patch<BgpFilteringProfileMulticast>,
    unicast: Patch<BgpFilter>,
    extensions: Extensions<JsonValue>,
}
impl BgpFilteringProfileIpv4Builder {
    pub fn multicast(mut self, value: Patch<BgpFilteringProfileMulticast>) -> Self {
        self.multicast = value;
        self
    }
    pub fn unicast(mut self, value: Patch<BgpFilter>) -> Self {
        self.unicast = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpFilteringProfileIpv4> {
        Ok(BgpFilteringProfileIpv4 {
            multicast: self.multicast,
            unicast: self.unicast,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpFilteringProfileIpv4Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpFilteringProfileIpv4Builder([REDACTED])")
    }
}
impl fmt::Debug for BgpFilteringProfileIpv4 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpFilteringProfileIpv4([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_filtering_profile.BgpFilteringProfileMulticast`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpFilteringProfileMulticast {
    #[serde(rename = "conditional_advertisement", default)]
    pub conditional_advertisement: Patch<BgpConditionalAdvertisement>,
    #[serde(rename = "filter_list", default)]
    pub filter_list: Patch<BgpFilterList>,
    #[serde(rename = "inbound_network_filters", default)]
    pub inbound_network_filters: Patch<BgpNetworkFilters>,
    #[serde(rename = "inherit", default)]
    pub inherit: Patch<bool>,
    #[serde(rename = "outbound_network_filters", default)]
    pub outbound_network_filters: Patch<BgpNetworkFilters>,
    #[serde(rename = "route_maps", default)]
    pub route_maps: Patch<BgpRouteMaps>,
    #[serde(rename = "unsuppress_map", default)]
    pub unsuppress_map: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpFilteringProfileMulticast {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "conditional_advertisement",
            "filter_list",
            "inbound_network_filters",
            "inherit",
            "outbound_network_filters",
            "route_maps",
            "unsuppress_map",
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
        if !self.conditional_advertisement.is_unset() {
            map.serialize_entry("conditional_advertisement", &self.conditional_advertisement)?;
        }
        if !self.filter_list.is_unset() {
            map.serialize_entry("filter_list", &self.filter_list)?;
        }
        if !self.inbound_network_filters.is_unset() {
            map.serialize_entry("inbound_network_filters", &self.inbound_network_filters)?;
        }
        if !self.inherit.is_unset() {
            map.serialize_entry("inherit", &self.inherit)?;
        }
        if !self.outbound_network_filters.is_unset() {
            map.serialize_entry("outbound_network_filters", &self.outbound_network_filters)?;
        }
        if !self.route_maps.is_unset() {
            map.serialize_entry("route_maps", &self.route_maps)?;
        }
        if !self.unsuppress_map.is_unset() {
            map.serialize_entry("unsuppress_map", &self.unsuppress_map)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpFilteringProfileMulticast {
    pub fn builder() -> BgpFilteringProfileMulticastBuilder {
        <BgpFilteringProfileMulticastBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpFilteringProfileMulticastBuilder {
    conditional_advertisement: Patch<BgpConditionalAdvertisement>,
    filter_list: Patch<BgpFilterList>,
    inbound_network_filters: Patch<BgpNetworkFilters>,
    inherit: Patch<bool>,
    outbound_network_filters: Patch<BgpNetworkFilters>,
    route_maps: Patch<BgpRouteMaps>,
    unsuppress_map: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpFilteringProfileMulticastBuilder {
    pub fn conditional_advertisement(mut self, value: Patch<BgpConditionalAdvertisement>) -> Self {
        self.conditional_advertisement = value;
        self
    }
    pub fn filter_list(mut self, value: Patch<BgpFilterList>) -> Self {
        self.filter_list = value;
        self
    }
    pub fn inbound_network_filters(mut self, value: Patch<BgpNetworkFilters>) -> Self {
        self.inbound_network_filters = value;
        self
    }
    pub fn inherit(mut self, value: Patch<bool>) -> Self {
        self.inherit = value;
        self
    }
    pub fn outbound_network_filters(mut self, value: Patch<BgpNetworkFilters>) -> Self {
        self.outbound_network_filters = value;
        self
    }
    pub fn route_maps(mut self, value: Patch<BgpRouteMaps>) -> Self {
        self.route_maps = value;
        self
    }
    pub fn unsuppress_map(mut self, value: Patch<String>) -> Self {
        self.unsuppress_map = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpFilteringProfileMulticast> {
        Ok(BgpFilteringProfileMulticast {
            conditional_advertisement: self.conditional_advertisement,
            filter_list: self.filter_list,
            inbound_network_filters: self.inbound_network_filters,
            inherit: self.inherit,
            outbound_network_filters: self.outbound_network_filters,
            route_maps: self.route_maps,
            unsuppress_map: self.unsuppress_map,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpFilteringProfileMulticastBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpFilteringProfileMulticastBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpFilteringProfileMulticast {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpFilteringProfileMulticast([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_filtering_profile.BgpFilteringProfileResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpFilteringProfileResponseModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "ipv4", default)]
    pub ipv4: Patch<BgpFilteringProfileIpv4>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpFilteringProfileResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["device", "folder", "id", "ipv4", "name", "snippet"];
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
        if !self.ipv4.is_unset() {
            map.serialize_entry("ipv4", &self.ipv4)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpFilteringProfileResponseModel {
    pub fn builder() -> BgpFilteringProfileResponseModelBuilder {
        <BgpFilteringProfileResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpFilteringProfileResponseModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    ipv4: Patch<BgpFilteringProfileIpv4>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpFilteringProfileResponseModelBuilder {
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
    pub fn ipv4(mut self, value: Patch<BgpFilteringProfileIpv4>) -> Self {
        self.ipv4 = value;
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
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpFilteringProfileResponseModel> {
        Ok(BgpFilteringProfileResponseModel {
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ipv4: self.ipv4,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpFilteringProfileResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpFilteringProfileResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpFilteringProfileResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpFilteringProfileResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_filtering_profile.BgpFilteringProfileUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpFilteringProfileUpdateModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "ipv4", default)]
    pub ipv4: Patch<BgpFilteringProfileIpv4>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpFilteringProfileUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["device", "folder", "id", "ipv4", "name", "snippet"];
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
        if !self.ipv4.is_unset() {
            map.serialize_entry("ipv4", &self.ipv4)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpFilteringProfileUpdateModel {
    pub fn builder() -> BgpFilteringProfileUpdateModelBuilder {
        <BgpFilteringProfileUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpFilteringProfileUpdateModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    ipv4: Patch<BgpFilteringProfileIpv4>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpFilteringProfileUpdateModelBuilder {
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
    pub fn ipv4(mut self, value: Patch<BgpFilteringProfileIpv4>) -> Self {
        self.ipv4 = value;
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
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpFilteringProfileUpdateModel> {
        Ok(BgpFilteringProfileUpdateModel {
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ipv4: self.ipv4,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpFilteringProfileUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpFilteringProfileUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpFilteringProfileUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpFilteringProfileUpdateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_filtering_profile.BgpNetworkFilters`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpNetworkFilters {
    #[serde(rename = "distribute_list", default)]
    pub distribute_list: Patch<String>,
    #[serde(rename = "prefix_list", default)]
    pub prefix_list: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpNetworkFilters {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["distribute_list", "prefix_list"];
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
        if !self.distribute_list.is_unset() {
            map.serialize_entry("distribute_list", &self.distribute_list)?;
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
impl BgpNetworkFilters {
    pub fn builder() -> BgpNetworkFiltersBuilder {
        <BgpNetworkFiltersBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpNetworkFiltersBuilder {
    distribute_list: Patch<String>,
    prefix_list: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpNetworkFiltersBuilder {
    pub fn distribute_list(mut self, value: Patch<String>) -> Self {
        self.distribute_list = value;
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
    pub fn build(self) -> crate::Result<BgpNetworkFilters> {
        Ok(BgpNetworkFilters {
            distribute_list: self.distribute_list,
            prefix_list: self.prefix_list,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpNetworkFiltersBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpNetworkFiltersBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpNetworkFilters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpNetworkFilters([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_filtering_profile.BgpRouteMaps`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRouteMaps {
    #[serde(rename = "inbound", default)]
    pub inbound: Patch<String>,
    #[serde(rename = "outbound", default)]
    pub outbound: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRouteMaps {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["inbound", "outbound"];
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
        if !self.inbound.is_unset() {
            map.serialize_entry("inbound", &self.inbound)?;
        }
        if !self.outbound.is_unset() {
            map.serialize_entry("outbound", &self.outbound)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpRouteMaps {
    pub fn builder() -> BgpRouteMapsBuilder {
        <BgpRouteMapsBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRouteMapsBuilder {
    inbound: Patch<String>,
    outbound: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpRouteMapsBuilder {
    pub fn inbound(mut self, value: Patch<String>) -> Self {
        self.inbound = value;
        self
    }
    pub fn outbound(mut self, value: Patch<String>) -> Self {
        self.outbound = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpRouteMaps> {
        Ok(BgpRouteMaps {
            inbound: self.inbound,
            outbound: self.outbound,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRouteMapsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMapsBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRouteMaps {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRouteMaps([REDACTED])")
    }
}
