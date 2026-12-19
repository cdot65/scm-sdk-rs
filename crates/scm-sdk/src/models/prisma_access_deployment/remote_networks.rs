//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.deployment.remote_networks`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.remote_networks.EcmpLoadBalancingEnum`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum EcmpLoadBalancingEnum {
    Enable,
    Disable,
    Unknown(String),
}
impl EcmpLoadBalancingEnum {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Enable => "enable",
            Self::Disable => "disable",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for EcmpLoadBalancingEnum {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for EcmpLoadBalancingEnum {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "enable" => Self::Enable,
            "disable" => Self::Disable,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for EcmpLoadBalancingEnum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EcmpLoadBalancingEnum([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.remote_networks.PeeringTypeEnum`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum PeeringTypeEnum {
    ExchangeV4OverV4,
    ExchangeV4V6OverV4,
    ExchangeV4OverV4V6OverV6,
    ExchangeV6OverV6,
    Unknown(String),
}
impl PeeringTypeEnum {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ExchangeV4OverV4 => "exchange-v4-over-v4",
            Self::ExchangeV4V6OverV4 => "exchange-v4-v6-over-v4",
            Self::ExchangeV4OverV4V6OverV6 => "exchange-v4-over-v4-v6-over-v6",
            Self::ExchangeV6OverV6 => "exchange-v6-over-v6",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for PeeringTypeEnum {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for PeeringTypeEnum {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "exchange-v4-over-v4" => Self::ExchangeV4OverV4,
            "exchange-v4-v6-over-v4" => Self::ExchangeV4V6OverV4,
            "exchange-v4-over-v4-v6-over-v6" => Self::ExchangeV4OverV4V6OverV6,
            "exchange-v6-over-v6" => Self::ExchangeV6OverV6,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for PeeringTypeEnum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PeeringTypeEnum([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.remote_networks.BgpModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpModel {
    #[serde(rename = "do_not_export_routes", default)]
    pub do_not_export_routes: Patch<bool>,
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(rename = "local_ip_address", default)]
    pub local_ip_address: Patch<String>,
    #[serde(rename = "originate_default_route", default)]
    pub originate_default_route: Patch<bool>,
    #[serde(rename = "peer_as", default)]
    pub peer_as: Patch<String>,
    #[serde(rename = "peer_ip_address", default)]
    pub peer_ip_address: Patch<String>,
    #[serde(rename = "peering_type", default)]
    pub peering_type: Patch<PeeringTypeEnum>,
    #[serde(rename = "secret", default)]
    pub secret: Patch<String>,
    #[serde(rename = "summarize_mobile_user_routes", default)]
    pub summarize_mobile_user_routes: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "do_not_export_routes",
            "enable",
            "local_ip_address",
            "originate_default_route",
            "peer_as",
            "peer_ip_address",
            "peering_type",
            "secret",
            "summarize_mobile_user_routes",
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
        if !self.do_not_export_routes.is_unset() {
            map.serialize_entry("do_not_export_routes", &self.do_not_export_routes)?;
        }
        if !self.enable.is_unset() {
            map.serialize_entry("enable", &self.enable)?;
        }
        if !self.local_ip_address.is_unset() {
            map.serialize_entry("local_ip_address", &self.local_ip_address)?;
        }
        if !self.originate_default_route.is_unset() {
            map.serialize_entry("originate_default_route", &self.originate_default_route)?;
        }
        if !self.peer_as.is_unset() {
            map.serialize_entry("peer_as", &self.peer_as)?;
        }
        if !self.peer_ip_address.is_unset() {
            map.serialize_entry("peer_ip_address", &self.peer_ip_address)?;
        }
        if !self.peering_type.is_unset() {
            map.serialize_entry("peering_type", &self.peering_type)?;
        }
        if !self.secret.is_unset() {
            map.serialize_entry("secret", &self.secret)?;
        }
        if !self.summarize_mobile_user_routes.is_unset() {
            map.serialize_entry(
                "summarize_mobile_user_routes",
                &self.summarize_mobile_user_routes,
            )?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpModel {
    pub fn builder() -> BgpModelBuilder {
        <BgpModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpModelBuilder {
    do_not_export_routes: Patch<bool>,
    enable: Patch<bool>,
    local_ip_address: Patch<String>,
    originate_default_route: Patch<bool>,
    peer_as: Patch<String>,
    peer_ip_address: Patch<String>,
    peering_type: Patch<PeeringTypeEnum>,
    secret: Patch<String>,
    summarize_mobile_user_routes: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl BgpModelBuilder {
    pub fn do_not_export_routes(mut self, value: Patch<bool>) -> Self {
        self.do_not_export_routes = value;
        self
    }
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn local_ip_address(mut self, value: Patch<String>) -> Self {
        self.local_ip_address = value;
        self
    }
    pub fn originate_default_route(mut self, value: Patch<bool>) -> Self {
        self.originate_default_route = value;
        self
    }
    pub fn peer_as(mut self, value: Patch<String>) -> Self {
        self.peer_as = value;
        self
    }
    pub fn peer_ip_address(mut self, value: Patch<String>) -> Self {
        self.peer_ip_address = value;
        self
    }
    pub fn peering_type(mut self, value: Patch<PeeringTypeEnum>) -> Self {
        self.peering_type = value;
        self
    }
    pub fn secret(mut self, value: Patch<String>) -> Self {
        self.secret = value;
        self
    }
    pub fn summarize_mobile_user_routes(mut self, value: Patch<bool>) -> Self {
        self.summarize_mobile_user_routes = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpModel> {
        Ok(BgpModel {
            do_not_export_routes: self.do_not_export_routes,
            enable: self.enable,
            local_ip_address: self.local_ip_address,
            originate_default_route: self.originate_default_route,
            peer_as: self.peer_as,
            peer_ip_address: self.peer_ip_address,
            peering_type: self.peering_type,
            secret: self.secret,
            summarize_mobile_user_routes: self.summarize_mobile_user_routes,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.remote_networks.BgpPeerModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpPeerModel {
    #[serde(rename = "local_ip_address", default)]
    pub local_ip_address: Patch<String>,
    #[serde(rename = "peer_ip_address", default)]
    pub peer_ip_address: Patch<String>,
    #[serde(rename = "secret", default)]
    pub secret: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpPeerModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["local_ip_address", "peer_ip_address", "secret"];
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
        if !self.local_ip_address.is_unset() {
            map.serialize_entry("local_ip_address", &self.local_ip_address)?;
        }
        if !self.peer_ip_address.is_unset() {
            map.serialize_entry("peer_ip_address", &self.peer_ip_address)?;
        }
        if !self.secret.is_unset() {
            map.serialize_entry("secret", &self.secret)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BgpPeerModel {
    pub fn builder() -> BgpPeerModelBuilder {
        <BgpPeerModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpPeerModelBuilder {
    local_ip_address: Patch<String>,
    peer_ip_address: Patch<String>,
    secret: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpPeerModelBuilder {
    pub fn local_ip_address(mut self, value: Patch<String>) -> Self {
        self.local_ip_address = value;
        self
    }
    pub fn peer_ip_address(mut self, value: Patch<String>) -> Self {
        self.peer_ip_address = value;
        self
    }
    pub fn secret(mut self, value: Patch<String>) -> Self {
        self.secret = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BgpPeerModel> {
        Ok(BgpPeerModel {
            local_ip_address: self.local_ip_address,
            peer_ip_address: self.peer_ip_address,
            secret: self.secret,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpPeerModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPeerModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpPeerModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpPeerModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.remote_networks.EcmpTunnelModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct EcmpTunnelModel {
    #[serde(rename = "do_not_export_routes", default)]
    pub do_not_export_routes: Patch<bool>,
    #[serde(rename = "ipsec_tunnel")]
    pub ipsec_tunnel: String,
    #[serde(rename = "local_ip_address", default)]
    pub local_ip_address: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "originate_default_route", default)]
    pub originate_default_route: Patch<bool>,
    #[serde(rename = "peer_as", default)]
    pub peer_as: Patch<String>,
    #[serde(rename = "peer_ip_address", default)]
    pub peer_ip_address: Patch<String>,
    #[serde(rename = "peering_type", default)]
    pub peering_type: Patch<PeeringTypeEnum>,
    #[serde(rename = "secret", default)]
    pub secret: Patch<String>,
    #[serde(rename = "summarize_mobile_user_routes", default)]
    pub summarize_mobile_user_routes: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for EcmpTunnelModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "do_not_export_routes",
            "ipsec_tunnel",
            "local_ip_address",
            "name",
            "originate_default_route",
            "peer_as",
            "peer_ip_address",
            "peering_type",
            "secret",
            "summarize_mobile_user_routes",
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
        if !self.do_not_export_routes.is_unset() {
            map.serialize_entry("do_not_export_routes", &self.do_not_export_routes)?;
        }
        map.serialize_entry("ipsec_tunnel", &self.ipsec_tunnel)?;
        if !self.local_ip_address.is_unset() {
            map.serialize_entry("local_ip_address", &self.local_ip_address)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.originate_default_route.is_unset() {
            map.serialize_entry("originate_default_route", &self.originate_default_route)?;
        }
        if !self.peer_as.is_unset() {
            map.serialize_entry("peer_as", &self.peer_as)?;
        }
        if !self.peer_ip_address.is_unset() {
            map.serialize_entry("peer_ip_address", &self.peer_ip_address)?;
        }
        if !self.peering_type.is_unset() {
            map.serialize_entry("peering_type", &self.peering_type)?;
        }
        if !self.secret.is_unset() {
            map.serialize_entry("secret", &self.secret)?;
        }
        if !self.summarize_mobile_user_routes.is_unset() {
            map.serialize_entry(
                "summarize_mobile_user_routes",
                &self.summarize_mobile_user_routes,
            )?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl EcmpTunnelModel {
    pub fn builder() -> EcmpTunnelModelBuilder {
        <EcmpTunnelModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct EcmpTunnelModelBuilder {
    do_not_export_routes: Patch<bool>,
    ipsec_tunnel: Option<String>,
    local_ip_address: Patch<String>,
    name: Option<String>,
    originate_default_route: Patch<bool>,
    peer_as: Patch<String>,
    peer_ip_address: Patch<String>,
    peering_type: Patch<PeeringTypeEnum>,
    secret: Patch<String>,
    summarize_mobile_user_routes: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl EcmpTunnelModelBuilder {
    pub fn do_not_export_routes(mut self, value: Patch<bool>) -> Self {
        self.do_not_export_routes = value;
        self
    }
    pub fn ipsec_tunnel(mut self, value: String) -> Self {
        self.ipsec_tunnel = Some(value);
        self
    }
    pub fn local_ip_address(mut self, value: Patch<String>) -> Self {
        self.local_ip_address = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn originate_default_route(mut self, value: Patch<bool>) -> Self {
        self.originate_default_route = value;
        self
    }
    pub fn peer_as(mut self, value: Patch<String>) -> Self {
        self.peer_as = value;
        self
    }
    pub fn peer_ip_address(mut self, value: Patch<String>) -> Self {
        self.peer_ip_address = value;
        self
    }
    pub fn peering_type(mut self, value: Patch<PeeringTypeEnum>) -> Self {
        self.peering_type = value;
        self
    }
    pub fn secret(mut self, value: Patch<String>) -> Self {
        self.secret = value;
        self
    }
    pub fn summarize_mobile_user_routes(mut self, value: Patch<bool>) -> Self {
        self.summarize_mobile_user_routes = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<EcmpTunnelModel> {
        Ok(EcmpTunnelModel {
            do_not_export_routes: self.do_not_export_routes,
            ipsec_tunnel: self
                .ipsec_tunnel
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            local_ip_address: self.local_ip_address,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            originate_default_route: self.originate_default_route,
            peer_as: self.peer_as,
            peer_ip_address: self.peer_ip_address,
            peering_type: self.peering_type,
            secret: self.secret,
            summarize_mobile_user_routes: self.summarize_mobile_user_routes,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for EcmpTunnelModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EcmpTunnelModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for EcmpTunnelModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EcmpTunnelModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.remote_networks.ProtocolModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ProtocolModel {
    #[serde(rename = "bgp", default)]
    pub bgp: Patch<BgpModel>,
    #[serde(rename = "bgp_peer", default)]
    pub bgp_peer: Patch<BgpPeerModel>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ProtocolModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["bgp", "bgp_peer"];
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
        if !self.bgp_peer.is_unset() {
            map.serialize_entry("bgp_peer", &self.bgp_peer)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ProtocolModel {
    pub fn builder() -> ProtocolModelBuilder {
        <ProtocolModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ProtocolModelBuilder {
    bgp: Patch<BgpModel>,
    bgp_peer: Patch<BgpPeerModel>,
    extensions: Extensions<JsonValue>,
}
impl ProtocolModelBuilder {
    pub fn bgp(mut self, value: Patch<BgpModel>) -> Self {
        self.bgp = value;
        self
    }
    pub fn bgp_peer(mut self, value: Patch<BgpPeerModel>) -> Self {
        self.bgp_peer = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ProtocolModel> {
        Ok(ProtocolModel {
            bgp: self.bgp,
            bgp_peer: self.bgp_peer,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ProtocolModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ProtocolModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ProtocolModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ProtocolModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.remote_networks.RemoteNetworkBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RemoteNetworkBaseModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "ecmp_load_balancing", default)]
    pub ecmp_load_balancing: Patch<EcmpLoadBalancingEnum>,
    #[serde(rename = "ecmp_tunnels", default)]
    pub ecmp_tunnels: Patch<Vec<EcmpTunnelModel>>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "ipsec_tunnel", default)]
    pub ipsec_tunnel: Patch<String>,
    #[serde(rename = "license_type", default)]
    pub license_type: Optional<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "protocol", default)]
    pub protocol: Patch<ProtocolModel>,
    #[serde(rename = "region")]
    pub region: String,
    #[serde(rename = "secondary_ipsec_tunnel", default)]
    pub secondary_ipsec_tunnel: Patch<String>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "spn_name", default)]
    pub spn_name: Patch<String>,
    #[serde(rename = "subnets", default)]
    pub subnets: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RemoteNetworkBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device",
            "ecmp_load_balancing",
            "ecmp_tunnels",
            "folder",
            "ipsec_tunnel",
            "license_type",
            "name",
            "protocol",
            "region",
            "secondary_ipsec_tunnel",
            "snippet",
            "spn_name",
            "subnets",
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
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.ecmp_load_balancing.is_unset() {
            map.serialize_entry("ecmp_load_balancing", &self.ecmp_load_balancing)?;
        }
        if !self.ecmp_tunnels.is_unset() {
            map.serialize_entry("ecmp_tunnels", &self.ecmp_tunnels)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.ipsec_tunnel.is_unset() {
            map.serialize_entry("ipsec_tunnel", &self.ipsec_tunnel)?;
        }
        if !self.license_type.is_unset() {
            map.serialize_entry("license_type", &self.license_type)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.protocol.is_unset() {
            map.serialize_entry("protocol", &self.protocol)?;
        }
        map.serialize_entry("region", &self.region)?;
        if !self.secondary_ipsec_tunnel.is_unset() {
            map.serialize_entry("secondary_ipsec_tunnel", &self.secondary_ipsec_tunnel)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.spn_name.is_unset() {
            map.serialize_entry("spn_name", &self.spn_name)?;
        }
        if !self.subnets.is_unset() {
            map.serialize_entry("subnets", &self.subnets)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RemoteNetworkBaseModel {
    pub fn builder() -> RemoteNetworkBaseModelBuilder {
        <RemoteNetworkBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RemoteNetworkBaseModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    ecmp_load_balancing: Patch<EcmpLoadBalancingEnum>,
    ecmp_tunnels: Patch<Vec<EcmpTunnelModel>>,
    folder: Patch<String>,
    ipsec_tunnel: Patch<String>,
    license_type: Optional<String>,
    name: Option<String>,
    protocol: Patch<ProtocolModel>,
    region: Option<String>,
    secondary_ipsec_tunnel: Patch<String>,
    snippet: Patch<String>,
    spn_name: Patch<String>,
    subnets: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl RemoteNetworkBaseModelBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn ecmp_load_balancing(mut self, value: Patch<EcmpLoadBalancingEnum>) -> Self {
        self.ecmp_load_balancing = value;
        self
    }
    pub fn ecmp_tunnels(mut self, value: Patch<Vec<EcmpTunnelModel>>) -> Self {
        self.ecmp_tunnels = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn ipsec_tunnel(mut self, value: Patch<String>) -> Self {
        self.ipsec_tunnel = value;
        self
    }
    pub fn license_type(mut self, value: Optional<String>) -> Self {
        self.license_type = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn protocol(mut self, value: Patch<ProtocolModel>) -> Self {
        self.protocol = value;
        self
    }
    pub fn region(mut self, value: String) -> Self {
        self.region = Some(value);
        self
    }
    pub fn secondary_ipsec_tunnel(mut self, value: Patch<String>) -> Self {
        self.secondary_ipsec_tunnel = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn spn_name(mut self, value: Patch<String>) -> Self {
        self.spn_name = value;
        self
    }
    pub fn subnets(mut self, value: Patch<Vec<String>>) -> Self {
        self.subnets = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RemoteNetworkBaseModel> {
        Ok(RemoteNetworkBaseModel {
            description: self.description,
            device: self.device,
            ecmp_load_balancing: self.ecmp_load_balancing,
            ecmp_tunnels: self.ecmp_tunnels,
            folder: self.folder,
            ipsec_tunnel: self.ipsec_tunnel,
            license_type: self.license_type,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            protocol: self.protocol,
            region: self
                .region
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            secondary_ipsec_tunnel: self.secondary_ipsec_tunnel,
            snippet: self.snippet,
            spn_name: self.spn_name,
            subnets: self.subnets,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RemoteNetworkBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RemoteNetworkBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for RemoteNetworkBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RemoteNetworkBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.remote_networks.RemoteNetworkCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RemoteNetworkCreateModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "ecmp_load_balancing", default)]
    pub ecmp_load_balancing: Patch<EcmpLoadBalancingEnum>,
    #[serde(rename = "ecmp_tunnels", default)]
    pub ecmp_tunnels: Patch<Vec<EcmpTunnelModel>>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "ipsec_tunnel", default)]
    pub ipsec_tunnel: Patch<String>,
    #[serde(rename = "license_type", default)]
    pub license_type: Optional<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "protocol", default)]
    pub protocol: Patch<ProtocolModel>,
    #[serde(rename = "region")]
    pub region: String,
    #[serde(rename = "secondary_ipsec_tunnel", default)]
    pub secondary_ipsec_tunnel: Patch<String>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "spn_name", default)]
    pub spn_name: Patch<String>,
    #[serde(rename = "subnets", default)]
    pub subnets: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RemoteNetworkCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device",
            "ecmp_load_balancing",
            "ecmp_tunnels",
            "folder",
            "ipsec_tunnel",
            "license_type",
            "name",
            "protocol",
            "region",
            "secondary_ipsec_tunnel",
            "snippet",
            "spn_name",
            "subnets",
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
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.ecmp_load_balancing.is_unset() {
            map.serialize_entry("ecmp_load_balancing", &self.ecmp_load_balancing)?;
        }
        if !self.ecmp_tunnels.is_unset() {
            map.serialize_entry("ecmp_tunnels", &self.ecmp_tunnels)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.ipsec_tunnel.is_unset() {
            map.serialize_entry("ipsec_tunnel", &self.ipsec_tunnel)?;
        }
        if !self.license_type.is_unset() {
            map.serialize_entry("license_type", &self.license_type)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.protocol.is_unset() {
            map.serialize_entry("protocol", &self.protocol)?;
        }
        map.serialize_entry("region", &self.region)?;
        if !self.secondary_ipsec_tunnel.is_unset() {
            map.serialize_entry("secondary_ipsec_tunnel", &self.secondary_ipsec_tunnel)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.spn_name.is_unset() {
            map.serialize_entry("spn_name", &self.spn_name)?;
        }
        if !self.subnets.is_unset() {
            map.serialize_entry("subnets", &self.subnets)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RemoteNetworkCreateModel {
    pub fn builder() -> RemoteNetworkCreateModelBuilder {
        <RemoteNetworkCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RemoteNetworkCreateModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    ecmp_load_balancing: Patch<EcmpLoadBalancingEnum>,
    ecmp_tunnels: Patch<Vec<EcmpTunnelModel>>,
    folder: Patch<String>,
    ipsec_tunnel: Patch<String>,
    license_type: Optional<String>,
    name: Option<String>,
    protocol: Patch<ProtocolModel>,
    region: Option<String>,
    secondary_ipsec_tunnel: Patch<String>,
    snippet: Patch<String>,
    spn_name: Patch<String>,
    subnets: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl RemoteNetworkCreateModelBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn ecmp_load_balancing(mut self, value: Patch<EcmpLoadBalancingEnum>) -> Self {
        self.ecmp_load_balancing = value;
        self
    }
    pub fn ecmp_tunnels(mut self, value: Patch<Vec<EcmpTunnelModel>>) -> Self {
        self.ecmp_tunnels = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn ipsec_tunnel(mut self, value: Patch<String>) -> Self {
        self.ipsec_tunnel = value;
        self
    }
    pub fn license_type(mut self, value: Optional<String>) -> Self {
        self.license_type = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn protocol(mut self, value: Patch<ProtocolModel>) -> Self {
        self.protocol = value;
        self
    }
    pub fn region(mut self, value: String) -> Self {
        self.region = Some(value);
        self
    }
    pub fn secondary_ipsec_tunnel(mut self, value: Patch<String>) -> Self {
        self.secondary_ipsec_tunnel = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn spn_name(mut self, value: Patch<String>) -> Self {
        self.spn_name = value;
        self
    }
    pub fn subnets(mut self, value: Patch<Vec<String>>) -> Self {
        self.subnets = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RemoteNetworkCreateModel> {
        Ok(RemoteNetworkCreateModel {
            description: self.description,
            device: self.device,
            ecmp_load_balancing: self.ecmp_load_balancing,
            ecmp_tunnels: self.ecmp_tunnels,
            folder: self.folder,
            ipsec_tunnel: self.ipsec_tunnel,
            license_type: self.license_type,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            protocol: self.protocol,
            region: self
                .region
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            secondary_ipsec_tunnel: self.secondary_ipsec_tunnel,
            snippet: self.snippet,
            spn_name: self.spn_name,
            subnets: self.subnets,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RemoteNetworkCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RemoteNetworkCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for RemoteNetworkCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RemoteNetworkCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.remote_networks.RemoteNetworkResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RemoteNetworkResponseModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "ecmp_load_balancing", default)]
    pub ecmp_load_balancing: Patch<EcmpLoadBalancingEnum>,
    #[serde(rename = "ecmp_tunnels", default)]
    pub ecmp_tunnels: Patch<Vec<EcmpTunnelModel>>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "ipsec_tunnel", default)]
    pub ipsec_tunnel: Patch<String>,
    #[serde(rename = "license_type", default)]
    pub license_type: Optional<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "protocol", default)]
    pub protocol: Patch<ProtocolModel>,
    #[serde(rename = "region")]
    pub region: String,
    #[serde(rename = "secondary_ipsec_tunnel", default)]
    pub secondary_ipsec_tunnel: Patch<String>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "spn_name", default)]
    pub spn_name: Patch<String>,
    #[serde(rename = "subnets", default)]
    pub subnets: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RemoteNetworkResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device",
            "ecmp_load_balancing",
            "ecmp_tunnels",
            "folder",
            "id",
            "ipsec_tunnel",
            "license_type",
            "name",
            "protocol",
            "region",
            "secondary_ipsec_tunnel",
            "snippet",
            "spn_name",
            "subnets",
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
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.ecmp_load_balancing.is_unset() {
            map.serialize_entry("ecmp_load_balancing", &self.ecmp_load_balancing)?;
        }
        if !self.ecmp_tunnels.is_unset() {
            map.serialize_entry("ecmp_tunnels", &self.ecmp_tunnels)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.ipsec_tunnel.is_unset() {
            map.serialize_entry("ipsec_tunnel", &self.ipsec_tunnel)?;
        }
        if !self.license_type.is_unset() {
            map.serialize_entry("license_type", &self.license_type)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.protocol.is_unset() {
            map.serialize_entry("protocol", &self.protocol)?;
        }
        map.serialize_entry("region", &self.region)?;
        if !self.secondary_ipsec_tunnel.is_unset() {
            map.serialize_entry("secondary_ipsec_tunnel", &self.secondary_ipsec_tunnel)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.spn_name.is_unset() {
            map.serialize_entry("spn_name", &self.spn_name)?;
        }
        if !self.subnets.is_unset() {
            map.serialize_entry("subnets", &self.subnets)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RemoteNetworkResponseModel {
    pub fn builder() -> RemoteNetworkResponseModelBuilder {
        <RemoteNetworkResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RemoteNetworkResponseModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    ecmp_load_balancing: Patch<EcmpLoadBalancingEnum>,
    ecmp_tunnels: Patch<Vec<EcmpTunnelModel>>,
    folder: Patch<String>,
    id: Option<String>,
    ipsec_tunnel: Patch<String>,
    license_type: Optional<String>,
    name: Option<String>,
    protocol: Patch<ProtocolModel>,
    region: Option<String>,
    secondary_ipsec_tunnel: Patch<String>,
    snippet: Patch<String>,
    spn_name: Patch<String>,
    subnets: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl RemoteNetworkResponseModelBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn ecmp_load_balancing(mut self, value: Patch<EcmpLoadBalancingEnum>) -> Self {
        self.ecmp_load_balancing = value;
        self
    }
    pub fn ecmp_tunnels(mut self, value: Patch<Vec<EcmpTunnelModel>>) -> Self {
        self.ecmp_tunnels = value;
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
    pub fn ipsec_tunnel(mut self, value: Patch<String>) -> Self {
        self.ipsec_tunnel = value;
        self
    }
    pub fn license_type(mut self, value: Optional<String>) -> Self {
        self.license_type = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn protocol(mut self, value: Patch<ProtocolModel>) -> Self {
        self.protocol = value;
        self
    }
    pub fn region(mut self, value: String) -> Self {
        self.region = Some(value);
        self
    }
    pub fn secondary_ipsec_tunnel(mut self, value: Patch<String>) -> Self {
        self.secondary_ipsec_tunnel = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn spn_name(mut self, value: Patch<String>) -> Self {
        self.spn_name = value;
        self
    }
    pub fn subnets(mut self, value: Patch<Vec<String>>) -> Self {
        self.subnets = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RemoteNetworkResponseModel> {
        Ok(RemoteNetworkResponseModel {
            description: self.description,
            device: self.device,
            ecmp_load_balancing: self.ecmp_load_balancing,
            ecmp_tunnels: self.ecmp_tunnels,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ipsec_tunnel: self.ipsec_tunnel,
            license_type: self.license_type,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            protocol: self.protocol,
            region: self
                .region
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            secondary_ipsec_tunnel: self.secondary_ipsec_tunnel,
            snippet: self.snippet,
            spn_name: self.spn_name,
            subnets: self.subnets,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RemoteNetworkResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RemoteNetworkResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for RemoteNetworkResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RemoteNetworkResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.remote_networks.RemoteNetworkUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RemoteNetworkUpdateModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "ecmp_load_balancing", default)]
    pub ecmp_load_balancing: Patch<EcmpLoadBalancingEnum>,
    #[serde(rename = "ecmp_tunnels", default)]
    pub ecmp_tunnels: Patch<Vec<EcmpTunnelModel>>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: Nullable<String>,
    #[serde(rename = "ipsec_tunnel", default)]
    pub ipsec_tunnel: Patch<String>,
    #[serde(rename = "license_type", default)]
    pub license_type: Optional<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "protocol", default)]
    pub protocol: Patch<ProtocolModel>,
    #[serde(rename = "region")]
    pub region: String,
    #[serde(rename = "secondary_ipsec_tunnel", default)]
    pub secondary_ipsec_tunnel: Patch<String>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "spn_name", default)]
    pub spn_name: Patch<String>,
    #[serde(rename = "subnets", default)]
    pub subnets: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RemoteNetworkUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device",
            "ecmp_load_balancing",
            "ecmp_tunnels",
            "folder",
            "id",
            "ipsec_tunnel",
            "license_type",
            "name",
            "protocol",
            "region",
            "secondary_ipsec_tunnel",
            "snippet",
            "spn_name",
            "subnets",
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
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.ecmp_load_balancing.is_unset() {
            map.serialize_entry("ecmp_load_balancing", &self.ecmp_load_balancing)?;
        }
        if !self.ecmp_tunnels.is_unset() {
            map.serialize_entry("ecmp_tunnels", &self.ecmp_tunnels)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.ipsec_tunnel.is_unset() {
            map.serialize_entry("ipsec_tunnel", &self.ipsec_tunnel)?;
        }
        if !self.license_type.is_unset() {
            map.serialize_entry("license_type", &self.license_type)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.protocol.is_unset() {
            map.serialize_entry("protocol", &self.protocol)?;
        }
        map.serialize_entry("region", &self.region)?;
        if !self.secondary_ipsec_tunnel.is_unset() {
            map.serialize_entry("secondary_ipsec_tunnel", &self.secondary_ipsec_tunnel)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.spn_name.is_unset() {
            map.serialize_entry("spn_name", &self.spn_name)?;
        }
        if !self.subnets.is_unset() {
            map.serialize_entry("subnets", &self.subnets)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RemoteNetworkUpdateModel {
    pub fn builder() -> RemoteNetworkUpdateModelBuilder {
        <RemoteNetworkUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RemoteNetworkUpdateModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    ecmp_load_balancing: Patch<EcmpLoadBalancingEnum>,
    ecmp_tunnels: Patch<Vec<EcmpTunnelModel>>,
    folder: Patch<String>,
    id: Option<Nullable<String>>,
    ipsec_tunnel: Patch<String>,
    license_type: Optional<String>,
    name: Option<String>,
    protocol: Patch<ProtocolModel>,
    region: Option<String>,
    secondary_ipsec_tunnel: Patch<String>,
    snippet: Patch<String>,
    spn_name: Patch<String>,
    subnets: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl RemoteNetworkUpdateModelBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn ecmp_load_balancing(mut self, value: Patch<EcmpLoadBalancingEnum>) -> Self {
        self.ecmp_load_balancing = value;
        self
    }
    pub fn ecmp_tunnels(mut self, value: Patch<Vec<EcmpTunnelModel>>) -> Self {
        self.ecmp_tunnels = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn id(mut self, value: Nullable<String>) -> Self {
        self.id = Some(value);
        self
    }
    pub fn ipsec_tunnel(mut self, value: Patch<String>) -> Self {
        self.ipsec_tunnel = value;
        self
    }
    pub fn license_type(mut self, value: Optional<String>) -> Self {
        self.license_type = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn protocol(mut self, value: Patch<ProtocolModel>) -> Self {
        self.protocol = value;
        self
    }
    pub fn region(mut self, value: String) -> Self {
        self.region = Some(value);
        self
    }
    pub fn secondary_ipsec_tunnel(mut self, value: Patch<String>) -> Self {
        self.secondary_ipsec_tunnel = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn spn_name(mut self, value: Patch<String>) -> Self {
        self.spn_name = value;
        self
    }
    pub fn subnets(mut self, value: Patch<Vec<String>>) -> Self {
        self.subnets = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RemoteNetworkUpdateModel> {
        Ok(RemoteNetworkUpdateModel {
            description: self.description,
            device: self.device,
            ecmp_load_balancing: self.ecmp_load_balancing,
            ecmp_tunnels: self.ecmp_tunnels,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ipsec_tunnel: self.ipsec_tunnel,
            license_type: self.license_type,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            protocol: self.protocol,
            region: self
                .region
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            secondary_ipsec_tunnel: self.secondary_ipsec_tunnel,
            snippet: self.snippet,
            spn_name: self.spn_name,
            subnets: self.subnets,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RemoteNetworkUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RemoteNetworkUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for RemoteNetworkUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RemoteNetworkUpdateModel([REDACTED])")
    }
}
