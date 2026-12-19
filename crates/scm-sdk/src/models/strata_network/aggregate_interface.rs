//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.network.aggregate_interface`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.aggregate_interface.ArpEntry`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ArpEntry {
    #[serde(rename = "hw_address", default)]
    pub hw_address: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ArpEntry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["hw_address", "name"];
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
        if !self.hw_address.is_unset() {
            map.serialize_entry("hw_address", &self.hw_address)?;
        }
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ArpEntry {
    pub fn builder() -> ArpEntryBuilder {
        <ArpEntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ArpEntryBuilder {
    hw_address: Patch<String>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ArpEntryBuilder {
    pub fn hw_address(mut self, value: Patch<String>) -> Self {
        self.hw_address = value;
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
    pub fn build(self) -> crate::Result<ArpEntry> {
        Ok(ArpEntry {
            hw_address: self.hw_address,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ArpEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ArpEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for ArpEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ArpEntry([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.aggregate_interface.DdnsConfig`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DdnsConfig {
    #[serde(rename = "ddns_cert_profile", default)]
    pub ddns_cert_profile: Patch<String>,
    #[serde(rename = "ddns_enabled", default)]
    pub ddns_enabled: Patch<bool>,
    #[serde(rename = "ddns_hostname", default)]
    pub ddns_hostname: Patch<String>,
    #[serde(rename = "ddns_ip", default)]
    pub ddns_ip: Patch<String>,
    #[serde(rename = "ddns_update_interval", default)]
    pub ddns_update_interval: Patch<i64>,
    #[serde(rename = "ddns_vendor", default)]
    pub ddns_vendor: Patch<String>,
    #[serde(rename = "ddns_vendor_config", default)]
    pub ddns_vendor_config: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DdnsConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "ddns_cert_profile",
            "ddns_enabled",
            "ddns_hostname",
            "ddns_ip",
            "ddns_update_interval",
            "ddns_vendor",
            "ddns_vendor_config",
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
        if !self.ddns_cert_profile.is_unset() {
            map.serialize_entry("ddns_cert_profile", &self.ddns_cert_profile)?;
        }
        if !self.ddns_enabled.is_unset() {
            map.serialize_entry("ddns_enabled", &self.ddns_enabled)?;
        }
        if !self.ddns_hostname.is_unset() {
            map.serialize_entry("ddns_hostname", &self.ddns_hostname)?;
        }
        if !self.ddns_ip.is_unset() {
            map.serialize_entry("ddns_ip", &self.ddns_ip)?;
        }
        if !self.ddns_update_interval.is_unset() {
            map.serialize_entry("ddns_update_interval", &self.ddns_update_interval)?;
        }
        if !self.ddns_vendor.is_unset() {
            map.serialize_entry("ddns_vendor", &self.ddns_vendor)?;
        }
        if !self.ddns_vendor_config.is_unset() {
            map.serialize_entry("ddns_vendor_config", &self.ddns_vendor_config)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DdnsConfig {
    pub fn builder() -> DdnsConfigBuilder {
        <DdnsConfigBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DdnsConfigBuilder {
    ddns_cert_profile: Patch<String>,
    ddns_enabled: Patch<bool>,
    ddns_hostname: Patch<String>,
    ddns_ip: Patch<String>,
    ddns_update_interval: Patch<i64>,
    ddns_vendor: Patch<String>,
    ddns_vendor_config: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl DdnsConfigBuilder {
    pub fn ddns_cert_profile(mut self, value: Patch<String>) -> Self {
        self.ddns_cert_profile = value;
        self
    }
    pub fn ddns_enabled(mut self, value: Patch<bool>) -> Self {
        self.ddns_enabled = value;
        self
    }
    pub fn ddns_hostname(mut self, value: Patch<String>) -> Self {
        self.ddns_hostname = value;
        self
    }
    pub fn ddns_ip(mut self, value: Patch<String>) -> Self {
        self.ddns_ip = value;
        self
    }
    pub fn ddns_update_interval(mut self, value: Patch<i64>) -> Self {
        self.ddns_update_interval = value;
        self
    }
    pub fn ddns_vendor(mut self, value: Patch<String>) -> Self {
        self.ddns_vendor = value;
        self
    }
    pub fn ddns_vendor_config(mut self, value: Patch<String>) -> Self {
        self.ddns_vendor_config = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DdnsConfig> {
        Ok(DdnsConfig {
            ddns_cert_profile: self.ddns_cert_profile,
            ddns_enabled: self.ddns_enabled,
            ddns_hostname: self.ddns_hostname,
            ddns_ip: self.ddns_ip,
            ddns_update_interval: self.ddns_update_interval,
            ddns_vendor: self.ddns_vendor,
            ddns_vendor_config: self.ddns_vendor_config,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DdnsConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DdnsConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for DdnsConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DdnsConfig([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.aggregate_interface.DhcpClient`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DhcpClient {
    #[serde(rename = "create_default_route", default)]
    pub create_default_route: Patch<bool>,
    #[serde(rename = "default_route_metric", default)]
    pub default_route_metric: Patch<i64>,
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(rename = "send_hostname", default)]
    pub send_hostname: Patch<SendHostname>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DhcpClient {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "create_default_route",
            "default_route_metric",
            "enable",
            "send_hostname",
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
        if !self.create_default_route.is_unset() {
            map.serialize_entry("create_default_route", &self.create_default_route)?;
        }
        if !self.default_route_metric.is_unset() {
            map.serialize_entry("default_route_metric", &self.default_route_metric)?;
        }
        if !self.enable.is_unset() {
            map.serialize_entry("enable", &self.enable)?;
        }
        if !self.send_hostname.is_unset() {
            map.serialize_entry("send_hostname", &self.send_hostname)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DhcpClient {
    pub fn builder() -> DhcpClientBuilder {
        <DhcpClientBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DhcpClientBuilder {
    create_default_route: Patch<bool>,
    default_route_metric: Patch<i64>,
    enable: Patch<bool>,
    send_hostname: Patch<SendHostname>,
    extensions: Extensions<JsonValue>,
}
impl DhcpClientBuilder {
    pub fn create_default_route(mut self, value: Patch<bool>) -> Self {
        self.create_default_route = value;
        self
    }
    pub fn default_route_metric(mut self, value: Patch<i64>) -> Self {
        self.default_route_metric = value;
        self
    }
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn send_hostname(mut self, value: Patch<SendHostname>) -> Self {
        self.send_hostname = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DhcpClient> {
        Ok(DhcpClient {
            create_default_route: self.create_default_route,
            default_route_metric: self.default_route_metric,
            enable: self.enable,
            send_hostname: self.send_hostname,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DhcpClientBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DhcpClientBuilder([REDACTED])")
    }
}
impl fmt::Debug for DhcpClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DhcpClient([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.network.aggregate_interface.LacpConfig.mode`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum LacpConfigMode {
    Passive,
    Active,
    Unknown(String),
}
impl LacpConfigMode {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Passive => "passive",
            Self::Active => "active",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for LacpConfigMode {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for LacpConfigMode {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "passive" => Self::Passive,
            "active" => Self::Active,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for LacpConfigMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LacpConfigMode([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.network.aggregate_interface.LacpConfig.transmission_rate`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum LacpConfigTransmissionRate {
    Fast,
    Slow,
    Unknown(String),
}
impl LacpConfigTransmissionRate {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Fast => "fast",
            Self::Slow => "slow",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for LacpConfigTransmissionRate {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for LacpConfigTransmissionRate {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "fast" => Self::Fast,
            "slow" => Self::Slow,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for LacpConfigTransmissionRate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LacpConfigTransmissionRate([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.aggregate_interface.LacpConfig`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LacpConfig {
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(rename = "fast_failover", default)]
    pub fast_failover: Patch<bool>,
    #[serde(rename = "max_ports", default)]
    pub max_ports: Patch<i64>,
    #[serde(rename = "mode", default)]
    pub mode: Patch<LacpConfigMode>,
    #[serde(rename = "system_priority", default)]
    pub system_priority: Patch<i64>,
    #[serde(rename = "transmission_rate", default)]
    pub transmission_rate: Patch<LacpConfigTransmissionRate>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LacpConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "enable",
            "fast_failover",
            "max_ports",
            "mode",
            "system_priority",
            "transmission_rate",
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
        if !self.fast_failover.is_unset() {
            map.serialize_entry("fast_failover", &self.fast_failover)?;
        }
        if !self.max_ports.is_unset() {
            map.serialize_entry("max_ports", &self.max_ports)?;
        }
        if !self.mode.is_unset() {
            map.serialize_entry("mode", &self.mode)?;
        }
        if !self.system_priority.is_unset() {
            map.serialize_entry("system_priority", &self.system_priority)?;
        }
        if !self.transmission_rate.is_unset() {
            map.serialize_entry("transmission_rate", &self.transmission_rate)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LacpConfig {
    pub fn builder() -> LacpConfigBuilder {
        <LacpConfigBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct LacpConfigBuilder {
    enable: Patch<bool>,
    fast_failover: Patch<bool>,
    max_ports: Patch<i64>,
    mode: Patch<LacpConfigMode>,
    system_priority: Patch<i64>,
    transmission_rate: Patch<LacpConfigTransmissionRate>,
    extensions: Extensions<JsonValue>,
}
impl LacpConfigBuilder {
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn fast_failover(mut self, value: Patch<bool>) -> Self {
        self.fast_failover = value;
        self
    }
    pub fn max_ports(mut self, value: Patch<i64>) -> Self {
        self.max_ports = value;
        self
    }
    pub fn mode(mut self, value: Patch<LacpConfigMode>) -> Self {
        self.mode = value;
        self
    }
    pub fn system_priority(mut self, value: Patch<i64>) -> Self {
        self.system_priority = value;
        self
    }
    pub fn transmission_rate(mut self, value: Patch<LacpConfigTransmissionRate>) -> Self {
        self.transmission_rate = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LacpConfig> {
        Ok(LacpConfig {
            enable: self.enable,
            fast_failover: self.fast_failover,
            max_ports: self.max_ports,
            mode: self.mode,
            system_priority: self.system_priority,
            transmission_rate: self.transmission_rate,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for LacpConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LacpConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for LacpConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LacpConfig([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.aggregate_interface.SendHostname`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SendHostname {
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(rename = "hostname", default)]
    pub hostname: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SendHostname {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["enable", "hostname"];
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
        if !self.hostname.is_unset() {
            map.serialize_entry("hostname", &self.hostname)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SendHostname {
    pub fn builder() -> SendHostnameBuilder {
        <SendHostnameBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SendHostnameBuilder {
    enable: Patch<bool>,
    hostname: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl SendHostnameBuilder {
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn hostname(mut self, value: Patch<String>) -> Self {
        self.hostname = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SendHostname> {
        Ok(SendHostname {
            enable: self.enable,
            hostname: self.hostname,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SendHostnameBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SendHostnameBuilder([REDACTED])")
    }
}
impl fmt::Debug for SendHostname {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SendHostname([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.aggregate_interface.StaticIpEntry`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct StaticIpEntry {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for StaticIpEntry {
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
impl StaticIpEntry {
    pub fn builder() -> StaticIpEntryBuilder {
        <StaticIpEntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct StaticIpEntryBuilder {
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl StaticIpEntryBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<StaticIpEntry> {
        Ok(StaticIpEntry {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for StaticIpEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StaticIpEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for StaticIpEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StaticIpEntry([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.aggregate_interface.AggregateInterfaceBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AggregateInterfaceBaseModel {
    #[serde(rename = "comment", default)]
    pub comment: Patch<String>,
    #[serde(rename = "default_value", default)]
    pub default_value: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "layer2", default)]
    pub layer2: Patch<AggregateLayer2>,
    #[serde(rename = "layer3", default)]
    pub layer3: Patch<AggregateLayer3>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AggregateInterfaceBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "comment",
            "default_value",
            "device",
            "folder",
            "layer2",
            "layer3",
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
        if !self.comment.is_unset() {
            map.serialize_entry("comment", &self.comment)?;
        }
        if !self.default_value.is_unset() {
            map.serialize_entry("default_value", &self.default_value)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.layer2.is_unset() {
            map.serialize_entry("layer2", &self.layer2)?;
        }
        if !self.layer3.is_unset() {
            map.serialize_entry("layer3", &self.layer3)?;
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
impl AggregateInterfaceBaseModel {
    pub fn builder() -> AggregateInterfaceBaseModelBuilder {
        <AggregateInterfaceBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AggregateInterfaceBaseModelBuilder {
    comment: Patch<String>,
    default_value: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    layer2: Patch<AggregateLayer2>,
    layer3: Patch<AggregateLayer3>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl AggregateInterfaceBaseModelBuilder {
    pub fn comment(mut self, value: Patch<String>) -> Self {
        self.comment = value;
        self
    }
    pub fn default_value(mut self, value: Patch<String>) -> Self {
        self.default_value = value;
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
    pub fn layer2(mut self, value: Patch<AggregateLayer2>) -> Self {
        self.layer2 = value;
        self
    }
    pub fn layer3(mut self, value: Patch<AggregateLayer3>) -> Self {
        self.layer3 = value;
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
    pub fn build(self) -> crate::Result<AggregateInterfaceBaseModel> {
        Ok(AggregateInterfaceBaseModel {
            comment: self.comment,
            default_value: self.default_value,
            device: self.device,
            folder: self.folder,
            layer2: self.layer2,
            layer3: self.layer3,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AggregateInterfaceBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AggregateInterfaceBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AggregateInterfaceBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AggregateInterfaceBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.aggregate_interface.AggregateInterfaceCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AggregateInterfaceCreateModel {
    #[serde(rename = "comment", default)]
    pub comment: Patch<String>,
    #[serde(rename = "default_value", default)]
    pub default_value: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "layer2", default)]
    pub layer2: Patch<AggregateLayer2>,
    #[serde(rename = "layer3", default)]
    pub layer3: Patch<AggregateLayer3>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AggregateInterfaceCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "comment",
            "default_value",
            "device",
            "folder",
            "layer2",
            "layer3",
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
        if !self.comment.is_unset() {
            map.serialize_entry("comment", &self.comment)?;
        }
        if !self.default_value.is_unset() {
            map.serialize_entry("default_value", &self.default_value)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.layer2.is_unset() {
            map.serialize_entry("layer2", &self.layer2)?;
        }
        if !self.layer3.is_unset() {
            map.serialize_entry("layer3", &self.layer3)?;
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
impl AggregateInterfaceCreateModel {
    pub fn builder() -> AggregateInterfaceCreateModelBuilder {
        <AggregateInterfaceCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AggregateInterfaceCreateModelBuilder {
    comment: Patch<String>,
    default_value: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    layer2: Patch<AggregateLayer2>,
    layer3: Patch<AggregateLayer3>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl AggregateInterfaceCreateModelBuilder {
    pub fn comment(mut self, value: Patch<String>) -> Self {
        self.comment = value;
        self
    }
    pub fn default_value(mut self, value: Patch<String>) -> Self {
        self.default_value = value;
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
    pub fn layer2(mut self, value: Patch<AggregateLayer2>) -> Self {
        self.layer2 = value;
        self
    }
    pub fn layer3(mut self, value: Patch<AggregateLayer3>) -> Self {
        self.layer3 = value;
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
    pub fn build(self) -> crate::Result<AggregateInterfaceCreateModel> {
        Ok(AggregateInterfaceCreateModel {
            comment: self.comment,
            default_value: self.default_value,
            device: self.device,
            folder: self.folder,
            layer2: self.layer2,
            layer3: self.layer3,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AggregateInterfaceCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AggregateInterfaceCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AggregateInterfaceCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AggregateInterfaceCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.aggregate_interface.AggregateInterfaceResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AggregateInterfaceResponseModel {
    #[serde(rename = "comment", default)]
    pub comment: Patch<String>,
    #[serde(rename = "default_value", default)]
    pub default_value: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "layer2", default)]
    pub layer2: Patch<AggregateLayer2>,
    #[serde(rename = "layer3", default)]
    pub layer3: Patch<AggregateLayer3>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AggregateInterfaceResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "comment",
            "default_value",
            "device",
            "folder",
            "id",
            "layer2",
            "layer3",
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
        if !self.comment.is_unset() {
            map.serialize_entry("comment", &self.comment)?;
        }
        if !self.default_value.is_unset() {
            map.serialize_entry("default_value", &self.default_value)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.layer2.is_unset() {
            map.serialize_entry("layer2", &self.layer2)?;
        }
        if !self.layer3.is_unset() {
            map.serialize_entry("layer3", &self.layer3)?;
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
impl AggregateInterfaceResponseModel {
    pub fn builder() -> AggregateInterfaceResponseModelBuilder {
        <AggregateInterfaceResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AggregateInterfaceResponseModelBuilder {
    comment: Patch<String>,
    default_value: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    layer2: Patch<AggregateLayer2>,
    layer3: Patch<AggregateLayer3>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl AggregateInterfaceResponseModelBuilder {
    pub fn comment(mut self, value: Patch<String>) -> Self {
        self.comment = value;
        self
    }
    pub fn default_value(mut self, value: Patch<String>) -> Self {
        self.default_value = value;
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
    pub fn layer2(mut self, value: Patch<AggregateLayer2>) -> Self {
        self.layer2 = value;
        self
    }
    pub fn layer3(mut self, value: Patch<AggregateLayer3>) -> Self {
        self.layer3 = value;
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
    pub fn build(self) -> crate::Result<AggregateInterfaceResponseModel> {
        Ok(AggregateInterfaceResponseModel {
            comment: self.comment,
            default_value: self.default_value,
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            layer2: self.layer2,
            layer3: self.layer3,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AggregateInterfaceResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AggregateInterfaceResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AggregateInterfaceResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AggregateInterfaceResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.aggregate_interface.AggregateInterfaceUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AggregateInterfaceUpdateModel {
    #[serde(rename = "comment", default)]
    pub comment: Patch<String>,
    #[serde(rename = "default_value", default)]
    pub default_value: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "layer2", default)]
    pub layer2: Patch<AggregateLayer2>,
    #[serde(rename = "layer3", default)]
    pub layer3: Patch<AggregateLayer3>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AggregateInterfaceUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "comment",
            "default_value",
            "device",
            "folder",
            "id",
            "layer2",
            "layer3",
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
        if !self.comment.is_unset() {
            map.serialize_entry("comment", &self.comment)?;
        }
        if !self.default_value.is_unset() {
            map.serialize_entry("default_value", &self.default_value)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.layer2.is_unset() {
            map.serialize_entry("layer2", &self.layer2)?;
        }
        if !self.layer3.is_unset() {
            map.serialize_entry("layer3", &self.layer3)?;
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
impl AggregateInterfaceUpdateModel {
    pub fn builder() -> AggregateInterfaceUpdateModelBuilder {
        <AggregateInterfaceUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AggregateInterfaceUpdateModelBuilder {
    comment: Patch<String>,
    default_value: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    layer2: Patch<AggregateLayer2>,
    layer3: Patch<AggregateLayer3>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl AggregateInterfaceUpdateModelBuilder {
    pub fn comment(mut self, value: Patch<String>) -> Self {
        self.comment = value;
        self
    }
    pub fn default_value(mut self, value: Patch<String>) -> Self {
        self.default_value = value;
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
    pub fn layer2(mut self, value: Patch<AggregateLayer2>) -> Self {
        self.layer2 = value;
        self
    }
    pub fn layer3(mut self, value: Patch<AggregateLayer3>) -> Self {
        self.layer3 = value;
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
    pub fn build(self) -> crate::Result<AggregateInterfaceUpdateModel> {
        Ok(AggregateInterfaceUpdateModel {
            comment: self.comment,
            default_value: self.default_value,
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            layer2: self.layer2,
            layer3: self.layer3,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AggregateInterfaceUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AggregateInterfaceUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AggregateInterfaceUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AggregateInterfaceUpdateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.aggregate_interface.AggregateLayer2`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AggregateLayer2 {
    #[serde(rename = "lacp", default)]
    pub lacp: Patch<LacpConfig>,
    #[serde(rename = "vlan_tag", default)]
    pub vlan_tag: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AggregateLayer2 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["lacp", "vlan_tag"];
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
        if !self.lacp.is_unset() {
            map.serialize_entry("lacp", &self.lacp)?;
        }
        if !self.vlan_tag.is_unset() {
            map.serialize_entry("vlan_tag", &self.vlan_tag)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AggregateLayer2 {
    pub fn builder() -> AggregateLayer2Builder {
        <AggregateLayer2Builder as Default>::default()
    }
}
#[derive(Default)]
pub struct AggregateLayer2Builder {
    lacp: Patch<LacpConfig>,
    vlan_tag: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl AggregateLayer2Builder {
    pub fn lacp(mut self, value: Patch<LacpConfig>) -> Self {
        self.lacp = value;
        self
    }
    pub fn vlan_tag(mut self, value: Patch<String>) -> Self {
        self.vlan_tag = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AggregateLayer2> {
        Ok(AggregateLayer2 {
            lacp: self.lacp,
            vlan_tag: self.vlan_tag,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AggregateLayer2Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AggregateLayer2Builder([REDACTED])")
    }
}
impl fmt::Debug for AggregateLayer2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AggregateLayer2([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.aggregate_interface.AggregateLayer3`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AggregateLayer3 {
    #[serde(rename = "arp", default)]
    pub arp: Patch<Vec<ArpEntry>>,
    #[serde(rename = "ddns_config", default)]
    pub ddns_config: Patch<DdnsConfig>,
    #[serde(rename = "dhcp_client", default)]
    pub dhcp_client: Patch<DhcpClient>,
    #[serde(rename = "interface_management_profile", default)]
    pub interface_management_profile: Patch<String>,
    #[serde(rename = "ip", default)]
    pub ip: Patch<Vec<StaticIpEntry>>,
    #[serde(rename = "lacp", default)]
    pub lacp: Patch<LacpConfig>,
    #[serde(rename = "mtu", default)]
    pub mtu: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AggregateLayer3 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "arp",
            "ddns_config",
            "dhcp_client",
            "interface_management_profile",
            "ip",
            "lacp",
            "mtu",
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
        if !self.arp.is_unset() {
            map.serialize_entry("arp", &self.arp)?;
        }
        if !self.ddns_config.is_unset() {
            map.serialize_entry("ddns_config", &self.ddns_config)?;
        }
        if !self.dhcp_client.is_unset() {
            map.serialize_entry("dhcp_client", &self.dhcp_client)?;
        }
        if !self.interface_management_profile.is_unset() {
            map.serialize_entry(
                "interface_management_profile",
                &self.interface_management_profile,
            )?;
        }
        if !self.ip.is_unset() {
            map.serialize_entry("ip", &self.ip)?;
        }
        if !self.lacp.is_unset() {
            map.serialize_entry("lacp", &self.lacp)?;
        }
        if !self.mtu.is_unset() {
            map.serialize_entry("mtu", &self.mtu)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AggregateLayer3 {
    pub fn builder() -> AggregateLayer3Builder {
        <AggregateLayer3Builder as Default>::default()
    }
}
#[derive(Default)]
pub struct AggregateLayer3Builder {
    arp: Patch<Vec<ArpEntry>>,
    ddns_config: Patch<DdnsConfig>,
    dhcp_client: Patch<DhcpClient>,
    interface_management_profile: Patch<String>,
    ip: Patch<Vec<StaticIpEntry>>,
    lacp: Patch<LacpConfig>,
    mtu: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl AggregateLayer3Builder {
    pub fn arp(mut self, value: Patch<Vec<ArpEntry>>) -> Self {
        self.arp = value;
        self
    }
    pub fn ddns_config(mut self, value: Patch<DdnsConfig>) -> Self {
        self.ddns_config = value;
        self
    }
    pub fn dhcp_client(mut self, value: Patch<DhcpClient>) -> Self {
        self.dhcp_client = value;
        self
    }
    pub fn interface_management_profile(mut self, value: Patch<String>) -> Self {
        self.interface_management_profile = value;
        self
    }
    pub fn ip(mut self, value: Patch<Vec<StaticIpEntry>>) -> Self {
        self.ip = value;
        self
    }
    pub fn lacp(mut self, value: Patch<LacpConfig>) -> Self {
        self.lacp = value;
        self
    }
    pub fn mtu(mut self, value: Patch<i64>) -> Self {
        self.mtu = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AggregateLayer3> {
        Ok(AggregateLayer3 {
            arp: self.arp,
            ddns_config: self.ddns_config,
            dhcp_client: self.dhcp_client,
            interface_management_profile: self.interface_management_profile,
            ip: self.ip,
            lacp: self.lacp,
            mtu: self.mtu,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AggregateLayer3Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AggregateLayer3Builder([REDACTED])")
    }
}
impl fmt::Debug for AggregateLayer3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AggregateLayer3([REDACTED])")
    }
}
