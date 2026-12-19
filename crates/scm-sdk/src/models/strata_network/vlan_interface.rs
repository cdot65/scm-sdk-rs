//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.network.vlan_interface`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.vlan_interface.ArpEntryWithInterface`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ArpEntryWithInterface {
    #[serde(rename = "hw_address", default)]
    pub hw_address: Patch<String>,
    #[serde(rename = "interface", default)]
    pub interface: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ArpEntryWithInterface {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["hw_address", "interface", "name"];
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
        if !self.interface.is_unset() {
            map.serialize_entry("interface", &self.interface)?;
        }
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ArpEntryWithInterface {
    pub fn builder() -> ArpEntryWithInterfaceBuilder {
        <ArpEntryWithInterfaceBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ArpEntryWithInterfaceBuilder {
    hw_address: Patch<String>,
    interface: Patch<String>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ArpEntryWithInterfaceBuilder {
    pub fn hw_address(mut self, value: Patch<String>) -> Self {
        self.hw_address = value;
        self
    }
    pub fn interface(mut self, value: Patch<String>) -> Self {
        self.interface = value;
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
    pub fn build(self) -> crate::Result<ArpEntryWithInterface> {
        Ok(ArpEntryWithInterface {
            hw_address: self.hw_address,
            interface: self.interface,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ArpEntryWithInterfaceBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ArpEntryWithInterfaceBuilder([REDACTED])")
    }
}
impl fmt::Debug for ArpEntryWithInterface {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ArpEntryWithInterface([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.vlan_interface.DdnsConfig`).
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

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.vlan_interface.DhcpClient`).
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

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.vlan_interface.SendHostname`).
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

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.vlan_interface.StaticIpEntry`).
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

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.vlan_interface.VlanInterfaceBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct VlanInterfaceBaseModel {
    #[serde(rename = "arp", default)]
    pub arp: Patch<Vec<ArpEntryWithInterface>>,
    #[serde(rename = "comment", default)]
    pub comment: Patch<String>,
    #[serde(rename = "ddns_config", default)]
    pub ddns_config: Patch<DdnsConfig>,
    #[serde(rename = "default_value", default)]
    pub default_value: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "dhcp_client", default)]
    pub dhcp_client: Patch<DhcpClient>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "interface_management_profile", default)]
    pub interface_management_profile: Patch<String>,
    #[serde(rename = "ip", default)]
    pub ip: Patch<Vec<StaticIpEntry>>,
    #[serde(rename = "mtu", default)]
    pub mtu: Patch<i64>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "vlan_tag", default)]
    pub vlan_tag: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for VlanInterfaceBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "arp",
            "comment",
            "ddns_config",
            "default_value",
            "device",
            "dhcp_client",
            "folder",
            "interface_management_profile",
            "ip",
            "mtu",
            "name",
            "snippet",
            "vlan_tag",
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
        if !self.comment.is_unset() {
            map.serialize_entry("comment", &self.comment)?;
        }
        if !self.ddns_config.is_unset() {
            map.serialize_entry("ddns_config", &self.ddns_config)?;
        }
        if !self.default_value.is_unset() {
            map.serialize_entry("default_value", &self.default_value)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.dhcp_client.is_unset() {
            map.serialize_entry("dhcp_client", &self.dhcp_client)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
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
        if !self.mtu.is_unset() {
            map.serialize_entry("mtu", &self.mtu)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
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
impl VlanInterfaceBaseModel {
    pub fn builder() -> VlanInterfaceBaseModelBuilder {
        <VlanInterfaceBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct VlanInterfaceBaseModelBuilder {
    arp: Patch<Vec<ArpEntryWithInterface>>,
    comment: Patch<String>,
    ddns_config: Patch<DdnsConfig>,
    default_value: Patch<String>,
    device: Patch<String>,
    dhcp_client: Patch<DhcpClient>,
    folder: Patch<String>,
    interface_management_profile: Patch<String>,
    ip: Patch<Vec<StaticIpEntry>>,
    mtu: Patch<i64>,
    name: Option<String>,
    snippet: Patch<String>,
    vlan_tag: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl VlanInterfaceBaseModelBuilder {
    pub fn arp(mut self, value: Patch<Vec<ArpEntryWithInterface>>) -> Self {
        self.arp = value;
        self
    }
    pub fn comment(mut self, value: Patch<String>) -> Self {
        self.comment = value;
        self
    }
    pub fn ddns_config(mut self, value: Patch<DdnsConfig>) -> Self {
        self.ddns_config = value;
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
    pub fn dhcp_client(mut self, value: Patch<DhcpClient>) -> Self {
        self.dhcp_client = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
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
    pub fn mtu(mut self, value: Patch<i64>) -> Self {
        self.mtu = value;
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
    pub fn vlan_tag(mut self, value: Patch<String>) -> Self {
        self.vlan_tag = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<VlanInterfaceBaseModel> {
        Ok(VlanInterfaceBaseModel {
            arp: self.arp,
            comment: self.comment,
            ddns_config: self.ddns_config,
            default_value: self.default_value,
            device: self.device,
            dhcp_client: self.dhcp_client,
            folder: self.folder,
            interface_management_profile: self.interface_management_profile,
            ip: self.ip,
            mtu: self.mtu,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            vlan_tag: self.vlan_tag,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for VlanInterfaceBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("VlanInterfaceBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for VlanInterfaceBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("VlanInterfaceBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.vlan_interface.VlanInterfaceCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct VlanInterfaceCreateModel {
    #[serde(rename = "arp", default)]
    pub arp: Patch<Vec<ArpEntryWithInterface>>,
    #[serde(rename = "comment", default)]
    pub comment: Patch<String>,
    #[serde(rename = "ddns_config", default)]
    pub ddns_config: Patch<DdnsConfig>,
    #[serde(rename = "default_value", default)]
    pub default_value: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "dhcp_client", default)]
    pub dhcp_client: Patch<DhcpClient>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "interface_management_profile", default)]
    pub interface_management_profile: Patch<String>,
    #[serde(rename = "ip", default)]
    pub ip: Patch<Vec<StaticIpEntry>>,
    #[serde(rename = "mtu", default)]
    pub mtu: Patch<i64>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "vlan_tag", default)]
    pub vlan_tag: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for VlanInterfaceCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "arp",
            "comment",
            "ddns_config",
            "default_value",
            "device",
            "dhcp_client",
            "folder",
            "interface_management_profile",
            "ip",
            "mtu",
            "name",
            "snippet",
            "vlan_tag",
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
        if !self.comment.is_unset() {
            map.serialize_entry("comment", &self.comment)?;
        }
        if !self.ddns_config.is_unset() {
            map.serialize_entry("ddns_config", &self.ddns_config)?;
        }
        if !self.default_value.is_unset() {
            map.serialize_entry("default_value", &self.default_value)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.dhcp_client.is_unset() {
            map.serialize_entry("dhcp_client", &self.dhcp_client)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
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
        if !self.mtu.is_unset() {
            map.serialize_entry("mtu", &self.mtu)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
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
impl VlanInterfaceCreateModel {
    pub fn builder() -> VlanInterfaceCreateModelBuilder {
        <VlanInterfaceCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct VlanInterfaceCreateModelBuilder {
    arp: Patch<Vec<ArpEntryWithInterface>>,
    comment: Patch<String>,
    ddns_config: Patch<DdnsConfig>,
    default_value: Patch<String>,
    device: Patch<String>,
    dhcp_client: Patch<DhcpClient>,
    folder: Patch<String>,
    interface_management_profile: Patch<String>,
    ip: Patch<Vec<StaticIpEntry>>,
    mtu: Patch<i64>,
    name: Option<String>,
    snippet: Patch<String>,
    vlan_tag: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl VlanInterfaceCreateModelBuilder {
    pub fn arp(mut self, value: Patch<Vec<ArpEntryWithInterface>>) -> Self {
        self.arp = value;
        self
    }
    pub fn comment(mut self, value: Patch<String>) -> Self {
        self.comment = value;
        self
    }
    pub fn ddns_config(mut self, value: Patch<DdnsConfig>) -> Self {
        self.ddns_config = value;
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
    pub fn dhcp_client(mut self, value: Patch<DhcpClient>) -> Self {
        self.dhcp_client = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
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
    pub fn mtu(mut self, value: Patch<i64>) -> Self {
        self.mtu = value;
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
    pub fn vlan_tag(mut self, value: Patch<String>) -> Self {
        self.vlan_tag = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<VlanInterfaceCreateModel> {
        Ok(VlanInterfaceCreateModel {
            arp: self.arp,
            comment: self.comment,
            ddns_config: self.ddns_config,
            default_value: self.default_value,
            device: self.device,
            dhcp_client: self.dhcp_client,
            folder: self.folder,
            interface_management_profile: self.interface_management_profile,
            ip: self.ip,
            mtu: self.mtu,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            vlan_tag: self.vlan_tag,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for VlanInterfaceCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("VlanInterfaceCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for VlanInterfaceCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("VlanInterfaceCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.vlan_interface.VlanInterfaceResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct VlanInterfaceResponseModel {
    #[serde(rename = "arp", default)]
    pub arp: Patch<Vec<ArpEntryWithInterface>>,
    #[serde(rename = "comment", default)]
    pub comment: Patch<String>,
    #[serde(rename = "ddns_config", default)]
    pub ddns_config: Patch<DdnsConfig>,
    #[serde(rename = "default_value", default)]
    pub default_value: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "dhcp_client", default)]
    pub dhcp_client: Patch<DhcpClient>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "interface_management_profile", default)]
    pub interface_management_profile: Patch<String>,
    #[serde(rename = "ip", default)]
    pub ip: Patch<Vec<StaticIpEntry>>,
    #[serde(rename = "mtu", default)]
    pub mtu: Patch<i64>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "vlan_tag", default)]
    pub vlan_tag: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for VlanInterfaceResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "arp",
            "comment",
            "ddns_config",
            "default_value",
            "device",
            "dhcp_client",
            "folder",
            "id",
            "interface_management_profile",
            "ip",
            "mtu",
            "name",
            "snippet",
            "vlan_tag",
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
        if !self.comment.is_unset() {
            map.serialize_entry("comment", &self.comment)?;
        }
        if !self.ddns_config.is_unset() {
            map.serialize_entry("ddns_config", &self.ddns_config)?;
        }
        if !self.default_value.is_unset() {
            map.serialize_entry("default_value", &self.default_value)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.dhcp_client.is_unset() {
            map.serialize_entry("dhcp_client", &self.dhcp_client)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.interface_management_profile.is_unset() {
            map.serialize_entry(
                "interface_management_profile",
                &self.interface_management_profile,
            )?;
        }
        if !self.ip.is_unset() {
            map.serialize_entry("ip", &self.ip)?;
        }
        if !self.mtu.is_unset() {
            map.serialize_entry("mtu", &self.mtu)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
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
impl VlanInterfaceResponseModel {
    pub fn builder() -> VlanInterfaceResponseModelBuilder {
        <VlanInterfaceResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct VlanInterfaceResponseModelBuilder {
    arp: Patch<Vec<ArpEntryWithInterface>>,
    comment: Patch<String>,
    ddns_config: Patch<DdnsConfig>,
    default_value: Patch<String>,
    device: Patch<String>,
    dhcp_client: Patch<DhcpClient>,
    folder: Patch<String>,
    id: Option<String>,
    interface_management_profile: Patch<String>,
    ip: Patch<Vec<StaticIpEntry>>,
    mtu: Patch<i64>,
    name: Option<String>,
    snippet: Patch<String>,
    vlan_tag: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl VlanInterfaceResponseModelBuilder {
    pub fn arp(mut self, value: Patch<Vec<ArpEntryWithInterface>>) -> Self {
        self.arp = value;
        self
    }
    pub fn comment(mut self, value: Patch<String>) -> Self {
        self.comment = value;
        self
    }
    pub fn ddns_config(mut self, value: Patch<DdnsConfig>) -> Self {
        self.ddns_config = value;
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
    pub fn dhcp_client(mut self, value: Patch<DhcpClient>) -> Self {
        self.dhcp_client = value;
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
    pub fn interface_management_profile(mut self, value: Patch<String>) -> Self {
        self.interface_management_profile = value;
        self
    }
    pub fn ip(mut self, value: Patch<Vec<StaticIpEntry>>) -> Self {
        self.ip = value;
        self
    }
    pub fn mtu(mut self, value: Patch<i64>) -> Self {
        self.mtu = value;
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
    pub fn vlan_tag(mut self, value: Patch<String>) -> Self {
        self.vlan_tag = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<VlanInterfaceResponseModel> {
        Ok(VlanInterfaceResponseModel {
            arp: self.arp,
            comment: self.comment,
            ddns_config: self.ddns_config,
            default_value: self.default_value,
            device: self.device,
            dhcp_client: self.dhcp_client,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            interface_management_profile: self.interface_management_profile,
            ip: self.ip,
            mtu: self.mtu,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            vlan_tag: self.vlan_tag,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for VlanInterfaceResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("VlanInterfaceResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for VlanInterfaceResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("VlanInterfaceResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.vlan_interface.VlanInterfaceUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct VlanInterfaceUpdateModel {
    #[serde(rename = "arp", default)]
    pub arp: Patch<Vec<ArpEntryWithInterface>>,
    #[serde(rename = "comment", default)]
    pub comment: Patch<String>,
    #[serde(rename = "ddns_config", default)]
    pub ddns_config: Patch<DdnsConfig>,
    #[serde(rename = "default_value", default)]
    pub default_value: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "dhcp_client", default)]
    pub dhcp_client: Patch<DhcpClient>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "interface_management_profile", default)]
    pub interface_management_profile: Patch<String>,
    #[serde(rename = "ip", default)]
    pub ip: Patch<Vec<StaticIpEntry>>,
    #[serde(rename = "mtu", default)]
    pub mtu: Patch<i64>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "vlan_tag", default)]
    pub vlan_tag: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for VlanInterfaceUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "arp",
            "comment",
            "ddns_config",
            "default_value",
            "device",
            "dhcp_client",
            "folder",
            "id",
            "interface_management_profile",
            "ip",
            "mtu",
            "name",
            "snippet",
            "vlan_tag",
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
        if !self.comment.is_unset() {
            map.serialize_entry("comment", &self.comment)?;
        }
        if !self.ddns_config.is_unset() {
            map.serialize_entry("ddns_config", &self.ddns_config)?;
        }
        if !self.default_value.is_unset() {
            map.serialize_entry("default_value", &self.default_value)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.dhcp_client.is_unset() {
            map.serialize_entry("dhcp_client", &self.dhcp_client)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.interface_management_profile.is_unset() {
            map.serialize_entry(
                "interface_management_profile",
                &self.interface_management_profile,
            )?;
        }
        if !self.ip.is_unset() {
            map.serialize_entry("ip", &self.ip)?;
        }
        if !self.mtu.is_unset() {
            map.serialize_entry("mtu", &self.mtu)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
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
impl VlanInterfaceUpdateModel {
    pub fn builder() -> VlanInterfaceUpdateModelBuilder {
        <VlanInterfaceUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct VlanInterfaceUpdateModelBuilder {
    arp: Patch<Vec<ArpEntryWithInterface>>,
    comment: Patch<String>,
    ddns_config: Patch<DdnsConfig>,
    default_value: Patch<String>,
    device: Patch<String>,
    dhcp_client: Patch<DhcpClient>,
    folder: Patch<String>,
    id: Option<String>,
    interface_management_profile: Patch<String>,
    ip: Patch<Vec<StaticIpEntry>>,
    mtu: Patch<i64>,
    name: Option<String>,
    snippet: Patch<String>,
    vlan_tag: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl VlanInterfaceUpdateModelBuilder {
    pub fn arp(mut self, value: Patch<Vec<ArpEntryWithInterface>>) -> Self {
        self.arp = value;
        self
    }
    pub fn comment(mut self, value: Patch<String>) -> Self {
        self.comment = value;
        self
    }
    pub fn ddns_config(mut self, value: Patch<DdnsConfig>) -> Self {
        self.ddns_config = value;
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
    pub fn dhcp_client(mut self, value: Patch<DhcpClient>) -> Self {
        self.dhcp_client = value;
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
    pub fn interface_management_profile(mut self, value: Patch<String>) -> Self {
        self.interface_management_profile = value;
        self
    }
    pub fn ip(mut self, value: Patch<Vec<StaticIpEntry>>) -> Self {
        self.ip = value;
        self
    }
    pub fn mtu(mut self, value: Patch<i64>) -> Self {
        self.mtu = value;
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
    pub fn vlan_tag(mut self, value: Patch<String>) -> Self {
        self.vlan_tag = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<VlanInterfaceUpdateModel> {
        Ok(VlanInterfaceUpdateModel {
            arp: self.arp,
            comment: self.comment,
            ddns_config: self.ddns_config,
            default_value: self.default_value,
            device: self.device,
            dhcp_client: self.dhcp_client,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            interface_management_profile: self.interface_management_profile,
            ip: self.ip,
            mtu: self.mtu,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            vlan_tag: self.vlan_tag,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for VlanInterfaceUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("VlanInterfaceUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for VlanInterfaceUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("VlanInterfaceUpdateModel([REDACTED])")
    }
}
