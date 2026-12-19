//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.mobile_agent.forwarding_profiles`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profiles.DefinitionMethod`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DefinitionMethod {
    Rules,
    PacFile,
    Unknown(String),
}
impl DefinitionMethod {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Rules => "rules",
            Self::PacFile => "pac-file",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for DefinitionMethod {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DefinitionMethod {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "rules" => Self::Rules,
            "pac-file" => Self::PacFile,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DefinitionMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DefinitionMethod([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profiles.ZtnaTrafficType`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ZtnaTrafficType {
    Dns,
    DnsAndNetworkTraffic,
    NetworkTraffic,
    Unknown(String),
}
impl ZtnaTrafficType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Dns => "dns",
            Self::DnsAndNetworkTraffic => "dns-and-network-traffic",
            Self::NetworkTraffic => "network-traffic",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for ZtnaTrafficType {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ZtnaTrafficType {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "dns" => Self::Dns,
            "dns-and-network-traffic" => Self::DnsAndNetworkTraffic,
            "network-traffic" => Self::NetworkTraffic,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ZtnaTrafficType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ZtnaTrafficType([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profiles.BasicForwardingConfig`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BasicForwardingConfig {
    #[serde(rename = "block_rule", default)]
    pub block_rule: Patch<BlockRuleBasic>,
    #[serde(rename = "forwarding_rules", default)]
    pub forwarding_rules: Patch<Vec<ForwardingRuleBasic>>,
    #[serde(rename = "pac_upload", default)]
    pub pac_upload: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BasicForwardingConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["block_rule", "forwarding_rules", "pac_upload"];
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
        if !self.block_rule.is_unset() {
            map.serialize_entry("block_rule", &self.block_rule)?;
        }
        if !self.forwarding_rules.is_unset() {
            map.serialize_entry("forwarding_rules", &self.forwarding_rules)?;
        }
        if !self.pac_upload.is_unset() {
            map.serialize_entry("pac_upload", &self.pac_upload)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BasicForwardingConfig {
    pub fn builder() -> BasicForwardingConfigBuilder {
        <BasicForwardingConfigBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BasicForwardingConfigBuilder {
    block_rule: Patch<BlockRuleBasic>,
    forwarding_rules: Patch<Vec<ForwardingRuleBasic>>,
    pac_upload: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl BasicForwardingConfigBuilder {
    pub fn block_rule(mut self, value: Patch<BlockRuleBasic>) -> Self {
        self.block_rule = value;
        self
    }
    pub fn forwarding_rules(mut self, value: Patch<Vec<ForwardingRuleBasic>>) -> Self {
        self.forwarding_rules = value;
        self
    }
    pub fn pac_upload(mut self, value: Patch<bool>) -> Self {
        self.pac_upload = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BasicForwardingConfig> {
        Ok(BasicForwardingConfig {
            block_rule: self.block_rule,
            forwarding_rules: self.forwarding_rules,
            pac_upload: self.pac_upload,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BasicForwardingConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BasicForwardingConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for BasicForwardingConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BasicForwardingConfig([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profiles.BlockRuleBasic`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BlockRuleBasic {
    #[serde(rename = "allow_tcp", default)]
    pub allow_tcp: Patch<BlockRuleBasicAllowTcp>,
    #[serde(rename = "allow_udp", default)]
    pub allow_udp: Patch<BlockRuleBasicAllowUdp>,
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BlockRuleBasic {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["allow_tcp", "allow_udp", "enable"];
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
        if !self.allow_tcp.is_unset() {
            map.serialize_entry("allow_tcp", &self.allow_tcp)?;
        }
        if !self.allow_udp.is_unset() {
            map.serialize_entry("allow_udp", &self.allow_udp)?;
        }
        if !self.enable.is_unset() {
            map.serialize_entry("enable", &self.enable)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BlockRuleBasic {
    pub fn builder() -> BlockRuleBasicBuilder {
        <BlockRuleBasicBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BlockRuleBasicBuilder {
    allow_tcp: Patch<BlockRuleBasicAllowTcp>,
    allow_udp: Patch<BlockRuleBasicAllowUdp>,
    enable: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl BlockRuleBasicBuilder {
    pub fn allow_tcp(mut self, value: Patch<BlockRuleBasicAllowTcp>) -> Self {
        self.allow_tcp = value;
        self
    }
    pub fn allow_udp(mut self, value: Patch<BlockRuleBasicAllowUdp>) -> Self {
        self.allow_udp = value;
        self
    }
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BlockRuleBasic> {
        Ok(BlockRuleBasic {
            allow_tcp: self.allow_tcp,
            allow_udp: self.allow_udp,
            enable: self.enable,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BlockRuleBasicBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BlockRuleBasicBuilder([REDACTED])")
    }
}
impl fmt::Debug for BlockRuleBasic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BlockRuleBasic([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profiles.BlockRuleBasicAllowTcp`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BlockRuleBasicAllowTcp {
    #[serde(rename = "enable_locations", default)]
    pub enable_locations: Patch<bool>,
    #[serde(rename = "locations", default)]
    pub locations: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BlockRuleBasicAllowTcp {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["enable_locations", "locations"];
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
        if !self.enable_locations.is_unset() {
            map.serialize_entry("enable_locations", &self.enable_locations)?;
        }
        if !self.locations.is_unset() {
            map.serialize_entry("locations", &self.locations)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BlockRuleBasicAllowTcp {
    pub fn builder() -> BlockRuleBasicAllowTcpBuilder {
        <BlockRuleBasicAllowTcpBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BlockRuleBasicAllowTcpBuilder {
    enable_locations: Patch<bool>,
    locations: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl BlockRuleBasicAllowTcpBuilder {
    pub fn enable_locations(mut self, value: Patch<bool>) -> Self {
        self.enable_locations = value;
        self
    }
    pub fn locations(mut self, value: Patch<Vec<String>>) -> Self {
        self.locations = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BlockRuleBasicAllowTcp> {
        Ok(BlockRuleBasicAllowTcp {
            enable_locations: self.enable_locations,
            locations: self.locations,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BlockRuleBasicAllowTcpBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BlockRuleBasicAllowTcpBuilder([REDACTED])")
    }
}
impl fmt::Debug for BlockRuleBasicAllowTcp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BlockRuleBasicAllowTcp([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profiles.BlockRuleBasicAllowUdp`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BlockRuleBasicAllowUdp {
    #[serde(rename = "destinations", default)]
    pub destinations: Patch<String>,
    #[serde(rename = "enable_destinations", default)]
    pub enable_destinations: Patch<bool>,
    #[serde(rename = "enable_locations", default)]
    pub enable_locations: Patch<bool>,
    #[serde(rename = "locations", default)]
    pub locations: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BlockRuleBasicAllowUdp {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "destinations",
            "enable_destinations",
            "enable_locations",
            "locations",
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
        if !self.destinations.is_unset() {
            map.serialize_entry("destinations", &self.destinations)?;
        }
        if !self.enable_destinations.is_unset() {
            map.serialize_entry("enable_destinations", &self.enable_destinations)?;
        }
        if !self.enable_locations.is_unset() {
            map.serialize_entry("enable_locations", &self.enable_locations)?;
        }
        if !self.locations.is_unset() {
            map.serialize_entry("locations", &self.locations)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BlockRuleBasicAllowUdp {
    pub fn builder() -> BlockRuleBasicAllowUdpBuilder {
        <BlockRuleBasicAllowUdpBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BlockRuleBasicAllowUdpBuilder {
    destinations: Patch<String>,
    enable_destinations: Patch<bool>,
    enable_locations: Patch<bool>,
    locations: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl BlockRuleBasicAllowUdpBuilder {
    pub fn destinations(mut self, value: Patch<String>) -> Self {
        self.destinations = value;
        self
    }
    pub fn enable_destinations(mut self, value: Patch<bool>) -> Self {
        self.enable_destinations = value;
        self
    }
    pub fn enable_locations(mut self, value: Patch<bool>) -> Self {
        self.enable_locations = value;
        self
    }
    pub fn locations(mut self, value: Patch<Vec<String>>) -> Self {
        self.locations = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BlockRuleBasicAllowUdp> {
        Ok(BlockRuleBasicAllowUdp {
            destinations: self.destinations,
            enable_destinations: self.enable_destinations,
            enable_locations: self.enable_locations,
            locations: self.locations,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BlockRuleBasicAllowUdpBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BlockRuleBasicAllowUdpBuilder([REDACTED])")
    }
}
impl fmt::Debug for BlockRuleBasicAllowUdp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BlockRuleBasicAllowUdp([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profiles.BlockRuleZtna`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BlockRuleZtna {
    #[serde(rename = "allow_icmp_for_troubleshooting", default)]
    pub allow_icmp_for_troubleshooting: Patch<bool>,
    #[serde(rename = "block_all_other_unmatched_outbound_connections", default)]
    pub block_all_other_unmatched_outbound_connections: Patch<bool>,
    #[serde(rename = "block_inbound_access_when_connected_to_tunnel", default)]
    pub block_inbound_access_when_connected_to_tunnel: Patch<bool>,
    #[serde(
        rename = "block_non_tcp_non_udp_based_traffic_when_connected_to_tunnel",
        default
    )]
    pub block_non_tcp_non_udp_based_traffic_when_connected_to_tunnel: Patch<bool>,
    #[serde(rename = "block_outbound_lan_access_when_connected_to_tunnel", default)]
    pub block_outbound_lan_access_when_connected_to_tunnel: Patch<bool>,
    #[serde(rename = "enforcer_fqdn_dns_resolution_via_dns_servers", default)]
    pub enforcer_fqdn_dns_resolution_via_dns_servers: Patch<bool>,
    #[serde(
        rename = "resolve_all_fqdns_using_dns_servers_assigned_by_the_tunnel",
        default
    )]
    pub resolve_all_fqdns_using_dns_servers_assigned_by_the_tunnel: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BlockRuleZtna {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "allow_icmp_for_troubleshooting",
            "block_all_other_unmatched_outbound_connections",
            "block_inbound_access_when_connected_to_tunnel",
            "block_non_tcp_non_udp_based_traffic_when_connected_to_tunnel",
            "block_outbound_lan_access_when_connected_to_tunnel",
            "enforcer_fqdn_dns_resolution_via_dns_servers",
            "resolve_all_fqdns_using_dns_servers_assigned_by_the_tunnel",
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
        if !self.allow_icmp_for_troubleshooting.is_unset() {
            map.serialize_entry(
                "allow_icmp_for_troubleshooting",
                &self.allow_icmp_for_troubleshooting,
            )?;
        }
        if !self
            .block_all_other_unmatched_outbound_connections
            .is_unset()
        {
            map.serialize_entry(
                "block_all_other_unmatched_outbound_connections",
                &self.block_all_other_unmatched_outbound_connections,
            )?;
        }
        if !self
            .block_inbound_access_when_connected_to_tunnel
            .is_unset()
        {
            map.serialize_entry(
                "block_inbound_access_when_connected_to_tunnel",
                &self.block_inbound_access_when_connected_to_tunnel,
            )?;
        }
        if !self
            .block_non_tcp_non_udp_based_traffic_when_connected_to_tunnel
            .is_unset()
        {
            map.serialize_entry(
                "block_non_tcp_non_udp_based_traffic_when_connected_to_tunnel",
                &self.block_non_tcp_non_udp_based_traffic_when_connected_to_tunnel,
            )?;
        }
        if !self
            .block_outbound_lan_access_when_connected_to_tunnel
            .is_unset()
        {
            map.serialize_entry(
                "block_outbound_lan_access_when_connected_to_tunnel",
                &self.block_outbound_lan_access_when_connected_to_tunnel,
            )?;
        }
        if !self.enforcer_fqdn_dns_resolution_via_dns_servers.is_unset() {
            map.serialize_entry(
                "enforcer_fqdn_dns_resolution_via_dns_servers",
                &self.enforcer_fqdn_dns_resolution_via_dns_servers,
            )?;
        }
        if !self
            .resolve_all_fqdns_using_dns_servers_assigned_by_the_tunnel
            .is_unset()
        {
            map.serialize_entry(
                "resolve_all_fqdns_using_dns_servers_assigned_by_the_tunnel",
                &self.resolve_all_fqdns_using_dns_servers_assigned_by_the_tunnel,
            )?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BlockRuleZtna {
    pub fn builder() -> BlockRuleZtnaBuilder {
        <BlockRuleZtnaBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BlockRuleZtnaBuilder {
    allow_icmp_for_troubleshooting: Patch<bool>,
    block_all_other_unmatched_outbound_connections: Patch<bool>,
    block_inbound_access_when_connected_to_tunnel: Patch<bool>,
    block_non_tcp_non_udp_based_traffic_when_connected_to_tunnel: Patch<bool>,
    block_outbound_lan_access_when_connected_to_tunnel: Patch<bool>,
    enforcer_fqdn_dns_resolution_via_dns_servers: Patch<bool>,
    resolve_all_fqdns_using_dns_servers_assigned_by_the_tunnel: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl BlockRuleZtnaBuilder {
    pub fn allow_icmp_for_troubleshooting(mut self, value: Patch<bool>) -> Self {
        self.allow_icmp_for_troubleshooting = value;
        self
    }
    pub fn block_all_other_unmatched_outbound_connections(mut self, value: Patch<bool>) -> Self {
        self.block_all_other_unmatched_outbound_connections = value;
        self
    }
    pub fn block_inbound_access_when_connected_to_tunnel(mut self, value: Patch<bool>) -> Self {
        self.block_inbound_access_when_connected_to_tunnel = value;
        self
    }
    pub fn block_non_tcp_non_udp_based_traffic_when_connected_to_tunnel(
        mut self,
        value: Patch<bool>,
    ) -> Self {
        self.block_non_tcp_non_udp_based_traffic_when_connected_to_tunnel = value;
        self
    }
    pub fn block_outbound_lan_access_when_connected_to_tunnel(
        mut self,
        value: Patch<bool>,
    ) -> Self {
        self.block_outbound_lan_access_when_connected_to_tunnel = value;
        self
    }
    pub fn enforcer_fqdn_dns_resolution_via_dns_servers(mut self, value: Patch<bool>) -> Self {
        self.enforcer_fqdn_dns_resolution_via_dns_servers = value;
        self
    }
    pub fn resolve_all_fqdns_using_dns_servers_assigned_by_the_tunnel(
        mut self,
        value: Patch<bool>,
    ) -> Self {
        self.resolve_all_fqdns_using_dns_servers_assigned_by_the_tunnel = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BlockRuleZtna> {
        Ok(BlockRuleZtna {
            allow_icmp_for_troubleshooting: self.allow_icmp_for_troubleshooting,
            block_all_other_unmatched_outbound_connections: self
                .block_all_other_unmatched_outbound_connections,
            block_inbound_access_when_connected_to_tunnel: self
                .block_inbound_access_when_connected_to_tunnel,
            block_non_tcp_non_udp_based_traffic_when_connected_to_tunnel: self
                .block_non_tcp_non_udp_based_traffic_when_connected_to_tunnel,
            block_outbound_lan_access_when_connected_to_tunnel: self
                .block_outbound_lan_access_when_connected_to_tunnel,
            enforcer_fqdn_dns_resolution_via_dns_servers: self
                .enforcer_fqdn_dns_resolution_via_dns_servers,
            resolve_all_fqdns_using_dns_servers_assigned_by_the_tunnel: self
                .resolve_all_fqdns_using_dns_servers_assigned_by_the_tunnel,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BlockRuleZtnaBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BlockRuleZtnaBuilder([REDACTED])")
    }
}
impl fmt::Debug for BlockRuleZtna {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BlockRuleZtna([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profiles.ForwardingProfileBaseModel.type`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum ForwardingProfileBaseModelType {
    ForwardingProfilePacFile(ForwardingProfilePacFile),
    ForwardingProfileGlobalProtectProxy(ForwardingProfileGlobalProtectProxy),
    ForwardingProfileZtnaAgent(ForwardingProfileZtnaAgent),
    Unknown(JsonValue),
}
impl fmt::Debug for ForwardingProfileBaseModelType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileBaseModelType([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profiles.ForwardingProfileBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ForwardingProfileBaseModel {
    #[serde(rename = "definition_method", default)]
    pub definition_method: Patch<DefinitionMethod>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "type", default)]
    pub r#type: Patch<ForwardingProfileBaseModelType>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ForwardingProfileBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["definition_method", "description", "name", "type"];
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
        if !self.definition_method.is_unset() {
            map.serialize_entry("definition_method", &self.definition_method)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ForwardingProfileBaseModel {
    pub fn builder() -> ForwardingProfileBaseModelBuilder {
        <ForwardingProfileBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ForwardingProfileBaseModelBuilder {
    definition_method: Patch<DefinitionMethod>,
    description: Patch<String>,
    name: Option<String>,
    r#type: Patch<ForwardingProfileBaseModelType>,
    extensions: Extensions<JsonValue>,
}
impl ForwardingProfileBaseModelBuilder {
    pub fn definition_method(mut self, value: Patch<DefinitionMethod>) -> Self {
        self.definition_method = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn r#type(mut self, value: Patch<ForwardingProfileBaseModelType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ForwardingProfileBaseModel> {
        Ok(ForwardingProfileBaseModel {
            definition_method: self.definition_method,
            description: self.description,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ForwardingProfileBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ForwardingProfileBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileBaseModel([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profiles.ForwardingProfileCreateModel.type`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum ForwardingProfileCreateModelType {
    ForwardingProfilePacFile(ForwardingProfilePacFile),
    ForwardingProfileGlobalProtectProxy(ForwardingProfileGlobalProtectProxy),
    ForwardingProfileZtnaAgent(ForwardingProfileZtnaAgent),
    Unknown(JsonValue),
}
impl fmt::Debug for ForwardingProfileCreateModelType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileCreateModelType([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profiles.ForwardingProfileCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ForwardingProfileCreateModel {
    #[serde(rename = "definition_method", default)]
    pub definition_method: Patch<DefinitionMethod>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "type", default)]
    pub r#type: Patch<ForwardingProfileCreateModelType>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ForwardingProfileCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["definition_method", "description", "name", "type"];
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
        if !self.definition_method.is_unset() {
            map.serialize_entry("definition_method", &self.definition_method)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ForwardingProfileCreateModel {
    pub fn builder() -> ForwardingProfileCreateModelBuilder {
        <ForwardingProfileCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ForwardingProfileCreateModelBuilder {
    definition_method: Patch<DefinitionMethod>,
    description: Patch<String>,
    name: Option<String>,
    r#type: Patch<ForwardingProfileCreateModelType>,
    extensions: Extensions<JsonValue>,
}
impl ForwardingProfileCreateModelBuilder {
    pub fn definition_method(mut self, value: Patch<DefinitionMethod>) -> Self {
        self.definition_method = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn r#type(mut self, value: Patch<ForwardingProfileCreateModelType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ForwardingProfileCreateModel> {
        Ok(ForwardingProfileCreateModel {
            definition_method: self.definition_method,
            description: self.description,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ForwardingProfileCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ForwardingProfileCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profiles.ForwardingProfileGlobalProtectProxy`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ForwardingProfileGlobalProtectProxy {
    #[serde(rename = "global_protect_proxy")]
    pub global_protect_proxy: BasicForwardingConfig,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ForwardingProfileGlobalProtectProxy {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["global_protect_proxy"];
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
        map.serialize_entry("global_protect_proxy", &self.global_protect_proxy)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ForwardingProfileGlobalProtectProxy {
    pub fn builder() -> ForwardingProfileGlobalProtectProxyBuilder {
        <ForwardingProfileGlobalProtectProxyBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ForwardingProfileGlobalProtectProxyBuilder {
    global_protect_proxy: Option<BasicForwardingConfig>,
    extensions: Extensions<JsonValue>,
}
impl ForwardingProfileGlobalProtectProxyBuilder {
    pub fn global_protect_proxy(mut self, value: BasicForwardingConfig) -> Self {
        self.global_protect_proxy = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ForwardingProfileGlobalProtectProxy> {
        Ok(ForwardingProfileGlobalProtectProxy {
            global_protect_proxy: self
                .global_protect_proxy
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ForwardingProfileGlobalProtectProxyBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileGlobalProtectProxyBuilder([REDACTED])")
    }
}
impl fmt::Debug for ForwardingProfileGlobalProtectProxy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileGlobalProtectProxy([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profiles.ForwardingProfilePacFile`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ForwardingProfilePacFile {
    #[serde(rename = "pac_file")]
    pub pac_file: BasicForwardingConfig,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ForwardingProfilePacFile {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pac_file"];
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
        map.serialize_entry("pac_file", &self.pac_file)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ForwardingProfilePacFile {
    pub fn builder() -> ForwardingProfilePacFileBuilder {
        <ForwardingProfilePacFileBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ForwardingProfilePacFileBuilder {
    pac_file: Option<BasicForwardingConfig>,
    extensions: Extensions<JsonValue>,
}
impl ForwardingProfilePacFileBuilder {
    pub fn pac_file(mut self, value: BasicForwardingConfig) -> Self {
        self.pac_file = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ForwardingProfilePacFile> {
        Ok(ForwardingProfilePacFile {
            pac_file: self
                .pac_file
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ForwardingProfilePacFileBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfilePacFileBuilder([REDACTED])")
    }
}
impl fmt::Debug for ForwardingProfilePacFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfilePacFile([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profiles.ForwardingProfileResponseModel.type`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum ForwardingProfileResponseModelType {
    ForwardingProfilePacFile(ForwardingProfilePacFile),
    ForwardingProfileGlobalProtectProxy(ForwardingProfileGlobalProtectProxy),
    ForwardingProfileZtnaAgent(ForwardingProfileZtnaAgent),
    Unknown(JsonValue),
}
impl fmt::Debug for ForwardingProfileResponseModelType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileResponseModelType([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profiles.ForwardingProfileResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ForwardingProfileResponseModel {
    #[serde(rename = "definition_method", default)]
    pub definition_method: Patch<DefinitionMethod>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "type", default)]
    pub r#type: Patch<ForwardingProfileResponseModelType>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ForwardingProfileResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["definition_method", "description", "id", "name", "type"];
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
        if !self.definition_method.is_unset() {
            map.serialize_entry("definition_method", &self.definition_method)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ForwardingProfileResponseModel {
    pub fn builder() -> ForwardingProfileResponseModelBuilder {
        <ForwardingProfileResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ForwardingProfileResponseModelBuilder {
    definition_method: Patch<DefinitionMethod>,
    description: Patch<String>,
    id: Patch<String>,
    name: Option<String>,
    r#type: Patch<ForwardingProfileResponseModelType>,
    extensions: Extensions<JsonValue>,
}
impl ForwardingProfileResponseModelBuilder {
    pub fn definition_method(mut self, value: Patch<DefinitionMethod>) -> Self {
        self.definition_method = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn r#type(mut self, value: Patch<ForwardingProfileResponseModelType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ForwardingProfileResponseModel> {
        Ok(ForwardingProfileResponseModel {
            definition_method: self.definition_method,
            description: self.description,
            id: self.id,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ForwardingProfileResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ForwardingProfileResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileResponseModel([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profiles.ForwardingProfileUpdateModel.type`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum ForwardingProfileUpdateModelType {
    ForwardingProfilePacFile(ForwardingProfilePacFile),
    ForwardingProfileGlobalProtectProxy(ForwardingProfileGlobalProtectProxy),
    ForwardingProfileZtnaAgent(ForwardingProfileZtnaAgent),
    Unknown(JsonValue),
}
impl fmt::Debug for ForwardingProfileUpdateModelType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileUpdateModelType([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profiles.ForwardingProfileUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ForwardingProfileUpdateModel {
    #[serde(rename = "definition_method", default)]
    pub definition_method: Patch<DefinitionMethod>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "type", default)]
    pub r#type: Patch<ForwardingProfileUpdateModelType>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ForwardingProfileUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["definition_method", "description", "id", "name", "type"];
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
        if !self.definition_method.is_unset() {
            map.serialize_entry("definition_method", &self.definition_method)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ForwardingProfileUpdateModel {
    pub fn builder() -> ForwardingProfileUpdateModelBuilder {
        <ForwardingProfileUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ForwardingProfileUpdateModelBuilder {
    definition_method: Patch<DefinitionMethod>,
    description: Patch<String>,
    id: Patch<String>,
    name: Option<String>,
    r#type: Patch<ForwardingProfileUpdateModelType>,
    extensions: Extensions<JsonValue>,
}
impl ForwardingProfileUpdateModelBuilder {
    pub fn definition_method(mut self, value: Patch<DefinitionMethod>) -> Self {
        self.definition_method = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn r#type(mut self, value: Patch<ForwardingProfileUpdateModelType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ForwardingProfileUpdateModel> {
        Ok(ForwardingProfileUpdateModel {
            definition_method: self.definition_method,
            description: self.description,
            id: self.id,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ForwardingProfileUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ForwardingProfileUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileUpdateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profiles.ForwardingProfileZtnaAgent`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ForwardingProfileZtnaAgent {
    #[serde(rename = "ztna_agent")]
    pub ztna_agent: ZtnaForwardingConfig,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ForwardingProfileZtnaAgent {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ztna_agent"];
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
        map.serialize_entry("ztna_agent", &self.ztna_agent)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ForwardingProfileZtnaAgent {
    pub fn builder() -> ForwardingProfileZtnaAgentBuilder {
        <ForwardingProfileZtnaAgentBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ForwardingProfileZtnaAgentBuilder {
    ztna_agent: Option<ZtnaForwardingConfig>,
    extensions: Extensions<JsonValue>,
}
impl ForwardingProfileZtnaAgentBuilder {
    pub fn ztna_agent(mut self, value: ZtnaForwardingConfig) -> Self {
        self.ztna_agent = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ForwardingProfileZtnaAgent> {
        Ok(ForwardingProfileZtnaAgent {
            ztna_agent: self
                .ztna_agent
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ForwardingProfileZtnaAgentBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileZtnaAgentBuilder([REDACTED])")
    }
}
impl fmt::Debug for ForwardingProfileZtnaAgent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileZtnaAgent([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profiles.ForwardingRuleBasic`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ForwardingRuleBasic {
    #[serde(rename = "connectivity", default)]
    pub connectivity: Patch<String>,
    #[serde(rename = "destinations", default)]
    pub destinations: Patch<String>,
    #[serde(rename = "enabled", default)]
    pub enabled: Patch<bool>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "user_locations", default)]
    pub user_locations: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ForwardingRuleBasic {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "connectivity",
            "destinations",
            "enabled",
            "name",
            "user_locations",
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
        if !self.connectivity.is_unset() {
            map.serialize_entry("connectivity", &self.connectivity)?;
        }
        if !self.destinations.is_unset() {
            map.serialize_entry("destinations", &self.destinations)?;
        }
        if !self.enabled.is_unset() {
            map.serialize_entry("enabled", &self.enabled)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.user_locations.is_unset() {
            map.serialize_entry("user_locations", &self.user_locations)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ForwardingRuleBasic {
    pub fn builder() -> ForwardingRuleBasicBuilder {
        <ForwardingRuleBasicBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ForwardingRuleBasicBuilder {
    connectivity: Patch<String>,
    destinations: Patch<String>,
    enabled: Patch<bool>,
    name: Option<String>,
    user_locations: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl ForwardingRuleBasicBuilder {
    pub fn connectivity(mut self, value: Patch<String>) -> Self {
        self.connectivity = value;
        self
    }
    pub fn destinations(mut self, value: Patch<String>) -> Self {
        self.destinations = value;
        self
    }
    pub fn enabled(mut self, value: Patch<bool>) -> Self {
        self.enabled = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn user_locations(mut self, value: Patch<String>) -> Self {
        self.user_locations = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ForwardingRuleBasic> {
        Ok(ForwardingRuleBasic {
            connectivity: self.connectivity,
            destinations: self.destinations,
            enabled: self.enabled,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            user_locations: self.user_locations,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ForwardingRuleBasicBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingRuleBasicBuilder([REDACTED])")
    }
}
impl fmt::Debug for ForwardingRuleBasic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingRuleBasic([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profiles.ForwardingRuleZtna`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ForwardingRuleZtna {
    #[serde(rename = "connectivity", default)]
    pub connectivity: Patch<String>,
    #[serde(rename = "destinations", default)]
    pub destinations: Patch<String>,
    #[serde(rename = "enabled", default)]
    pub enabled: Patch<bool>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "source_applications", default)]
    pub source_applications: Patch<String>,
    #[serde(rename = "traffic_type", default)]
    pub traffic_type: Patch<ZtnaTrafficType>,
    #[serde(rename = "user_locations", default)]
    pub user_locations: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ForwardingRuleZtna {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "connectivity",
            "destinations",
            "enabled",
            "name",
            "source_applications",
            "traffic_type",
            "user_locations",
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
        if !self.connectivity.is_unset() {
            map.serialize_entry("connectivity", &self.connectivity)?;
        }
        if !self.destinations.is_unset() {
            map.serialize_entry("destinations", &self.destinations)?;
        }
        if !self.enabled.is_unset() {
            map.serialize_entry("enabled", &self.enabled)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.source_applications.is_unset() {
            map.serialize_entry("source_applications", &self.source_applications)?;
        }
        if !self.traffic_type.is_unset() {
            map.serialize_entry("traffic_type", &self.traffic_type)?;
        }
        if !self.user_locations.is_unset() {
            map.serialize_entry("user_locations", &self.user_locations)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ForwardingRuleZtna {
    pub fn builder() -> ForwardingRuleZtnaBuilder {
        <ForwardingRuleZtnaBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ForwardingRuleZtnaBuilder {
    connectivity: Patch<String>,
    destinations: Patch<String>,
    enabled: Patch<bool>,
    name: Option<String>,
    source_applications: Patch<String>,
    traffic_type: Patch<ZtnaTrafficType>,
    user_locations: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl ForwardingRuleZtnaBuilder {
    pub fn connectivity(mut self, value: Patch<String>) -> Self {
        self.connectivity = value;
        self
    }
    pub fn destinations(mut self, value: Patch<String>) -> Self {
        self.destinations = value;
        self
    }
    pub fn enabled(mut self, value: Patch<bool>) -> Self {
        self.enabled = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn source_applications(mut self, value: Patch<String>) -> Self {
        self.source_applications = value;
        self
    }
    pub fn traffic_type(mut self, value: Patch<ZtnaTrafficType>) -> Self {
        self.traffic_type = value;
        self
    }
    pub fn user_locations(mut self, value: Patch<String>) -> Self {
        self.user_locations = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ForwardingRuleZtna> {
        Ok(ForwardingRuleZtna {
            connectivity: self.connectivity,
            destinations: self.destinations,
            enabled: self.enabled,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            source_applications: self.source_applications,
            traffic_type: self.traffic_type,
            user_locations: self.user_locations,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ForwardingRuleZtnaBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingRuleZtnaBuilder([REDACTED])")
    }
}
impl fmt::Debug for ForwardingRuleZtna {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingRuleZtna([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profiles.ZtnaForwardingConfig`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ZtnaForwardingConfig {
    #[serde(rename = "block_rule", default)]
    pub block_rule: Patch<BlockRuleZtna>,
    #[serde(rename = "forwarding_rules", default)]
    pub forwarding_rules: Patch<Vec<ForwardingRuleZtna>>,
    #[serde(rename = "pac_upload", default)]
    pub pac_upload: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ZtnaForwardingConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["block_rule", "forwarding_rules", "pac_upload"];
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
        if !self.block_rule.is_unset() {
            map.serialize_entry("block_rule", &self.block_rule)?;
        }
        if !self.forwarding_rules.is_unset() {
            map.serialize_entry("forwarding_rules", &self.forwarding_rules)?;
        }
        if !self.pac_upload.is_unset() {
            map.serialize_entry("pac_upload", &self.pac_upload)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ZtnaForwardingConfig {
    pub fn builder() -> ZtnaForwardingConfigBuilder {
        <ZtnaForwardingConfigBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ZtnaForwardingConfigBuilder {
    block_rule: Patch<BlockRuleZtna>,
    forwarding_rules: Patch<Vec<ForwardingRuleZtna>>,
    pac_upload: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl ZtnaForwardingConfigBuilder {
    pub fn block_rule(mut self, value: Patch<BlockRuleZtna>) -> Self {
        self.block_rule = value;
        self
    }
    pub fn forwarding_rules(mut self, value: Patch<Vec<ForwardingRuleZtna>>) -> Self {
        self.forwarding_rules = value;
        self
    }
    pub fn pac_upload(mut self, value: Patch<bool>) -> Self {
        self.pac_upload = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ZtnaForwardingConfig> {
        Ok(ZtnaForwardingConfig {
            block_rule: self.block_rule,
            forwarding_rules: self.forwarding_rules,
            pac_upload: self.pac_upload,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ZtnaForwardingConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ZtnaForwardingConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for ZtnaForwardingConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ZtnaForwardingConfig([REDACTED])")
    }
}
