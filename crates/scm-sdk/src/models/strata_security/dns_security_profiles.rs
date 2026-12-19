//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.security.dns_security_profiles`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.security.dns_security_profiles.ActionEnum`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ActionEnum {
    Default,
    Allow,
    Block,
    Sinkhole,
    Unknown(String),
}
impl ActionEnum {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Default => "default",
            Self::Allow => "allow",
            Self::Block => "block",
            Self::Sinkhole => "sinkhole",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for ActionEnum {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ActionEnum {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "default" => Self::Default,
            "allow" => Self::Allow,
            "block" => Self::Block,
            "sinkhole" => Self::Sinkhole,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ActionEnum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ActionEnum([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.security.dns_security_profiles.IPv4AddressEnum`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum IPv4AddressEnum {
    PanSinkholeDefaultIp,
    V127Dot0Dot0Dot1,
    Unknown(String),
}
impl IPv4AddressEnum {
    pub fn as_str(&self) -> &str {
        match self {
            Self::PanSinkholeDefaultIp => "pan-sinkhole-default-ip",
            Self::V127Dot0Dot0Dot1 => "127.0.0.1",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for IPv4AddressEnum {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for IPv4AddressEnum {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "pan-sinkhole-default-ip" => Self::PanSinkholeDefaultIp,
            "127.0.0.1" => Self::V127Dot0Dot0Dot1,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for IPv4AddressEnum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IPv4AddressEnum([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.security.dns_security_profiles.IPv6AddressEnum`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum IPv6AddressEnum {
    ColonColon1,
    Unknown(String),
}
impl IPv6AddressEnum {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ColonColon1 => "::1",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for IPv6AddressEnum {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for IPv6AddressEnum {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "::1" => Self::ColonColon1,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for IPv6AddressEnum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IPv6AddressEnum([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.security.dns_security_profiles.LogLevelEnum`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum LogLevelEnum {
    Default,
    None,
    Low,
    Informational,
    Medium,
    High,
    Critical,
    Unknown(String),
}
impl LogLevelEnum {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Default => "default",
            Self::None => "none",
            Self::Low => "low",
            Self::Informational => "informational",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Critical => "critical",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for LogLevelEnum {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for LogLevelEnum {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "default" => Self::Default,
            "none" => Self::None,
            "low" => Self::Low,
            "informational" => Self::Informational,
            "medium" => Self::Medium,
            "high" => Self::High,
            "critical" => Self::Critical,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for LogLevelEnum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LogLevelEnum([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.security.dns_security_profiles.PacketCaptureEnum`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum PacketCaptureEnum {
    Disable,
    SinglePacket,
    ExtendedCapture,
    Unknown(String),
}
impl PacketCaptureEnum {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Disable => "disable",
            Self::SinglePacket => "single-packet",
            Self::ExtendedCapture => "extended-capture",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for PacketCaptureEnum {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for PacketCaptureEnum {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "disable" => Self::Disable,
            "single-packet" => Self::SinglePacket,
            "extended-capture" => Self::ExtendedCapture,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for PacketCaptureEnum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PacketCaptureEnum([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.dns_security_profiles.BotnetDomainsModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BotnetDomainsModel {
    #[serde(rename = "dns_security_categories", default)]
    pub dns_security_categories: Patch<Vec<DNSSecurityCategoryEntryModel>>,
    #[serde(rename = "lists", default)]
    pub lists: Patch<Vec<ListEntryBaseModel>>,
    #[serde(rename = "sinkhole", default)]
    pub sinkhole: Patch<SinkholeSettingsModel>,
    #[serde(rename = "whitelist", default)]
    pub whitelist: Patch<Vec<WhitelistEntryModel>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BotnetDomainsModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["dns_security_categories", "lists", "sinkhole", "whitelist"];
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
        if !self.dns_security_categories.is_unset() {
            map.serialize_entry("dns_security_categories", &self.dns_security_categories)?;
        }
        if !self.lists.is_unset() {
            map.serialize_entry("lists", &self.lists)?;
        }
        if !self.sinkhole.is_unset() {
            map.serialize_entry("sinkhole", &self.sinkhole)?;
        }
        if !self.whitelist.is_unset() {
            map.serialize_entry("whitelist", &self.whitelist)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BotnetDomainsModel {
    pub fn builder() -> BotnetDomainsModelBuilder {
        <BotnetDomainsModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BotnetDomainsModelBuilder {
    dns_security_categories: Patch<Vec<DNSSecurityCategoryEntryModel>>,
    lists: Patch<Vec<ListEntryBaseModel>>,
    sinkhole: Patch<SinkholeSettingsModel>,
    whitelist: Patch<Vec<WhitelistEntryModel>>,
    extensions: Extensions<JsonValue>,
}
impl BotnetDomainsModelBuilder {
    pub fn dns_security_categories(
        mut self,
        value: Patch<Vec<DNSSecurityCategoryEntryModel>>,
    ) -> Self {
        self.dns_security_categories = value;
        self
    }
    pub fn lists(mut self, value: Patch<Vec<ListEntryBaseModel>>) -> Self {
        self.lists = value;
        self
    }
    pub fn sinkhole(mut self, value: Patch<SinkholeSettingsModel>) -> Self {
        self.sinkhole = value;
        self
    }
    pub fn whitelist(mut self, value: Patch<Vec<WhitelistEntryModel>>) -> Self {
        self.whitelist = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BotnetDomainsModel> {
        Ok(BotnetDomainsModel {
            dns_security_categories: self.dns_security_categories,
            lists: self.lists,
            sinkhole: self.sinkhole,
            whitelist: self.whitelist,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BotnetDomainsModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BotnetDomainsModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for BotnetDomainsModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BotnetDomainsModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.dns_security_profiles.DNSSecurityCategoryEntryModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DNSSecurityCategoryEntryModel {
    #[serde(rename = "action", default)]
    pub action: Optional<ActionEnum>,
    #[serde(rename = "log_level", default)]
    pub log_level: Patch<LogLevelEnum>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "packet_capture", default)]
    pub packet_capture: Patch<PacketCaptureEnum>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DNSSecurityCategoryEntryModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["action", "log_level", "name", "packet_capture"];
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
        if !self.log_level.is_unset() {
            map.serialize_entry("log_level", &self.log_level)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.packet_capture.is_unset() {
            map.serialize_entry("packet_capture", &self.packet_capture)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DNSSecurityCategoryEntryModel {
    pub fn builder() -> DNSSecurityCategoryEntryModelBuilder {
        <DNSSecurityCategoryEntryModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DNSSecurityCategoryEntryModelBuilder {
    action: Optional<ActionEnum>,
    log_level: Patch<LogLevelEnum>,
    name: Option<String>,
    packet_capture: Patch<PacketCaptureEnum>,
    extensions: Extensions<JsonValue>,
}
impl DNSSecurityCategoryEntryModelBuilder {
    pub fn action(mut self, value: Optional<ActionEnum>) -> Self {
        self.action = value;
        self
    }
    pub fn log_level(mut self, value: Patch<LogLevelEnum>) -> Self {
        self.log_level = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn packet_capture(mut self, value: Patch<PacketCaptureEnum>) -> Self {
        self.packet_capture = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DNSSecurityCategoryEntryModel> {
        Ok(DNSSecurityCategoryEntryModel {
            action: self.action,
            log_level: self.log_level,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            packet_capture: self.packet_capture,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DNSSecurityCategoryEntryModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DNSSecurityCategoryEntryModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DNSSecurityCategoryEntryModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DNSSecurityCategoryEntryModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.dns_security_profiles.DNSSecurityProfileBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DNSSecurityProfileBaseModel {
    #[serde(rename = "botnet_domains", default)]
    pub botnet_domains: Patch<BotnetDomainsModel>,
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
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DNSSecurityProfileBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "botnet_domains",
            "description",
            "device",
            "folder",
            "name",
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
        if !self.botnet_domains.is_unset() {
            map.serialize_entry("botnet_domains", &self.botnet_domains)?;
        }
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DNSSecurityProfileBaseModel {
    pub fn builder() -> DNSSecurityProfileBaseModelBuilder {
        <DNSSecurityProfileBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DNSSecurityProfileBaseModelBuilder {
    botnet_domains: Patch<BotnetDomainsModel>,
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl DNSSecurityProfileBaseModelBuilder {
    pub fn botnet_domains(mut self, value: Patch<BotnetDomainsModel>) -> Self {
        self.botnet_domains = value;
        self
    }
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
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DNSSecurityProfileBaseModel> {
        Ok(DNSSecurityProfileBaseModel {
            botnet_domains: self.botnet_domains,
            description: self.description,
            device: self.device,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DNSSecurityProfileBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DNSSecurityProfileBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DNSSecurityProfileBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DNSSecurityProfileBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.dns_security_profiles.DNSSecurityProfileCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DNSSecurityProfileCreateModel {
    #[serde(rename = "botnet_domains", default)]
    pub botnet_domains: Patch<BotnetDomainsModel>,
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
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DNSSecurityProfileCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "botnet_domains",
            "description",
            "device",
            "folder",
            "name",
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
        if !self.botnet_domains.is_unset() {
            map.serialize_entry("botnet_domains", &self.botnet_domains)?;
        }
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DNSSecurityProfileCreateModel {
    pub fn builder() -> DNSSecurityProfileCreateModelBuilder {
        <DNSSecurityProfileCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DNSSecurityProfileCreateModelBuilder {
    botnet_domains: Patch<BotnetDomainsModel>,
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl DNSSecurityProfileCreateModelBuilder {
    pub fn botnet_domains(mut self, value: Patch<BotnetDomainsModel>) -> Self {
        self.botnet_domains = value;
        self
    }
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
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DNSSecurityProfileCreateModel> {
        Ok(DNSSecurityProfileCreateModel {
            botnet_domains: self.botnet_domains,
            description: self.description,
            device: self.device,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DNSSecurityProfileCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DNSSecurityProfileCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DNSSecurityProfileCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DNSSecurityProfileCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.dns_security_profiles.DNSSecurityProfileResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DNSSecurityProfileResponseModel {
    #[serde(rename = "botnet_domains", default)]
    pub botnet_domains: Patch<BotnetDomainsModel>,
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
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DNSSecurityProfileResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "botnet_domains",
            "description",
            "device",
            "folder",
            "id",
            "name",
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
        if !self.botnet_domains.is_unset() {
            map.serialize_entry("botnet_domains", &self.botnet_domains)?;
        }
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DNSSecurityProfileResponseModel {
    pub fn builder() -> DNSSecurityProfileResponseModelBuilder {
        <DNSSecurityProfileResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DNSSecurityProfileResponseModelBuilder {
    botnet_domains: Patch<BotnetDomainsModel>,
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl DNSSecurityProfileResponseModelBuilder {
    pub fn botnet_domains(mut self, value: Patch<BotnetDomainsModel>) -> Self {
        self.botnet_domains = value;
        self
    }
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
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DNSSecurityProfileResponseModel> {
        Ok(DNSSecurityProfileResponseModel {
            botnet_domains: self.botnet_domains,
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
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DNSSecurityProfileResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DNSSecurityProfileResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DNSSecurityProfileResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DNSSecurityProfileResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.dns_security_profiles.DNSSecurityProfileUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DNSSecurityProfileUpdateModel {
    #[serde(rename = "botnet_domains", default)]
    pub botnet_domains: Patch<BotnetDomainsModel>,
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
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DNSSecurityProfileUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "botnet_domains",
            "description",
            "device",
            "folder",
            "id",
            "name",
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
        if !self.botnet_domains.is_unset() {
            map.serialize_entry("botnet_domains", &self.botnet_domains)?;
        }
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DNSSecurityProfileUpdateModel {
    pub fn builder() -> DNSSecurityProfileUpdateModelBuilder {
        <DNSSecurityProfileUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DNSSecurityProfileUpdateModelBuilder {
    botnet_domains: Patch<BotnetDomainsModel>,
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl DNSSecurityProfileUpdateModelBuilder {
    pub fn botnet_domains(mut self, value: Patch<BotnetDomainsModel>) -> Self {
        self.botnet_domains = value;
        self
    }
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
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DNSSecurityProfileUpdateModel> {
        Ok(DNSSecurityProfileUpdateModel {
            botnet_domains: self.botnet_domains,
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
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DNSSecurityProfileUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DNSSecurityProfileUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DNSSecurityProfileUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DNSSecurityProfileUpdateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.dns_security_profiles.ListActionBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ListActionBaseModel {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ListActionBaseModel {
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
impl ListActionBaseModel {
    pub fn builder() -> ListActionBaseModelBuilder {
        <ListActionBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ListActionBaseModelBuilder {
    extensions: Extensions<JsonValue>,
}
impl ListActionBaseModelBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ListActionBaseModel> {
        Ok(ListActionBaseModel {
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ListActionBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListActionBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ListActionBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListActionBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.dns_security_profiles.ListActionRequestModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ListActionRequestModel {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ListActionRequestModel {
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
impl ListActionRequestModel {
    pub fn builder() -> ListActionRequestModelBuilder {
        <ListActionRequestModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ListActionRequestModelBuilder {
    extensions: Extensions<JsonValue>,
}
impl ListActionRequestModelBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ListActionRequestModel> {
        Ok(ListActionRequestModel {
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ListActionRequestModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListActionRequestModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ListActionRequestModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListActionRequestModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.dns_security_profiles.ListEntryBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ListEntryBaseModel {
    #[serde(rename = "action")]
    pub action: ListActionRequestModel,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "packet_capture", default)]
    pub packet_capture: Patch<PacketCaptureEnum>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ListEntryBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["action", "name", "packet_capture"];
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
        map.serialize_entry("action", &self.action)?;
        map.serialize_entry("name", &self.name)?;
        if !self.packet_capture.is_unset() {
            map.serialize_entry("packet_capture", &self.packet_capture)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ListEntryBaseModel {
    pub fn builder() -> ListEntryBaseModelBuilder {
        <ListEntryBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ListEntryBaseModelBuilder {
    action: Option<ListActionRequestModel>,
    name: Option<String>,
    packet_capture: Patch<PacketCaptureEnum>,
    extensions: Extensions<JsonValue>,
}
impl ListEntryBaseModelBuilder {
    pub fn action(mut self, value: ListActionRequestModel) -> Self {
        self.action = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn packet_capture(mut self, value: Patch<PacketCaptureEnum>) -> Self {
        self.packet_capture = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ListEntryBaseModel> {
        Ok(ListEntryBaseModel {
            action: self
                .action
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            packet_capture: self.packet_capture,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ListEntryBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListEntryBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ListEntryBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ListEntryBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.dns_security_profiles.SinkholeSettingsModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SinkholeSettingsModel {
    #[serde(rename = "ipv4_address")]
    pub ipv4_address: IPv4AddressEnum,
    #[serde(rename = "ipv6_address")]
    pub ipv6_address: IPv6AddressEnum,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SinkholeSettingsModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ipv4_address", "ipv6_address"];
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
        map.serialize_entry("ipv4_address", &self.ipv4_address)?;
        map.serialize_entry("ipv6_address", &self.ipv6_address)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SinkholeSettingsModel {
    pub fn builder() -> SinkholeSettingsModelBuilder {
        <SinkholeSettingsModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SinkholeSettingsModelBuilder {
    ipv4_address: Option<IPv4AddressEnum>,
    ipv6_address: Option<IPv6AddressEnum>,
    extensions: Extensions<JsonValue>,
}
impl SinkholeSettingsModelBuilder {
    pub fn ipv4_address(mut self, value: IPv4AddressEnum) -> Self {
        self.ipv4_address = Some(value);
        self
    }
    pub fn ipv6_address(mut self, value: IPv6AddressEnum) -> Self {
        self.ipv6_address = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SinkholeSettingsModel> {
        Ok(SinkholeSettingsModel {
            ipv4_address: self
                .ipv4_address
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ipv6_address: self
                .ipv6_address
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SinkholeSettingsModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SinkholeSettingsModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for SinkholeSettingsModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SinkholeSettingsModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.dns_security_profiles.WhitelistEntryModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct WhitelistEntryModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for WhitelistEntryModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["description", "name"];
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
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl WhitelistEntryModel {
    pub fn builder() -> WhitelistEntryModelBuilder {
        <WhitelistEntryModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct WhitelistEntryModelBuilder {
    description: Patch<String>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl WhitelistEntryModelBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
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
    pub fn build(self) -> crate::Result<WhitelistEntryModel> {
        Ok(WhitelistEntryModel {
            description: self.description,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for WhitelistEntryModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WhitelistEntryModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for WhitelistEntryModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WhitelistEntryModel([REDACTED])")
    }
}
