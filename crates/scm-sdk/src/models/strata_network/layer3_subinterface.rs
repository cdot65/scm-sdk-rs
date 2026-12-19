//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.network.layer3_subinterface`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.layer3_subinterface.ArpEntry`).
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

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.layer3_subinterface.DdnsConfig`).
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

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.layer3_subinterface.DhcpClient`).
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

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.layer3_subinterface.SendHostname`).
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

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.layer3_subinterface.StaticIpEntry`).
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

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.layer3_subinterface.Layer3SubinterfaceBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct Layer3SubinterfaceBaseModel {
    #[serde(rename = "arp", default)]
    pub arp: Patch<Vec<ArpEntry>>,
    #[serde(rename = "comment", default)]
    pub comment: Patch<String>,
    #[serde(rename = "ddns_config", default)]
    pub ddns_config: Patch<DdnsConfig>,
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
    #[serde(rename = "parent_interface", default)]
    pub parent_interface: Patch<String>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "tag", default)]
    pub tag: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for Layer3SubinterfaceBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "arp",
            "comment",
            "ddns_config",
            "device",
            "dhcp_client",
            "folder",
            "interface_management_profile",
            "ip",
            "mtu",
            "name",
            "parent_interface",
            "snippet",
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
        if !self.arp.is_unset() {
            map.serialize_entry("arp", &self.arp)?;
        }
        if !self.comment.is_unset() {
            map.serialize_entry("comment", &self.comment)?;
        }
        if !self.ddns_config.is_unset() {
            map.serialize_entry("ddns_config", &self.ddns_config)?;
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
        if !self.parent_interface.is_unset() {
            map.serialize_entry("parent_interface", &self.parent_interface)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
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
impl Layer3SubinterfaceBaseModel {
    pub fn builder() -> Layer3SubinterfaceBaseModelBuilder {
        <Layer3SubinterfaceBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct Layer3SubinterfaceBaseModelBuilder {
    arp: Patch<Vec<ArpEntry>>,
    comment: Patch<String>,
    ddns_config: Patch<DdnsConfig>,
    device: Patch<String>,
    dhcp_client: Patch<DhcpClient>,
    folder: Patch<String>,
    interface_management_profile: Patch<String>,
    ip: Patch<Vec<StaticIpEntry>>,
    mtu: Patch<i64>,
    name: Option<String>,
    parent_interface: Patch<String>,
    snippet: Patch<String>,
    tag: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl Layer3SubinterfaceBaseModelBuilder {
    pub fn arp(mut self, value: Patch<Vec<ArpEntry>>) -> Self {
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
    pub fn parent_interface(mut self, value: Patch<String>) -> Self {
        self.parent_interface = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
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
    pub fn build(self) -> crate::Result<Layer3SubinterfaceBaseModel> {
        Ok(Layer3SubinterfaceBaseModel {
            arp: self.arp,
            comment: self.comment,
            ddns_config: self.ddns_config,
            device: self.device,
            dhcp_client: self.dhcp_client,
            folder: self.folder,
            interface_management_profile: self.interface_management_profile,
            ip: self.ip,
            mtu: self.mtu,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            parent_interface: self.parent_interface,
            snippet: self.snippet,
            tag: self.tag,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for Layer3SubinterfaceBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Layer3SubinterfaceBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for Layer3SubinterfaceBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Layer3SubinterfaceBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.layer3_subinterface.Layer3SubinterfaceCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct Layer3SubinterfaceCreateModel {
    #[serde(rename = "arp", default)]
    pub arp: Patch<Vec<ArpEntry>>,
    #[serde(rename = "comment", default)]
    pub comment: Patch<String>,
    #[serde(rename = "ddns_config", default)]
    pub ddns_config: Patch<DdnsConfig>,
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
    #[serde(rename = "parent_interface", default)]
    pub parent_interface: Patch<String>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "tag", default)]
    pub tag: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for Layer3SubinterfaceCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "arp",
            "comment",
            "ddns_config",
            "device",
            "dhcp_client",
            "folder",
            "interface_management_profile",
            "ip",
            "mtu",
            "name",
            "parent_interface",
            "snippet",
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
        if !self.arp.is_unset() {
            map.serialize_entry("arp", &self.arp)?;
        }
        if !self.comment.is_unset() {
            map.serialize_entry("comment", &self.comment)?;
        }
        if !self.ddns_config.is_unset() {
            map.serialize_entry("ddns_config", &self.ddns_config)?;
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
        if !self.parent_interface.is_unset() {
            map.serialize_entry("parent_interface", &self.parent_interface)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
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
impl Layer3SubinterfaceCreateModel {
    pub fn builder() -> Layer3SubinterfaceCreateModelBuilder {
        <Layer3SubinterfaceCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct Layer3SubinterfaceCreateModelBuilder {
    arp: Patch<Vec<ArpEntry>>,
    comment: Patch<String>,
    ddns_config: Patch<DdnsConfig>,
    device: Patch<String>,
    dhcp_client: Patch<DhcpClient>,
    folder: Patch<String>,
    interface_management_profile: Patch<String>,
    ip: Patch<Vec<StaticIpEntry>>,
    mtu: Patch<i64>,
    name: Option<String>,
    parent_interface: Patch<String>,
    snippet: Patch<String>,
    tag: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl Layer3SubinterfaceCreateModelBuilder {
    pub fn arp(mut self, value: Patch<Vec<ArpEntry>>) -> Self {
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
    pub fn parent_interface(mut self, value: Patch<String>) -> Self {
        self.parent_interface = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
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
    pub fn build(self) -> crate::Result<Layer3SubinterfaceCreateModel> {
        Ok(Layer3SubinterfaceCreateModel {
            arp: self.arp,
            comment: self.comment,
            ddns_config: self.ddns_config,
            device: self.device,
            dhcp_client: self.dhcp_client,
            folder: self.folder,
            interface_management_profile: self.interface_management_profile,
            ip: self.ip,
            mtu: self.mtu,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            parent_interface: self.parent_interface,
            snippet: self.snippet,
            tag: self.tag,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for Layer3SubinterfaceCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Layer3SubinterfaceCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for Layer3SubinterfaceCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Layer3SubinterfaceCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.layer3_subinterface.Layer3SubinterfaceResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct Layer3SubinterfaceResponseModel {
    #[serde(rename = "arp", default)]
    pub arp: Patch<Vec<ArpEntry>>,
    #[serde(rename = "comment", default)]
    pub comment: Patch<String>,
    #[serde(rename = "ddns_config", default)]
    pub ddns_config: Patch<DdnsConfig>,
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
    #[serde(rename = "parent_interface", default)]
    pub parent_interface: Patch<String>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "tag", default)]
    pub tag: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for Layer3SubinterfaceResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "arp",
            "comment",
            "ddns_config",
            "device",
            "dhcp_client",
            "folder",
            "id",
            "interface_management_profile",
            "ip",
            "mtu",
            "name",
            "parent_interface",
            "snippet",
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
        if !self.arp.is_unset() {
            map.serialize_entry("arp", &self.arp)?;
        }
        if !self.comment.is_unset() {
            map.serialize_entry("comment", &self.comment)?;
        }
        if !self.ddns_config.is_unset() {
            map.serialize_entry("ddns_config", &self.ddns_config)?;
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
        if !self.parent_interface.is_unset() {
            map.serialize_entry("parent_interface", &self.parent_interface)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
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
impl Layer3SubinterfaceResponseModel {
    pub fn builder() -> Layer3SubinterfaceResponseModelBuilder {
        <Layer3SubinterfaceResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct Layer3SubinterfaceResponseModelBuilder {
    arp: Patch<Vec<ArpEntry>>,
    comment: Patch<String>,
    ddns_config: Patch<DdnsConfig>,
    device: Patch<String>,
    dhcp_client: Patch<DhcpClient>,
    folder: Patch<String>,
    id: Option<String>,
    interface_management_profile: Patch<String>,
    ip: Patch<Vec<StaticIpEntry>>,
    mtu: Patch<i64>,
    name: Option<String>,
    parent_interface: Patch<String>,
    snippet: Patch<String>,
    tag: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl Layer3SubinterfaceResponseModelBuilder {
    pub fn arp(mut self, value: Patch<Vec<ArpEntry>>) -> Self {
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
    pub fn parent_interface(mut self, value: Patch<String>) -> Self {
        self.parent_interface = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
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
    pub fn build(self) -> crate::Result<Layer3SubinterfaceResponseModel> {
        Ok(Layer3SubinterfaceResponseModel {
            arp: self.arp,
            comment: self.comment,
            ddns_config: self.ddns_config,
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
            parent_interface: self.parent_interface,
            snippet: self.snippet,
            tag: self.tag,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for Layer3SubinterfaceResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Layer3SubinterfaceResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for Layer3SubinterfaceResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Layer3SubinterfaceResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.layer3_subinterface.Layer3SubinterfaceUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct Layer3SubinterfaceUpdateModel {
    #[serde(rename = "arp", default)]
    pub arp: Patch<Vec<ArpEntry>>,
    #[serde(rename = "comment", default)]
    pub comment: Patch<String>,
    #[serde(rename = "ddns_config", default)]
    pub ddns_config: Patch<DdnsConfig>,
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
    #[serde(rename = "parent_interface", default)]
    pub parent_interface: Patch<String>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "tag", default)]
    pub tag: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for Layer3SubinterfaceUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "arp",
            "comment",
            "ddns_config",
            "device",
            "dhcp_client",
            "folder",
            "id",
            "interface_management_profile",
            "ip",
            "mtu",
            "name",
            "parent_interface",
            "snippet",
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
        if !self.arp.is_unset() {
            map.serialize_entry("arp", &self.arp)?;
        }
        if !self.comment.is_unset() {
            map.serialize_entry("comment", &self.comment)?;
        }
        if !self.ddns_config.is_unset() {
            map.serialize_entry("ddns_config", &self.ddns_config)?;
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
        if !self.parent_interface.is_unset() {
            map.serialize_entry("parent_interface", &self.parent_interface)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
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
impl Layer3SubinterfaceUpdateModel {
    pub fn builder() -> Layer3SubinterfaceUpdateModelBuilder {
        <Layer3SubinterfaceUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct Layer3SubinterfaceUpdateModelBuilder {
    arp: Patch<Vec<ArpEntry>>,
    comment: Patch<String>,
    ddns_config: Patch<DdnsConfig>,
    device: Patch<String>,
    dhcp_client: Patch<DhcpClient>,
    folder: Patch<String>,
    id: Option<String>,
    interface_management_profile: Patch<String>,
    ip: Patch<Vec<StaticIpEntry>>,
    mtu: Patch<i64>,
    name: Option<String>,
    parent_interface: Patch<String>,
    snippet: Patch<String>,
    tag: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl Layer3SubinterfaceUpdateModelBuilder {
    pub fn arp(mut self, value: Patch<Vec<ArpEntry>>) -> Self {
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
    pub fn parent_interface(mut self, value: Patch<String>) -> Self {
        self.parent_interface = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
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
    pub fn build(self) -> crate::Result<Layer3SubinterfaceUpdateModel> {
        Ok(Layer3SubinterfaceUpdateModel {
            arp: self.arp,
            comment: self.comment,
            ddns_config: self.ddns_config,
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
            parent_interface: self.parent_interface,
            snippet: self.snippet,
            tag: self.tag,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for Layer3SubinterfaceUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Layer3SubinterfaceUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for Layer3SubinterfaceUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Layer3SubinterfaceUpdateModel([REDACTED])")
    }
}
