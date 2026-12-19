//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.network.ethernet_interface`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ethernet_interface.AdjustTcpMss`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AdjustTcpMss {
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(rename = "ipv4_mss_adjustment", default)]
    pub ipv4_mss_adjustment: Patch<i64>,
    #[serde(rename = "ipv6_mss_adjustment", default)]
    pub ipv6_mss_adjustment: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AdjustTcpMss {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["enable", "ipv4_mss_adjustment", "ipv6_mss_adjustment"];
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
        if !self.ipv4_mss_adjustment.is_unset() {
            map.serialize_entry("ipv4_mss_adjustment", &self.ipv4_mss_adjustment)?;
        }
        if !self.ipv6_mss_adjustment.is_unset() {
            map.serialize_entry("ipv6_mss_adjustment", &self.ipv6_mss_adjustment)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AdjustTcpMss {
    pub fn builder() -> AdjustTcpMssBuilder {
        <AdjustTcpMssBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AdjustTcpMssBuilder {
    enable: Patch<bool>,
    ipv4_mss_adjustment: Patch<i64>,
    ipv6_mss_adjustment: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl AdjustTcpMssBuilder {
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn ipv4_mss_adjustment(mut self, value: Patch<i64>) -> Self {
        self.ipv4_mss_adjustment = value;
        self
    }
    pub fn ipv6_mss_adjustment(mut self, value: Patch<i64>) -> Self {
        self.ipv6_mss_adjustment = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AdjustTcpMss> {
        Ok(AdjustTcpMss {
            enable: self.enable,
            ipv4_mss_adjustment: self.ipv4_mss_adjustment,
            ipv6_mss_adjustment: self.ipv6_mss_adjustment,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AdjustTcpMssBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AdjustTcpMssBuilder([REDACTED])")
    }
}
impl fmt::Debug for AdjustTcpMss {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AdjustTcpMss([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ethernet_interface.ArpEntry`).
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

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ethernet_interface.BonjourConfig`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BonjourConfig {
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BonjourConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["enable"];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BonjourConfig {
    pub fn builder() -> BonjourConfigBuilder {
        <BonjourConfigBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BonjourConfigBuilder {
    enable: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl BonjourConfigBuilder {
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BonjourConfig> {
        Ok(BonjourConfig {
            enable: self.enable,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BonjourConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BonjourConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for BonjourConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BonjourConfig([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ethernet_interface.DdnsConfig`).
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

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ethernet_interface.DhcpClient`).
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

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ethernet_interface.Ipv6ConfigExtended`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct Ipv6ConfigExtended {
    #[serde(rename = "address", default)]
    pub address: Patch<Vec<JsonValue>>,
    #[serde(rename = "enabled", default)]
    pub enabled: Patch<bool>,
    #[serde(rename = "interface_id", default)]
    pub interface_id: Patch<String>,
    #[serde(rename = "neighbor_discovery", default)]
    pub neighbor_discovery: Patch<Ipv6NeighborDiscovery>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for Ipv6ConfigExtended {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["address", "enabled", "interface_id", "neighbor_discovery"];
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
        if !self.enabled.is_unset() {
            map.serialize_entry("enabled", &self.enabled)?;
        }
        if !self.interface_id.is_unset() {
            map.serialize_entry("interface_id", &self.interface_id)?;
        }
        if !self.neighbor_discovery.is_unset() {
            map.serialize_entry("neighbor_discovery", &self.neighbor_discovery)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl Ipv6ConfigExtended {
    pub fn builder() -> Ipv6ConfigExtendedBuilder {
        <Ipv6ConfigExtendedBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct Ipv6ConfigExtendedBuilder {
    address: Patch<Vec<JsonValue>>,
    enabled: Patch<bool>,
    interface_id: Patch<String>,
    neighbor_discovery: Patch<Ipv6NeighborDiscovery>,
    extensions: Extensions<JsonValue>,
}
impl Ipv6ConfigExtendedBuilder {
    pub fn address(mut self, value: Patch<Vec<JsonValue>>) -> Self {
        self.address = value;
        self
    }
    pub fn enabled(mut self, value: Patch<bool>) -> Self {
        self.enabled = value;
        self
    }
    pub fn interface_id(mut self, value: Patch<String>) -> Self {
        self.interface_id = value;
        self
    }
    pub fn neighbor_discovery(mut self, value: Patch<Ipv6NeighborDiscovery>) -> Self {
        self.neighbor_discovery = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<Ipv6ConfigExtended> {
        Ok(Ipv6ConfigExtended {
            address: self.address,
            enabled: self.enabled,
            interface_id: self.interface_id,
            neighbor_discovery: self.neighbor_discovery,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for Ipv6ConfigExtendedBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Ipv6ConfigExtendedBuilder([REDACTED])")
    }
}
impl fmt::Debug for Ipv6ConfigExtended {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Ipv6ConfigExtended([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ethernet_interface.Ipv6NeighborDiscovery`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct Ipv6NeighborDiscovery {
    #[serde(rename = "dad_attempts", default)]
    pub dad_attempts: Patch<i64>,
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(rename = "enable_dad", default)]
    pub enable_dad: Patch<bool>,
    #[serde(rename = "enable_ndp_monitor", default)]
    pub enable_ndp_monitor: Patch<bool>,
    #[serde(rename = "neighbor", default)]
    pub neighbor: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "ns_interval", default)]
    pub ns_interval: Patch<i64>,
    #[serde(rename = "reachable_time", default)]
    pub reachable_time: Patch<i64>,
    #[serde(rename = "router_advertisement", default)]
    pub router_advertisement: Patch<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for Ipv6NeighborDiscovery {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "dad_attempts",
            "enable",
            "enable_dad",
            "enable_ndp_monitor",
            "neighbor",
            "ns_interval",
            "reachable_time",
            "router_advertisement",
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
        if !self.dad_attempts.is_unset() {
            map.serialize_entry("dad_attempts", &self.dad_attempts)?;
        }
        if !self.enable.is_unset() {
            map.serialize_entry("enable", &self.enable)?;
        }
        if !self.enable_dad.is_unset() {
            map.serialize_entry("enable_dad", &self.enable_dad)?;
        }
        if !self.enable_ndp_monitor.is_unset() {
            map.serialize_entry("enable_ndp_monitor", &self.enable_ndp_monitor)?;
        }
        if !self.neighbor.is_unset() {
            map.serialize_entry("neighbor", &self.neighbor)?;
        }
        if !self.ns_interval.is_unset() {
            map.serialize_entry("ns_interval", &self.ns_interval)?;
        }
        if !self.reachable_time.is_unset() {
            map.serialize_entry("reachable_time", &self.reachable_time)?;
        }
        if !self.router_advertisement.is_unset() {
            map.serialize_entry("router_advertisement", &self.router_advertisement)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl Ipv6NeighborDiscovery {
    pub fn builder() -> Ipv6NeighborDiscoveryBuilder {
        <Ipv6NeighborDiscoveryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct Ipv6NeighborDiscoveryBuilder {
    dad_attempts: Patch<i64>,
    enable: Patch<bool>,
    enable_dad: Patch<bool>,
    enable_ndp_monitor: Patch<bool>,
    neighbor: Patch<TypedMap<JsonValue>>,
    ns_interval: Patch<i64>,
    reachable_time: Patch<i64>,
    router_advertisement: Patch<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl Ipv6NeighborDiscoveryBuilder {
    pub fn dad_attempts(mut self, value: Patch<i64>) -> Self {
        self.dad_attempts = value;
        self
    }
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn enable_dad(mut self, value: Patch<bool>) -> Self {
        self.enable_dad = value;
        self
    }
    pub fn enable_ndp_monitor(mut self, value: Patch<bool>) -> Self {
        self.enable_ndp_monitor = value;
        self
    }
    pub fn neighbor(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.neighbor = value;
        self
    }
    pub fn ns_interval(mut self, value: Patch<i64>) -> Self {
        self.ns_interval = value;
        self
    }
    pub fn reachable_time(mut self, value: Patch<i64>) -> Self {
        self.reachable_time = value;
        self
    }
    pub fn router_advertisement(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.router_advertisement = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<Ipv6NeighborDiscovery> {
        Ok(Ipv6NeighborDiscovery {
            dad_attempts: self.dad_attempts,
            enable: self.enable,
            enable_dad: self.enable_dad,
            enable_ndp_monitor: self.enable_ndp_monitor,
            neighbor: self.neighbor,
            ns_interval: self.ns_interval,
            reachable_time: self.reachable_time,
            router_advertisement: self.router_advertisement,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for Ipv6NeighborDiscoveryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Ipv6NeighborDiscoveryBuilder([REDACTED])")
    }
}
impl fmt::Debug for Ipv6NeighborDiscovery {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Ipv6NeighborDiscovery([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ethernet_interface.LldpConfig`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LldpConfig {
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LldpConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["enable"];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LldpConfig {
    pub fn builder() -> LldpConfigBuilder {
        <LldpConfigBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct LldpConfigBuilder {
    enable: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl LldpConfigBuilder {
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LldpConfig> {
        Ok(LldpConfig {
            enable: self.enable,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for LldpConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LldpConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for LldpConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LldpConfig([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ethernet_interface.NdpProxyConfig`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct NdpProxyConfig {
    #[serde(rename = "enabled", default)]
    pub enabled: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for NdpProxyConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["enabled"];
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
        if !self.enabled.is_unset() {
            map.serialize_entry("enabled", &self.enabled)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl NdpProxyConfig {
    pub fn builder() -> NdpProxyConfigBuilder {
        <NdpProxyConfigBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct NdpProxyConfigBuilder {
    enabled: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl NdpProxyConfigBuilder {
    pub fn enabled(mut self, value: Patch<bool>) -> Self {
        self.enabled = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<NdpProxyConfig> {
        Ok(NdpProxyConfig {
            enabled: self.enabled,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for NdpProxyConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NdpProxyConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for NdpProxyConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NdpProxyConfig([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ethernet_interface.PoeConfig`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PoeConfig {
    #[serde(rename = "poe_enabled", default)]
    pub poe_enabled: Patch<bool>,
    #[serde(rename = "poe_rsvd_pwr", default)]
    pub poe_rsvd_pwr: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PoeConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["poe_enabled", "poe_rsvd_pwr"];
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
        if !self.poe_enabled.is_unset() {
            map.serialize_entry("poe_enabled", &self.poe_enabled)?;
        }
        if !self.poe_rsvd_pwr.is_unset() {
            map.serialize_entry("poe_rsvd_pwr", &self.poe_rsvd_pwr)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PoeConfig {
    pub fn builder() -> PoeConfigBuilder {
        <PoeConfigBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct PoeConfigBuilder {
    poe_enabled: Patch<bool>,
    poe_rsvd_pwr: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl PoeConfigBuilder {
    pub fn poe_enabled(mut self, value: Patch<bool>) -> Self {
        self.poe_enabled = value;
        self
    }
    pub fn poe_rsvd_pwr(mut self, value: Patch<i64>) -> Self {
        self.poe_rsvd_pwr = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PoeConfig> {
        Ok(PoeConfig {
            poe_enabled: self.poe_enabled,
            poe_rsvd_pwr: self.poe_rsvd_pwr,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for PoeConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PoeConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for PoeConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PoeConfig([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.network.ethernet_interface.PppoeConfig.authentication`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum PppoeConfigAuthentication {
    Chap,
    Pap,
    Auto,
    Unknown(String),
}
impl PppoeConfigAuthentication {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Chap => "CHAP",
            Self::Pap => "PAP",
            Self::Auto => "auto",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for PppoeConfigAuthentication {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for PppoeConfigAuthentication {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "CHAP" => Self::Chap,
            "PAP" => Self::Pap,
            "auto" => Self::Auto,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for PppoeConfigAuthentication {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PppoeConfigAuthentication([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ethernet_interface.PppoeConfig`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PppoeConfig {
    #[serde(rename = "access_concentrator", default)]
    pub access_concentrator: Patch<String>,
    #[serde(rename = "authentication", default)]
    pub authentication: Patch<PppoeConfigAuthentication>,
    #[serde(rename = "default_route_metric", default)]
    pub default_route_metric: Patch<i64>,
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(rename = "passive", default)]
    pub passive: Patch<PppoePassive>,
    #[serde(rename = "password")]
    pub password: String,
    #[serde(rename = "service", default)]
    pub service: Patch<String>,
    #[serde(rename = "static_address", default)]
    pub static_address: Patch<PppoeStaticAddress>,
    #[serde(rename = "username")]
    pub username: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PppoeConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "access_concentrator",
            "authentication",
            "default_route_metric",
            "enable",
            "passive",
            "password",
            "service",
            "static_address",
            "username",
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
        if !self.access_concentrator.is_unset() {
            map.serialize_entry("access_concentrator", &self.access_concentrator)?;
        }
        if !self.authentication.is_unset() {
            map.serialize_entry("authentication", &self.authentication)?;
        }
        if !self.default_route_metric.is_unset() {
            map.serialize_entry("default_route_metric", &self.default_route_metric)?;
        }
        if !self.enable.is_unset() {
            map.serialize_entry("enable", &self.enable)?;
        }
        if !self.passive.is_unset() {
            map.serialize_entry("passive", &self.passive)?;
        }
        map.serialize_entry("password", &self.password)?;
        if !self.service.is_unset() {
            map.serialize_entry("service", &self.service)?;
        }
        if !self.static_address.is_unset() {
            map.serialize_entry("static_address", &self.static_address)?;
        }
        map.serialize_entry("username", &self.username)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PppoeConfig {
    pub fn builder() -> PppoeConfigBuilder {
        <PppoeConfigBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct PppoeConfigBuilder {
    access_concentrator: Patch<String>,
    authentication: Patch<PppoeConfigAuthentication>,
    default_route_metric: Patch<i64>,
    enable: Patch<bool>,
    passive: Patch<PppoePassive>,
    password: Option<String>,
    service: Patch<String>,
    static_address: Patch<PppoeStaticAddress>,
    username: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl PppoeConfigBuilder {
    pub fn access_concentrator(mut self, value: Patch<String>) -> Self {
        self.access_concentrator = value;
        self
    }
    pub fn authentication(mut self, value: Patch<PppoeConfigAuthentication>) -> Self {
        self.authentication = value;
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
    pub fn passive(mut self, value: Patch<PppoePassive>) -> Self {
        self.passive = value;
        self
    }
    pub fn password(mut self, value: String) -> Self {
        self.password = Some(value);
        self
    }
    pub fn service(mut self, value: Patch<String>) -> Self {
        self.service = value;
        self
    }
    pub fn static_address(mut self, value: Patch<PppoeStaticAddress>) -> Self {
        self.static_address = value;
        self
    }
    pub fn username(mut self, value: String) -> Self {
        self.username = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PppoeConfig> {
        Ok(PppoeConfig {
            access_concentrator: self.access_concentrator,
            authentication: self.authentication,
            default_route_metric: self.default_route_metric,
            enable: self.enable,
            passive: self.passive,
            password: self
                .password
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            service: self.service,
            static_address: self.static_address,
            username: self
                .username
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for PppoeConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PppoeConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for PppoeConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PppoeConfig([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ethernet_interface.PppoePassive`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PppoePassive {
    #[serde(rename = "enable", default)]
    pub enable: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PppoePassive {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["enable"];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PppoePassive {
    pub fn builder() -> PppoePassiveBuilder {
        <PppoePassiveBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct PppoePassiveBuilder {
    enable: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl PppoePassiveBuilder {
    pub fn enable(mut self, value: Optional<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PppoePassive> {
        Ok(PppoePassive {
            enable: self.enable,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for PppoePassiveBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PppoePassiveBuilder([REDACTED])")
    }
}
impl fmt::Debug for PppoePassive {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PppoePassive([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ethernet_interface.PppoeStaticAddress`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PppoeStaticAddress {
    #[serde(rename = "ip")]
    pub ip: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PppoeStaticAddress {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ip"];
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
        map.serialize_entry("ip", &self.ip)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PppoeStaticAddress {
    pub fn builder() -> PppoeStaticAddressBuilder {
        <PppoeStaticAddressBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct PppoeStaticAddressBuilder {
    ip: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl PppoeStaticAddressBuilder {
    pub fn ip(mut self, value: String) -> Self {
        self.ip = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PppoeStaticAddress> {
        Ok(PppoeStaticAddress {
            ip: self
                .ip
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for PppoeStaticAddressBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PppoeStaticAddressBuilder([REDACTED])")
    }
}
impl fmt::Debug for PppoeStaticAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PppoeStaticAddress([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ethernet_interface.SendHostname`).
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

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ethernet_interface.StaticIpEntry`).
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

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ethernet_interface.EthernetInterfaceBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct EthernetInterfaceBaseModel {
    #[serde(rename = "comment", default)]
    pub comment: Patch<String>,
    #[serde(rename = "default_value", default)]
    pub default_value: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "layer2", default)]
    pub layer2: Patch<EthernetLayer2>,
    #[serde(rename = "layer3", default)]
    pub layer3: Patch<EthernetLayer3>,
    #[serde(rename = "link_duplex", default)]
    pub link_duplex: Patch<String>,
    #[serde(rename = "link_speed", default)]
    pub link_speed: Patch<String>,
    #[serde(rename = "link_state", default)]
    pub link_state: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "poe", default)]
    pub poe: Patch<PoeConfig>,
    #[serde(rename = "slot", default)]
    pub slot: Patch<i64>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "tap", default)]
    pub tap: Patch<EthernetTap>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for EthernetInterfaceBaseModel {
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
            "link_duplex",
            "link_speed",
            "link_state",
            "name",
            "poe",
            "slot",
            "snippet",
            "tap",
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
        if !self.link_duplex.is_unset() {
            map.serialize_entry("link_duplex", &self.link_duplex)?;
        }
        if !self.link_speed.is_unset() {
            map.serialize_entry("link_speed", &self.link_speed)?;
        }
        if !self.link_state.is_unset() {
            map.serialize_entry("link_state", &self.link_state)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.poe.is_unset() {
            map.serialize_entry("poe", &self.poe)?;
        }
        if !self.slot.is_unset() {
            map.serialize_entry("slot", &self.slot)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.tap.is_unset() {
            map.serialize_entry("tap", &self.tap)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl EthernetInterfaceBaseModel {
    pub fn builder() -> EthernetInterfaceBaseModelBuilder {
        <EthernetInterfaceBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct EthernetInterfaceBaseModelBuilder {
    comment: Patch<String>,
    default_value: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    layer2: Patch<EthernetLayer2>,
    layer3: Patch<EthernetLayer3>,
    link_duplex: Patch<String>,
    link_speed: Patch<String>,
    link_state: Patch<String>,
    name: Option<String>,
    poe: Patch<PoeConfig>,
    slot: Patch<i64>,
    snippet: Patch<String>,
    tap: Patch<EthernetTap>,
    extensions: Extensions<JsonValue>,
}
impl EthernetInterfaceBaseModelBuilder {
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
    pub fn layer2(mut self, value: Patch<EthernetLayer2>) -> Self {
        self.layer2 = value;
        self
    }
    pub fn layer3(mut self, value: Patch<EthernetLayer3>) -> Self {
        self.layer3 = value;
        self
    }
    pub fn link_duplex(mut self, value: Patch<String>) -> Self {
        self.link_duplex = value;
        self
    }
    pub fn link_speed(mut self, value: Patch<String>) -> Self {
        self.link_speed = value;
        self
    }
    pub fn link_state(mut self, value: Patch<String>) -> Self {
        self.link_state = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn poe(mut self, value: Patch<PoeConfig>) -> Self {
        self.poe = value;
        self
    }
    pub fn slot(mut self, value: Patch<i64>) -> Self {
        self.slot = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn tap(mut self, value: Patch<EthernetTap>) -> Self {
        self.tap = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<EthernetInterfaceBaseModel> {
        Ok(EthernetInterfaceBaseModel {
            comment: self.comment,
            default_value: self.default_value,
            device: self.device,
            folder: self.folder,
            layer2: self.layer2,
            layer3: self.layer3,
            link_duplex: self.link_duplex,
            link_speed: self.link_speed,
            link_state: self.link_state,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            poe: self.poe,
            slot: self.slot,
            snippet: self.snippet,
            tap: self.tap,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for EthernetInterfaceBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EthernetInterfaceBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for EthernetInterfaceBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EthernetInterfaceBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ethernet_interface.EthernetInterfaceCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct EthernetInterfaceCreateModel {
    #[serde(rename = "comment", default)]
    pub comment: Patch<String>,
    #[serde(rename = "default_value", default)]
    pub default_value: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "layer2", default)]
    pub layer2: Patch<EthernetLayer2>,
    #[serde(rename = "layer3", default)]
    pub layer3: Patch<EthernetLayer3>,
    #[serde(rename = "link_duplex", default)]
    pub link_duplex: Patch<String>,
    #[serde(rename = "link_speed", default)]
    pub link_speed: Patch<String>,
    #[serde(rename = "link_state", default)]
    pub link_state: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "poe", default)]
    pub poe: Patch<PoeConfig>,
    #[serde(rename = "slot", default)]
    pub slot: Patch<i64>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "tap", default)]
    pub tap: Patch<EthernetTap>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for EthernetInterfaceCreateModel {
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
            "link_duplex",
            "link_speed",
            "link_state",
            "name",
            "poe",
            "slot",
            "snippet",
            "tap",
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
        if !self.link_duplex.is_unset() {
            map.serialize_entry("link_duplex", &self.link_duplex)?;
        }
        if !self.link_speed.is_unset() {
            map.serialize_entry("link_speed", &self.link_speed)?;
        }
        if !self.link_state.is_unset() {
            map.serialize_entry("link_state", &self.link_state)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.poe.is_unset() {
            map.serialize_entry("poe", &self.poe)?;
        }
        if !self.slot.is_unset() {
            map.serialize_entry("slot", &self.slot)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.tap.is_unset() {
            map.serialize_entry("tap", &self.tap)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl EthernetInterfaceCreateModel {
    pub fn builder() -> EthernetInterfaceCreateModelBuilder {
        <EthernetInterfaceCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct EthernetInterfaceCreateModelBuilder {
    comment: Patch<String>,
    default_value: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    layer2: Patch<EthernetLayer2>,
    layer3: Patch<EthernetLayer3>,
    link_duplex: Patch<String>,
    link_speed: Patch<String>,
    link_state: Patch<String>,
    name: Option<String>,
    poe: Patch<PoeConfig>,
    slot: Patch<i64>,
    snippet: Patch<String>,
    tap: Patch<EthernetTap>,
    extensions: Extensions<JsonValue>,
}
impl EthernetInterfaceCreateModelBuilder {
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
    pub fn layer2(mut self, value: Patch<EthernetLayer2>) -> Self {
        self.layer2 = value;
        self
    }
    pub fn layer3(mut self, value: Patch<EthernetLayer3>) -> Self {
        self.layer3 = value;
        self
    }
    pub fn link_duplex(mut self, value: Patch<String>) -> Self {
        self.link_duplex = value;
        self
    }
    pub fn link_speed(mut self, value: Patch<String>) -> Self {
        self.link_speed = value;
        self
    }
    pub fn link_state(mut self, value: Patch<String>) -> Self {
        self.link_state = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn poe(mut self, value: Patch<PoeConfig>) -> Self {
        self.poe = value;
        self
    }
    pub fn slot(mut self, value: Patch<i64>) -> Self {
        self.slot = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn tap(mut self, value: Patch<EthernetTap>) -> Self {
        self.tap = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<EthernetInterfaceCreateModel> {
        Ok(EthernetInterfaceCreateModel {
            comment: self.comment,
            default_value: self.default_value,
            device: self.device,
            folder: self.folder,
            layer2: self.layer2,
            layer3: self.layer3,
            link_duplex: self.link_duplex,
            link_speed: self.link_speed,
            link_state: self.link_state,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            poe: self.poe,
            slot: self.slot,
            snippet: self.snippet,
            tap: self.tap,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for EthernetInterfaceCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EthernetInterfaceCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for EthernetInterfaceCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EthernetInterfaceCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ethernet_interface.EthernetInterfaceResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct EthernetInterfaceResponseModel {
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
    pub layer2: Patch<EthernetLayer2>,
    #[serde(rename = "layer3", default)]
    pub layer3: Patch<EthernetLayer3>,
    #[serde(rename = "link_duplex", default)]
    pub link_duplex: Patch<String>,
    #[serde(rename = "link_speed", default)]
    pub link_speed: Patch<String>,
    #[serde(rename = "link_state", default)]
    pub link_state: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "poe", default)]
    pub poe: Patch<PoeConfig>,
    #[serde(rename = "slot", default)]
    pub slot: Patch<i64>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "tap", default)]
    pub tap: Patch<EthernetTap>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for EthernetInterfaceResponseModel {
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
            "link_duplex",
            "link_speed",
            "link_state",
            "name",
            "poe",
            "slot",
            "snippet",
            "tap",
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
        if !self.link_duplex.is_unset() {
            map.serialize_entry("link_duplex", &self.link_duplex)?;
        }
        if !self.link_speed.is_unset() {
            map.serialize_entry("link_speed", &self.link_speed)?;
        }
        if !self.link_state.is_unset() {
            map.serialize_entry("link_state", &self.link_state)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.poe.is_unset() {
            map.serialize_entry("poe", &self.poe)?;
        }
        if !self.slot.is_unset() {
            map.serialize_entry("slot", &self.slot)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.tap.is_unset() {
            map.serialize_entry("tap", &self.tap)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl EthernetInterfaceResponseModel {
    pub fn builder() -> EthernetInterfaceResponseModelBuilder {
        <EthernetInterfaceResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct EthernetInterfaceResponseModelBuilder {
    comment: Patch<String>,
    default_value: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    layer2: Patch<EthernetLayer2>,
    layer3: Patch<EthernetLayer3>,
    link_duplex: Patch<String>,
    link_speed: Patch<String>,
    link_state: Patch<String>,
    name: Option<String>,
    poe: Patch<PoeConfig>,
    slot: Patch<i64>,
    snippet: Patch<String>,
    tap: Patch<EthernetTap>,
    extensions: Extensions<JsonValue>,
}
impl EthernetInterfaceResponseModelBuilder {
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
    pub fn layer2(mut self, value: Patch<EthernetLayer2>) -> Self {
        self.layer2 = value;
        self
    }
    pub fn layer3(mut self, value: Patch<EthernetLayer3>) -> Self {
        self.layer3 = value;
        self
    }
    pub fn link_duplex(mut self, value: Patch<String>) -> Self {
        self.link_duplex = value;
        self
    }
    pub fn link_speed(mut self, value: Patch<String>) -> Self {
        self.link_speed = value;
        self
    }
    pub fn link_state(mut self, value: Patch<String>) -> Self {
        self.link_state = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn poe(mut self, value: Patch<PoeConfig>) -> Self {
        self.poe = value;
        self
    }
    pub fn slot(mut self, value: Patch<i64>) -> Self {
        self.slot = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn tap(mut self, value: Patch<EthernetTap>) -> Self {
        self.tap = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<EthernetInterfaceResponseModel> {
        Ok(EthernetInterfaceResponseModel {
            comment: self.comment,
            default_value: self.default_value,
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            layer2: self.layer2,
            layer3: self.layer3,
            link_duplex: self.link_duplex,
            link_speed: self.link_speed,
            link_state: self.link_state,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            poe: self.poe,
            slot: self.slot,
            snippet: self.snippet,
            tap: self.tap,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for EthernetInterfaceResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EthernetInterfaceResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for EthernetInterfaceResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EthernetInterfaceResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ethernet_interface.EthernetInterfaceUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct EthernetInterfaceUpdateModel {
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
    pub layer2: Patch<EthernetLayer2>,
    #[serde(rename = "layer3", default)]
    pub layer3: Patch<EthernetLayer3>,
    #[serde(rename = "link_duplex", default)]
    pub link_duplex: Patch<String>,
    #[serde(rename = "link_speed", default)]
    pub link_speed: Patch<String>,
    #[serde(rename = "link_state", default)]
    pub link_state: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "poe", default)]
    pub poe: Patch<PoeConfig>,
    #[serde(rename = "slot", default)]
    pub slot: Patch<i64>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "tap", default)]
    pub tap: Patch<EthernetTap>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for EthernetInterfaceUpdateModel {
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
            "link_duplex",
            "link_speed",
            "link_state",
            "name",
            "poe",
            "slot",
            "snippet",
            "tap",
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
        if !self.link_duplex.is_unset() {
            map.serialize_entry("link_duplex", &self.link_duplex)?;
        }
        if !self.link_speed.is_unset() {
            map.serialize_entry("link_speed", &self.link_speed)?;
        }
        if !self.link_state.is_unset() {
            map.serialize_entry("link_state", &self.link_state)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.poe.is_unset() {
            map.serialize_entry("poe", &self.poe)?;
        }
        if !self.slot.is_unset() {
            map.serialize_entry("slot", &self.slot)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.tap.is_unset() {
            map.serialize_entry("tap", &self.tap)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl EthernetInterfaceUpdateModel {
    pub fn builder() -> EthernetInterfaceUpdateModelBuilder {
        <EthernetInterfaceUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct EthernetInterfaceUpdateModelBuilder {
    comment: Patch<String>,
    default_value: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    layer2: Patch<EthernetLayer2>,
    layer3: Patch<EthernetLayer3>,
    link_duplex: Patch<String>,
    link_speed: Patch<String>,
    link_state: Patch<String>,
    name: Option<String>,
    poe: Patch<PoeConfig>,
    slot: Patch<i64>,
    snippet: Patch<String>,
    tap: Patch<EthernetTap>,
    extensions: Extensions<JsonValue>,
}
impl EthernetInterfaceUpdateModelBuilder {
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
    pub fn layer2(mut self, value: Patch<EthernetLayer2>) -> Self {
        self.layer2 = value;
        self
    }
    pub fn layer3(mut self, value: Patch<EthernetLayer3>) -> Self {
        self.layer3 = value;
        self
    }
    pub fn link_duplex(mut self, value: Patch<String>) -> Self {
        self.link_duplex = value;
        self
    }
    pub fn link_speed(mut self, value: Patch<String>) -> Self {
        self.link_speed = value;
        self
    }
    pub fn link_state(mut self, value: Patch<String>) -> Self {
        self.link_state = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn poe(mut self, value: Patch<PoeConfig>) -> Self {
        self.poe = value;
        self
    }
    pub fn slot(mut self, value: Patch<i64>) -> Self {
        self.slot = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn tap(mut self, value: Patch<EthernetTap>) -> Self {
        self.tap = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<EthernetInterfaceUpdateModel> {
        Ok(EthernetInterfaceUpdateModel {
            comment: self.comment,
            default_value: self.default_value,
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            layer2: self.layer2,
            layer3: self.layer3,
            link_duplex: self.link_duplex,
            link_speed: self.link_speed,
            link_state: self.link_state,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            poe: self.poe,
            slot: self.slot,
            snippet: self.snippet,
            tap: self.tap,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for EthernetInterfaceUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EthernetInterfaceUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for EthernetInterfaceUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EthernetInterfaceUpdateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ethernet_interface.EthernetLayer2`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct EthernetLayer2 {
    #[serde(rename = "lldp", default)]
    pub lldp: Patch<LldpConfig>,
    #[serde(rename = "vlan_tag", default)]
    pub vlan_tag: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for EthernetLayer2 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["lldp", "vlan_tag"];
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
        if !self.lldp.is_unset() {
            map.serialize_entry("lldp", &self.lldp)?;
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
impl EthernetLayer2 {
    pub fn builder() -> EthernetLayer2Builder {
        <EthernetLayer2Builder as Default>::default()
    }
}
#[derive(Default)]
pub struct EthernetLayer2Builder {
    lldp: Patch<LldpConfig>,
    vlan_tag: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl EthernetLayer2Builder {
    pub fn lldp(mut self, value: Patch<LldpConfig>) -> Self {
        self.lldp = value;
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
    pub fn build(self) -> crate::Result<EthernetLayer2> {
        Ok(EthernetLayer2 {
            lldp: self.lldp,
            vlan_tag: self.vlan_tag,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for EthernetLayer2Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EthernetLayer2Builder([REDACTED])")
    }
}
impl fmt::Debug for EthernetLayer2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EthernetLayer2([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ethernet_interface.EthernetLayer3`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct EthernetLayer3 {
    #[serde(rename = "adjust_tcp_mss", default)]
    pub adjust_tcp_mss: Patch<AdjustTcpMss>,
    #[serde(rename = "arp", default)]
    pub arp: Patch<Vec<ArpEntry>>,
    #[serde(rename = "bonjour", default)]
    pub bonjour: Patch<BonjourConfig>,
    #[serde(rename = "ddns_config", default)]
    pub ddns_config: Patch<DdnsConfig>,
    #[serde(rename = "dhcp_client", default)]
    pub dhcp_client: Patch<DhcpClient>,
    #[serde(rename = "interface_management_profile", default)]
    pub interface_management_profile: Patch<String>,
    #[serde(rename = "ip", default)]
    pub ip: Patch<Vec<StaticIpEntry>>,
    #[serde(rename = "ipv6", default)]
    pub ipv6: Patch<Ipv6ConfigExtended>,
    #[serde(rename = "lldp", default)]
    pub lldp: Patch<LldpConfig>,
    #[serde(rename = "mtu", default)]
    pub mtu: Patch<i64>,
    #[serde(rename = "ndp_proxy", default)]
    pub ndp_proxy: Patch<NdpProxyConfig>,
    #[serde(rename = "pppoe", default)]
    pub pppoe: Patch<PppoeConfig>,
    #[serde(rename = "untagged_sub_interface", default)]
    pub untagged_sub_interface: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for EthernetLayer3 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "adjust_tcp_mss",
            "arp",
            "bonjour",
            "ddns_config",
            "dhcp_client",
            "interface_management_profile",
            "ip",
            "ipv6",
            "lldp",
            "mtu",
            "ndp_proxy",
            "pppoe",
            "untagged_sub_interface",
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
        if !self.adjust_tcp_mss.is_unset() {
            map.serialize_entry("adjust_tcp_mss", &self.adjust_tcp_mss)?;
        }
        if !self.arp.is_unset() {
            map.serialize_entry("arp", &self.arp)?;
        }
        if !self.bonjour.is_unset() {
            map.serialize_entry("bonjour", &self.bonjour)?;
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
        if !self.ipv6.is_unset() {
            map.serialize_entry("ipv6", &self.ipv6)?;
        }
        if !self.lldp.is_unset() {
            map.serialize_entry("lldp", &self.lldp)?;
        }
        if !self.mtu.is_unset() {
            map.serialize_entry("mtu", &self.mtu)?;
        }
        if !self.ndp_proxy.is_unset() {
            map.serialize_entry("ndp_proxy", &self.ndp_proxy)?;
        }
        if !self.pppoe.is_unset() {
            map.serialize_entry("pppoe", &self.pppoe)?;
        }
        if !self.untagged_sub_interface.is_unset() {
            map.serialize_entry("untagged_sub_interface", &self.untagged_sub_interface)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl EthernetLayer3 {
    pub fn builder() -> EthernetLayer3Builder {
        <EthernetLayer3Builder as Default>::default()
    }
}
#[derive(Default)]
pub struct EthernetLayer3Builder {
    adjust_tcp_mss: Patch<AdjustTcpMss>,
    arp: Patch<Vec<ArpEntry>>,
    bonjour: Patch<BonjourConfig>,
    ddns_config: Patch<DdnsConfig>,
    dhcp_client: Patch<DhcpClient>,
    interface_management_profile: Patch<String>,
    ip: Patch<Vec<StaticIpEntry>>,
    ipv6: Patch<Ipv6ConfigExtended>,
    lldp: Patch<LldpConfig>,
    mtu: Patch<i64>,
    ndp_proxy: Patch<NdpProxyConfig>,
    pppoe: Patch<PppoeConfig>,
    untagged_sub_interface: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl EthernetLayer3Builder {
    pub fn adjust_tcp_mss(mut self, value: Patch<AdjustTcpMss>) -> Self {
        self.adjust_tcp_mss = value;
        self
    }
    pub fn arp(mut self, value: Patch<Vec<ArpEntry>>) -> Self {
        self.arp = value;
        self
    }
    pub fn bonjour(mut self, value: Patch<BonjourConfig>) -> Self {
        self.bonjour = value;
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
    pub fn ipv6(mut self, value: Patch<Ipv6ConfigExtended>) -> Self {
        self.ipv6 = value;
        self
    }
    pub fn lldp(mut self, value: Patch<LldpConfig>) -> Self {
        self.lldp = value;
        self
    }
    pub fn mtu(mut self, value: Patch<i64>) -> Self {
        self.mtu = value;
        self
    }
    pub fn ndp_proxy(mut self, value: Patch<NdpProxyConfig>) -> Self {
        self.ndp_proxy = value;
        self
    }
    pub fn pppoe(mut self, value: Patch<PppoeConfig>) -> Self {
        self.pppoe = value;
        self
    }
    pub fn untagged_sub_interface(mut self, value: Patch<bool>) -> Self {
        self.untagged_sub_interface = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<EthernetLayer3> {
        Ok(EthernetLayer3 {
            adjust_tcp_mss: self.adjust_tcp_mss,
            arp: self.arp,
            bonjour: self.bonjour,
            ddns_config: self.ddns_config,
            dhcp_client: self.dhcp_client,
            interface_management_profile: self.interface_management_profile,
            ip: self.ip,
            ipv6: self.ipv6,
            lldp: self.lldp,
            mtu: self.mtu,
            ndp_proxy: self.ndp_proxy,
            pppoe: self.pppoe,
            untagged_sub_interface: self.untagged_sub_interface,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for EthernetLayer3Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EthernetLayer3Builder([REDACTED])")
    }
}
impl fmt::Debug for EthernetLayer3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EthernetLayer3([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ethernet_interface.EthernetTap`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct EthernetTap {
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for EthernetTap {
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
impl EthernetTap {
    pub fn builder() -> EthernetTapBuilder {
        <EthernetTapBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct EthernetTapBuilder {
    extensions: Extensions<JsonValue>,
}
impl EthernetTapBuilder {
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<EthernetTap> {
        Ok(EthernetTap {
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for EthernetTapBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EthernetTapBuilder([REDACTED])")
    }
}
impl fmt::Debug for EthernetTap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EthernetTap([REDACTED])")
    }
}
