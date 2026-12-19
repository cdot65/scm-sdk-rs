//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.network.bgp_redistribution_profile`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_redistribution_profile.BgpRedistributionIpv4`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRedistributionIpv4 {
    #[serde(rename = "unicast", default)]
    pub unicast: Patch<BgpRedistributionUnicast>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRedistributionIpv4 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["unicast"];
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
        if !self.unicast.is_unset() {
            map.serialize_entry("unicast", &self.unicast)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpRedistributionIpv4 {
    pub fn builder() -> BgpRedistributionIpv4Builder {
        <BgpRedistributionIpv4Builder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRedistributionIpv4Builder {
    unicast: Patch<BgpRedistributionUnicast>,
    extensions: Extensions<JsonValue>,
}
impl BgpRedistributionIpv4Builder {
    pub fn unicast(mut self, value: Patch<BgpRedistributionUnicast>) -> Self {
        self.unicast = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpRedistributionIpv4> {
        Ok(BgpRedistributionIpv4 {
            unicast: self.unicast,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRedistributionIpv4Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRedistributionIpv4Builder([REDACTED])")
    }
}
impl fmt::Debug for BgpRedistributionIpv4 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRedistributionIpv4([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_redistribution_profile.BgpRedistributionProfileBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRedistributionProfileBaseModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "ipv4", default)]
    pub ipv4: Patch<BgpRedistributionIpv4>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRedistributionProfileBaseModel {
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
impl BgpRedistributionProfileBaseModel {
    pub fn builder() -> BgpRedistributionProfileBaseModelBuilder {
        <BgpRedistributionProfileBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRedistributionProfileBaseModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    ipv4: Patch<BgpRedistributionIpv4>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpRedistributionProfileBaseModelBuilder {
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn ipv4(mut self, value: Patch<BgpRedistributionIpv4>) -> Self {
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
    pub fn build(self) -> crate::Result<BgpRedistributionProfileBaseModel> {
        Ok(BgpRedistributionProfileBaseModel {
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
impl fmt::Debug for BgpRedistributionProfileBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRedistributionProfileBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRedistributionProfileBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRedistributionProfileBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_redistribution_profile.BgpRedistributionProfileCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRedistributionProfileCreateModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "ipv4", default)]
    pub ipv4: Patch<BgpRedistributionIpv4>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRedistributionProfileCreateModel {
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
impl BgpRedistributionProfileCreateModel {
    pub fn builder() -> BgpRedistributionProfileCreateModelBuilder {
        <BgpRedistributionProfileCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRedistributionProfileCreateModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    ipv4: Patch<BgpRedistributionIpv4>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpRedistributionProfileCreateModelBuilder {
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn ipv4(mut self, value: Patch<BgpRedistributionIpv4>) -> Self {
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
    pub fn build(self) -> crate::Result<BgpRedistributionProfileCreateModel> {
        Ok(BgpRedistributionProfileCreateModel {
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
impl fmt::Debug for BgpRedistributionProfileCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRedistributionProfileCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRedistributionProfileCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRedistributionProfileCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_redistribution_profile.BgpRedistributionProfileResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRedistributionProfileResponseModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "ipv4", default)]
    pub ipv4: Patch<BgpRedistributionIpv4>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRedistributionProfileResponseModel {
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
impl BgpRedistributionProfileResponseModel {
    pub fn builder() -> BgpRedistributionProfileResponseModelBuilder {
        <BgpRedistributionProfileResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRedistributionProfileResponseModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    ipv4: Patch<BgpRedistributionIpv4>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpRedistributionProfileResponseModelBuilder {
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
    pub fn ipv4(mut self, value: Patch<BgpRedistributionIpv4>) -> Self {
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
    pub fn build(self) -> crate::Result<BgpRedistributionProfileResponseModel> {
        Ok(BgpRedistributionProfileResponseModel {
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
impl fmt::Debug for BgpRedistributionProfileResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRedistributionProfileResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRedistributionProfileResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRedistributionProfileResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_redistribution_profile.BgpRedistributionProfileUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRedistributionProfileUpdateModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "ipv4", default)]
    pub ipv4: Patch<BgpRedistributionIpv4>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRedistributionProfileUpdateModel {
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
impl BgpRedistributionProfileUpdateModel {
    pub fn builder() -> BgpRedistributionProfileUpdateModelBuilder {
        <BgpRedistributionProfileUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRedistributionProfileUpdateModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    ipv4: Patch<BgpRedistributionIpv4>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpRedistributionProfileUpdateModelBuilder {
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
    pub fn ipv4(mut self, value: Patch<BgpRedistributionIpv4>) -> Self {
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
    pub fn build(self) -> crate::Result<BgpRedistributionProfileUpdateModel> {
        Ok(BgpRedistributionProfileUpdateModel {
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
impl fmt::Debug for BgpRedistributionProfileUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRedistributionProfileUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRedistributionProfileUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRedistributionProfileUpdateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_redistribution_profile.BgpRedistributionProtocol`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRedistributionProtocol {
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(rename = "metric", default)]
    pub metric: Patch<i64>,
    #[serde(rename = "route_map", default)]
    pub route_map: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRedistributionProtocol {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["enable", "metric", "route_map"];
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
        if !self.metric.is_unset() {
            map.serialize_entry("metric", &self.metric)?;
        }
        if !self.route_map.is_unset() {
            map.serialize_entry("route_map", &self.route_map)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpRedistributionProtocol {
    pub fn builder() -> BgpRedistributionProtocolBuilder {
        <BgpRedistributionProtocolBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRedistributionProtocolBuilder {
    enable: Patch<bool>,
    metric: Patch<i64>,
    route_map: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpRedistributionProtocolBuilder {
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn metric(mut self, value: Patch<i64>) -> Self {
        self.metric = value;
        self
    }
    pub fn route_map(mut self, value: Patch<String>) -> Self {
        self.route_map = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpRedistributionProtocol> {
        Ok(BgpRedistributionProtocol {
            enable: self.enable,
            metric: self.metric,
            route_map: self.route_map,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRedistributionProtocolBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRedistributionProtocolBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRedistributionProtocol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRedistributionProtocol([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.bgp_redistribution_profile.BgpRedistributionUnicast`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpRedistributionUnicast {
    #[serde(rename = "connected", default)]
    pub connected: Patch<BgpRedistributionProtocol>,
    #[serde(rename = "ospf", default)]
    pub ospf: Patch<BgpRedistributionProtocol>,
    #[serde(rename = "static", default)]
    pub r#static: Patch<BgpRedistributionProtocol>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpRedistributionUnicast {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["connected", "ospf", "static"];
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
        if !self.connected.is_unset() {
            map.serialize_entry("connected", &self.connected)?;
        }
        if !self.ospf.is_unset() {
            map.serialize_entry("ospf", &self.ospf)?;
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
impl BgpRedistributionUnicast {
    pub fn builder() -> BgpRedistributionUnicastBuilder {
        <BgpRedistributionUnicastBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpRedistributionUnicastBuilder {
    connected: Patch<BgpRedistributionProtocol>,
    ospf: Patch<BgpRedistributionProtocol>,
    r#static: Patch<BgpRedistributionProtocol>,
    extensions: Extensions<JsonValue>,
}
impl BgpRedistributionUnicastBuilder {
    pub fn connected(mut self, value: Patch<BgpRedistributionProtocol>) -> Self {
        self.connected = value;
        self
    }
    pub fn ospf(mut self, value: Patch<BgpRedistributionProtocol>) -> Self {
        self.ospf = value;
        self
    }
    pub fn r#static(mut self, value: Patch<BgpRedistributionProtocol>) -> Self {
        self.r#static = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpRedistributionUnicast> {
        Ok(BgpRedistributionUnicast {
            connected: self.connected,
            ospf: self.ospf,
            r#static: self.r#static,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpRedistributionUnicastBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRedistributionUnicastBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpRedistributionUnicast {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpRedistributionUnicast([REDACTED])")
    }
}
