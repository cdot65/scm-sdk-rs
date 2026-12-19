//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.network.security_zone`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.network.security_zone.NetworkInterfaceType`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum NetworkInterfaceType {
    Tap,
    VirtualWire,
    Layer2,
    Layer3,
    Tunnel,
    External,
    Unknown(String),
}
impl NetworkInterfaceType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Tap => "tap",
            Self::VirtualWire => "virtual_wire",
            Self::Layer2 => "layer2",
            Self::Layer3 => "layer3",
            Self::Tunnel => "tunnel",
            Self::External => "external",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for NetworkInterfaceType {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for NetworkInterfaceType {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "tap" => Self::Tap,
            "virtual_wire" => Self::VirtualWire,
            "layer2" => Self::Layer2,
            "layer3" => Self::Layer3,
            "tunnel" => Self::Tunnel,
            "external" => Self::External,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for NetworkInterfaceType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NetworkInterfaceType([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.security_zone.DeviceAcl`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DeviceAcl {
    #[serde(rename = "exclude_list", default)]
    pub exclude_list: Patch<Vec<String>>,
    #[serde(rename = "include_list", default)]
    pub include_list: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DeviceAcl {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["exclude_list", "include_list"];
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
        if !self.exclude_list.is_unset() {
            map.serialize_entry("exclude_list", &self.exclude_list)?;
        }
        if !self.include_list.is_unset() {
            map.serialize_entry("include_list", &self.include_list)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DeviceAcl {
    pub fn builder() -> DeviceAclBuilder {
        <DeviceAclBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DeviceAclBuilder {
    exclude_list: Patch<Vec<String>>,
    include_list: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl DeviceAclBuilder {
    pub fn exclude_list(mut self, value: Patch<Vec<String>>) -> Self {
        self.exclude_list = value;
        self
    }
    pub fn include_list(mut self, value: Patch<Vec<String>>) -> Self {
        self.include_list = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DeviceAcl> {
        Ok(DeviceAcl {
            exclude_list: self.exclude_list,
            include_list: self.include_list,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DeviceAclBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceAclBuilder([REDACTED])")
    }
}
impl fmt::Debug for DeviceAcl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceAcl([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.security_zone.NetworkConfig`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct NetworkConfig {
    #[serde(rename = "enable_packet_buffer_protection", default)]
    pub enable_packet_buffer_protection: Patch<bool>,
    #[serde(rename = "external", default)]
    pub external: Patch<Vec<String>>,
    #[serde(rename = "layer2", default)]
    pub layer2: Patch<Vec<String>>,
    #[serde(rename = "layer3", default)]
    pub layer3: Patch<Vec<String>>,
    #[serde(rename = "log_setting", default)]
    pub log_setting: Patch<String>,
    #[serde(rename = "tap", default)]
    pub tap: Patch<Vec<String>>,
    #[serde(rename = "tunnel", default)]
    pub tunnel: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "virtual_wire", default)]
    pub virtual_wire: Patch<Vec<String>>,
    #[serde(rename = "zone_protection_profile", default)]
    pub zone_protection_profile: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for NetworkConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "enable_packet_buffer_protection",
            "external",
            "layer2",
            "layer3",
            "log_setting",
            "tap",
            "tunnel",
            "virtual_wire",
            "zone_protection_profile",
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
        if !self.enable_packet_buffer_protection.is_unset() {
            map.serialize_entry(
                "enable_packet_buffer_protection",
                &self.enable_packet_buffer_protection,
            )?;
        }
        if !self.external.is_unset() {
            map.serialize_entry("external", &self.external)?;
        }
        if !self.layer2.is_unset() {
            map.serialize_entry("layer2", &self.layer2)?;
        }
        if !self.layer3.is_unset() {
            map.serialize_entry("layer3", &self.layer3)?;
        }
        if !self.log_setting.is_unset() {
            map.serialize_entry("log_setting", &self.log_setting)?;
        }
        if !self.tap.is_unset() {
            map.serialize_entry("tap", &self.tap)?;
        }
        if !self.tunnel.is_unset() {
            map.serialize_entry("tunnel", &self.tunnel)?;
        }
        if !self.virtual_wire.is_unset() {
            map.serialize_entry("virtual_wire", &self.virtual_wire)?;
        }
        if !self.zone_protection_profile.is_unset() {
            map.serialize_entry("zone_protection_profile", &self.zone_protection_profile)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl NetworkConfig {
    pub fn builder() -> NetworkConfigBuilder {
        <NetworkConfigBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct NetworkConfigBuilder {
    enable_packet_buffer_protection: Patch<bool>,
    external: Patch<Vec<String>>,
    layer2: Patch<Vec<String>>,
    layer3: Patch<Vec<String>>,
    log_setting: Patch<String>,
    tap: Patch<Vec<String>>,
    tunnel: Patch<TypedMap<JsonValue>>,
    virtual_wire: Patch<Vec<String>>,
    zone_protection_profile: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl NetworkConfigBuilder {
    pub fn enable_packet_buffer_protection(mut self, value: Patch<bool>) -> Self {
        self.enable_packet_buffer_protection = value;
        self
    }
    pub fn external(mut self, value: Patch<Vec<String>>) -> Self {
        self.external = value;
        self
    }
    pub fn layer2(mut self, value: Patch<Vec<String>>) -> Self {
        self.layer2 = value;
        self
    }
    pub fn layer3(mut self, value: Patch<Vec<String>>) -> Self {
        self.layer3 = value;
        self
    }
    pub fn log_setting(mut self, value: Patch<String>) -> Self {
        self.log_setting = value;
        self
    }
    pub fn tap(mut self, value: Patch<Vec<String>>) -> Self {
        self.tap = value;
        self
    }
    pub fn tunnel(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.tunnel = value;
        self
    }
    pub fn virtual_wire(mut self, value: Patch<Vec<String>>) -> Self {
        self.virtual_wire = value;
        self
    }
    pub fn zone_protection_profile(mut self, value: Patch<String>) -> Self {
        self.zone_protection_profile = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<NetworkConfig> {
        Ok(NetworkConfig {
            enable_packet_buffer_protection: self.enable_packet_buffer_protection,
            external: self.external,
            layer2: self.layer2,
            layer3: self.layer3,
            log_setting: self.log_setting,
            tap: self.tap,
            tunnel: self.tunnel,
            virtual_wire: self.virtual_wire,
            zone_protection_profile: self.zone_protection_profile,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for NetworkConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NetworkConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for NetworkConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NetworkConfig([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.security_zone.SecurityZoneBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SecurityZoneBaseModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "device_acl", default)]
    pub device_acl: Patch<DeviceAcl>,
    #[serde(rename = "dos_log_setting", default)]
    pub dos_log_setting: Patch<String>,
    #[serde(rename = "dos_profile", default)]
    pub dos_profile: Patch<String>,
    #[serde(rename = "enable_device_identification", default)]
    pub enable_device_identification: Patch<bool>,
    #[serde(rename = "enable_user_identification", default)]
    pub enable_user_identification: Patch<bool>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "network", default)]
    pub network: Patch<NetworkConfig>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "user_acl", default)]
    pub user_acl: Patch<UserAcl>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SecurityZoneBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "device",
            "device_acl",
            "dos_log_setting",
            "dos_profile",
            "enable_device_identification",
            "enable_user_identification",
            "folder",
            "name",
            "network",
            "snippet",
            "user_acl",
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
        if !self.device_acl.is_unset() {
            map.serialize_entry("device_acl", &self.device_acl)?;
        }
        if !self.dos_log_setting.is_unset() {
            map.serialize_entry("dos_log_setting", &self.dos_log_setting)?;
        }
        if !self.dos_profile.is_unset() {
            map.serialize_entry("dos_profile", &self.dos_profile)?;
        }
        if !self.enable_device_identification.is_unset() {
            map.serialize_entry(
                "enable_device_identification",
                &self.enable_device_identification,
            )?;
        }
        if !self.enable_user_identification.is_unset() {
            map.serialize_entry(
                "enable_user_identification",
                &self.enable_user_identification,
            )?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.network.is_unset() {
            map.serialize_entry("network", &self.network)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.user_acl.is_unset() {
            map.serialize_entry("user_acl", &self.user_acl)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SecurityZoneBaseModel {
    pub fn builder() -> SecurityZoneBaseModelBuilder {
        <SecurityZoneBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SecurityZoneBaseModelBuilder {
    device: Patch<String>,
    device_acl: Patch<DeviceAcl>,
    dos_log_setting: Patch<String>,
    dos_profile: Patch<String>,
    enable_device_identification: Patch<bool>,
    enable_user_identification: Patch<bool>,
    folder: Patch<String>,
    name: Option<String>,
    network: Patch<NetworkConfig>,
    snippet: Patch<String>,
    user_acl: Patch<UserAcl>,
    extensions: Extensions<JsonValue>,
}
impl SecurityZoneBaseModelBuilder {
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn device_acl(mut self, value: Patch<DeviceAcl>) -> Self {
        self.device_acl = value;
        self
    }
    pub fn dos_log_setting(mut self, value: Patch<String>) -> Self {
        self.dos_log_setting = value;
        self
    }
    pub fn dos_profile(mut self, value: Patch<String>) -> Self {
        self.dos_profile = value;
        self
    }
    pub fn enable_device_identification(mut self, value: Patch<bool>) -> Self {
        self.enable_device_identification = value;
        self
    }
    pub fn enable_user_identification(mut self, value: Patch<bool>) -> Self {
        self.enable_user_identification = value;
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
    pub fn network(mut self, value: Patch<NetworkConfig>) -> Self {
        self.network = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn user_acl(mut self, value: Patch<UserAcl>) -> Self {
        self.user_acl = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SecurityZoneBaseModel> {
        Ok(SecurityZoneBaseModel {
            device: self.device,
            device_acl: self.device_acl,
            dos_log_setting: self.dos_log_setting,
            dos_profile: self.dos_profile,
            enable_device_identification: self.enable_device_identification,
            enable_user_identification: self.enable_user_identification,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            network: self.network,
            snippet: self.snippet,
            user_acl: self.user_acl,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SecurityZoneBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecurityZoneBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for SecurityZoneBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecurityZoneBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.security_zone.SecurityZoneCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SecurityZoneCreateModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "device_acl", default)]
    pub device_acl: Patch<DeviceAcl>,
    #[serde(rename = "dos_log_setting", default)]
    pub dos_log_setting: Patch<String>,
    #[serde(rename = "dos_profile", default)]
    pub dos_profile: Patch<String>,
    #[serde(rename = "enable_device_identification", default)]
    pub enable_device_identification: Patch<bool>,
    #[serde(rename = "enable_user_identification", default)]
    pub enable_user_identification: Patch<bool>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "network", default)]
    pub network: Patch<NetworkConfig>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "user_acl", default)]
    pub user_acl: Patch<UserAcl>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SecurityZoneCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "device",
            "device_acl",
            "dos_log_setting",
            "dos_profile",
            "enable_device_identification",
            "enable_user_identification",
            "folder",
            "name",
            "network",
            "snippet",
            "user_acl",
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
        if !self.device_acl.is_unset() {
            map.serialize_entry("device_acl", &self.device_acl)?;
        }
        if !self.dos_log_setting.is_unset() {
            map.serialize_entry("dos_log_setting", &self.dos_log_setting)?;
        }
        if !self.dos_profile.is_unset() {
            map.serialize_entry("dos_profile", &self.dos_profile)?;
        }
        if !self.enable_device_identification.is_unset() {
            map.serialize_entry(
                "enable_device_identification",
                &self.enable_device_identification,
            )?;
        }
        if !self.enable_user_identification.is_unset() {
            map.serialize_entry(
                "enable_user_identification",
                &self.enable_user_identification,
            )?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.network.is_unset() {
            map.serialize_entry("network", &self.network)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.user_acl.is_unset() {
            map.serialize_entry("user_acl", &self.user_acl)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SecurityZoneCreateModel {
    pub fn builder() -> SecurityZoneCreateModelBuilder {
        <SecurityZoneCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SecurityZoneCreateModelBuilder {
    device: Patch<String>,
    device_acl: Patch<DeviceAcl>,
    dos_log_setting: Patch<String>,
    dos_profile: Patch<String>,
    enable_device_identification: Patch<bool>,
    enable_user_identification: Patch<bool>,
    folder: Patch<String>,
    name: Option<String>,
    network: Patch<NetworkConfig>,
    snippet: Patch<String>,
    user_acl: Patch<UserAcl>,
    extensions: Extensions<JsonValue>,
}
impl SecurityZoneCreateModelBuilder {
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn device_acl(mut self, value: Patch<DeviceAcl>) -> Self {
        self.device_acl = value;
        self
    }
    pub fn dos_log_setting(mut self, value: Patch<String>) -> Self {
        self.dos_log_setting = value;
        self
    }
    pub fn dos_profile(mut self, value: Patch<String>) -> Self {
        self.dos_profile = value;
        self
    }
    pub fn enable_device_identification(mut self, value: Patch<bool>) -> Self {
        self.enable_device_identification = value;
        self
    }
    pub fn enable_user_identification(mut self, value: Patch<bool>) -> Self {
        self.enable_user_identification = value;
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
    pub fn network(mut self, value: Patch<NetworkConfig>) -> Self {
        self.network = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn user_acl(mut self, value: Patch<UserAcl>) -> Self {
        self.user_acl = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SecurityZoneCreateModel> {
        Ok(SecurityZoneCreateModel {
            device: self.device,
            device_acl: self.device_acl,
            dos_log_setting: self.dos_log_setting,
            dos_profile: self.dos_profile,
            enable_device_identification: self.enable_device_identification,
            enable_user_identification: self.enable_user_identification,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            network: self.network,
            snippet: self.snippet,
            user_acl: self.user_acl,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SecurityZoneCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecurityZoneCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for SecurityZoneCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecurityZoneCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.security_zone.SecurityZoneResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SecurityZoneResponseModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "device_acl", default)]
    pub device_acl: Patch<DeviceAcl>,
    #[serde(rename = "dos_log_setting", default)]
    pub dos_log_setting: Patch<String>,
    #[serde(rename = "dos_profile", default)]
    pub dos_profile: Patch<String>,
    #[serde(rename = "enable_device_identification", default)]
    pub enable_device_identification: Patch<bool>,
    #[serde(rename = "enable_user_identification", default)]
    pub enable_user_identification: Patch<bool>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "network", default)]
    pub network: Patch<NetworkConfig>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "user_acl", default)]
    pub user_acl: Patch<UserAcl>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SecurityZoneResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "device",
            "device_acl",
            "dos_log_setting",
            "dos_profile",
            "enable_device_identification",
            "enable_user_identification",
            "folder",
            "id",
            "name",
            "network",
            "snippet",
            "user_acl",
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
        if !self.device_acl.is_unset() {
            map.serialize_entry("device_acl", &self.device_acl)?;
        }
        if !self.dos_log_setting.is_unset() {
            map.serialize_entry("dos_log_setting", &self.dos_log_setting)?;
        }
        if !self.dos_profile.is_unset() {
            map.serialize_entry("dos_profile", &self.dos_profile)?;
        }
        if !self.enable_device_identification.is_unset() {
            map.serialize_entry(
                "enable_device_identification",
                &self.enable_device_identification,
            )?;
        }
        if !self.enable_user_identification.is_unset() {
            map.serialize_entry(
                "enable_user_identification",
                &self.enable_user_identification,
            )?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        if !self.network.is_unset() {
            map.serialize_entry("network", &self.network)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.user_acl.is_unset() {
            map.serialize_entry("user_acl", &self.user_acl)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SecurityZoneResponseModel {
    pub fn builder() -> SecurityZoneResponseModelBuilder {
        <SecurityZoneResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SecurityZoneResponseModelBuilder {
    device: Patch<String>,
    device_acl: Patch<DeviceAcl>,
    dos_log_setting: Patch<String>,
    dos_profile: Patch<String>,
    enable_device_identification: Patch<bool>,
    enable_user_identification: Patch<bool>,
    folder: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    network: Patch<NetworkConfig>,
    snippet: Patch<String>,
    user_acl: Patch<UserAcl>,
    extensions: Extensions<JsonValue>,
}
impl SecurityZoneResponseModelBuilder {
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn device_acl(mut self, value: Patch<DeviceAcl>) -> Self {
        self.device_acl = value;
        self
    }
    pub fn dos_log_setting(mut self, value: Patch<String>) -> Self {
        self.dos_log_setting = value;
        self
    }
    pub fn dos_profile(mut self, value: Patch<String>) -> Self {
        self.dos_profile = value;
        self
    }
    pub fn enable_device_identification(mut self, value: Patch<bool>) -> Self {
        self.enable_device_identification = value;
        self
    }
    pub fn enable_user_identification(mut self, value: Patch<bool>) -> Self {
        self.enable_user_identification = value;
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
    pub fn network(mut self, value: Patch<NetworkConfig>) -> Self {
        self.network = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn user_acl(mut self, value: Patch<UserAcl>) -> Self {
        self.user_acl = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SecurityZoneResponseModel> {
        Ok(SecurityZoneResponseModel {
            device: self.device,
            device_acl: self.device_acl,
            dos_log_setting: self.dos_log_setting,
            dos_profile: self.dos_profile,
            enable_device_identification: self.enable_device_identification,
            enable_user_identification: self.enable_user_identification,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            network: self.network,
            snippet: self.snippet,
            user_acl: self.user_acl,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SecurityZoneResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecurityZoneResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for SecurityZoneResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecurityZoneResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.security_zone.SecurityZoneUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SecurityZoneUpdateModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "device_acl", default)]
    pub device_acl: Patch<DeviceAcl>,
    #[serde(rename = "dos_log_setting", default)]
    pub dos_log_setting: Patch<String>,
    #[serde(rename = "dos_profile", default)]
    pub dos_profile: Patch<String>,
    #[serde(rename = "enable_device_identification", default)]
    pub enable_device_identification: Patch<bool>,
    #[serde(rename = "enable_user_identification", default)]
    pub enable_user_identification: Patch<bool>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "network", default)]
    pub network: Patch<NetworkConfig>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "user_acl", default)]
    pub user_acl: Patch<UserAcl>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SecurityZoneUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "device",
            "device_acl",
            "dos_log_setting",
            "dos_profile",
            "enable_device_identification",
            "enable_user_identification",
            "folder",
            "id",
            "name",
            "network",
            "snippet",
            "user_acl",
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
        if !self.device_acl.is_unset() {
            map.serialize_entry("device_acl", &self.device_acl)?;
        }
        if !self.dos_log_setting.is_unset() {
            map.serialize_entry("dos_log_setting", &self.dos_log_setting)?;
        }
        if !self.dos_profile.is_unset() {
            map.serialize_entry("dos_profile", &self.dos_profile)?;
        }
        if !self.enable_device_identification.is_unset() {
            map.serialize_entry(
                "enable_device_identification",
                &self.enable_device_identification,
            )?;
        }
        if !self.enable_user_identification.is_unset() {
            map.serialize_entry(
                "enable_user_identification",
                &self.enable_user_identification,
            )?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        if !self.network.is_unset() {
            map.serialize_entry("network", &self.network)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.user_acl.is_unset() {
            map.serialize_entry("user_acl", &self.user_acl)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SecurityZoneUpdateModel {
    pub fn builder() -> SecurityZoneUpdateModelBuilder {
        <SecurityZoneUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SecurityZoneUpdateModelBuilder {
    device: Patch<String>,
    device_acl: Patch<DeviceAcl>,
    dos_log_setting: Patch<String>,
    dos_profile: Patch<String>,
    enable_device_identification: Patch<bool>,
    enable_user_identification: Patch<bool>,
    folder: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    network: Patch<NetworkConfig>,
    snippet: Patch<String>,
    user_acl: Patch<UserAcl>,
    extensions: Extensions<JsonValue>,
}
impl SecurityZoneUpdateModelBuilder {
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn device_acl(mut self, value: Patch<DeviceAcl>) -> Self {
        self.device_acl = value;
        self
    }
    pub fn dos_log_setting(mut self, value: Patch<String>) -> Self {
        self.dos_log_setting = value;
        self
    }
    pub fn dos_profile(mut self, value: Patch<String>) -> Self {
        self.dos_profile = value;
        self
    }
    pub fn enable_device_identification(mut self, value: Patch<bool>) -> Self {
        self.enable_device_identification = value;
        self
    }
    pub fn enable_user_identification(mut self, value: Patch<bool>) -> Self {
        self.enable_user_identification = value;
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
    pub fn network(mut self, value: Patch<NetworkConfig>) -> Self {
        self.network = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn user_acl(mut self, value: Patch<UserAcl>) -> Self {
        self.user_acl = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SecurityZoneUpdateModel> {
        Ok(SecurityZoneUpdateModel {
            device: self.device,
            device_acl: self.device_acl,
            dos_log_setting: self.dos_log_setting,
            dos_profile: self.dos_profile,
            enable_device_identification: self.enable_device_identification,
            enable_user_identification: self.enable_user_identification,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            network: self.network,
            snippet: self.snippet,
            user_acl: self.user_acl,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SecurityZoneUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecurityZoneUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for SecurityZoneUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecurityZoneUpdateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.security_zone.UserAcl`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct UserAcl {
    #[serde(rename = "exclude_list", default)]
    pub exclude_list: Patch<Vec<String>>,
    #[serde(rename = "include_list", default)]
    pub include_list: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for UserAcl {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["exclude_list", "include_list"];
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
        if !self.exclude_list.is_unset() {
            map.serialize_entry("exclude_list", &self.exclude_list)?;
        }
        if !self.include_list.is_unset() {
            map.serialize_entry("include_list", &self.include_list)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl UserAcl {
    pub fn builder() -> UserAclBuilder {
        <UserAclBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct UserAclBuilder {
    exclude_list: Patch<Vec<String>>,
    include_list: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl UserAclBuilder {
    pub fn exclude_list(mut self, value: Patch<Vec<String>>) -> Self {
        self.exclude_list = value;
        self
    }
    pub fn include_list(mut self, value: Patch<Vec<String>>) -> Self {
        self.include_list = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<UserAcl> {
        Ok(UserAcl {
            exclude_list: self.exclude_list,
            include_list: self.include_list,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for UserAclBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UserAclBuilder([REDACTED])")
    }
}
impl fmt::Debug for UserAcl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UserAcl([REDACTED])")
    }
}
