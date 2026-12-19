//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.deployment.service_connections`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.service_connections.NoExportCommunity`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum NoExportCommunity {
    Disabled,
    EnabledIn,
    EnabledOut,
    EnabledBoth,
    Unknown(String),
}
impl NoExportCommunity {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Disabled => "Disabled",
            Self::EnabledIn => "Enabled-In",
            Self::EnabledOut => "Enabled-Out",
            Self::EnabledBoth => "Enabled-Both",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for NoExportCommunity {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for NoExportCommunity {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "Disabled" => Self::Disabled,
            "Enabled-In" => Self::EnabledIn,
            "Enabled-Out" => Self::EnabledOut,
            "Enabled-Both" => Self::EnabledBoth,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for NoExportCommunity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NoExportCommunity([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.service_connections.OnboardingType`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum OnboardingType {
    Classic,
    Unknown(String),
}
impl OnboardingType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Classic => "classic",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for OnboardingType {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for OnboardingType {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "classic" => Self::Classic,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for OnboardingType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OnboardingType([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.service_connections.BgpPeerModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpPeerModel {
    #[serde(rename = "local_ip_address", default)]
    pub local_ip_address: Patch<String>,
    #[serde(rename = "local_ipv6_address", default)]
    pub local_ipv6_address: Patch<String>,
    #[serde(rename = "peer_ip_address", default)]
    pub peer_ip_address: Patch<String>,
    #[serde(rename = "peer_ipv6_address", default)]
    pub peer_ipv6_address: Patch<String>,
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
        const KNOWN: &[&str] = &[
            "local_ip_address",
            "local_ipv6_address",
            "peer_ip_address",
            "peer_ipv6_address",
            "secret",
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
        if !self.local_ip_address.is_unset() {
            map.serialize_entry("local_ip_address", &self.local_ip_address)?;
        }
        if !self.local_ipv6_address.is_unset() {
            map.serialize_entry("local_ipv6_address", &self.local_ipv6_address)?;
        }
        if !self.peer_ip_address.is_unset() {
            map.serialize_entry("peer_ip_address", &self.peer_ip_address)?;
        }
        if !self.peer_ipv6_address.is_unset() {
            map.serialize_entry("peer_ipv6_address", &self.peer_ipv6_address)?;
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
    local_ipv6_address: Patch<String>,
    peer_ip_address: Patch<String>,
    peer_ipv6_address: Patch<String>,
    secret: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BgpPeerModelBuilder {
    pub fn local_ip_address(mut self, value: Patch<String>) -> Self {
        self.local_ip_address = value;
        self
    }
    pub fn local_ipv6_address(mut self, value: Patch<String>) -> Self {
        self.local_ipv6_address = value;
        self
    }
    pub fn peer_ip_address(mut self, value: Patch<String>) -> Self {
        self.peer_ip_address = value;
        self
    }
    pub fn peer_ipv6_address(mut self, value: Patch<String>) -> Self {
        self.peer_ipv6_address = value;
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
            local_ipv6_address: self.local_ipv6_address,
            peer_ip_address: self.peer_ip_address,
            peer_ipv6_address: self.peer_ipv6_address,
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

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.service_connections.BgpProtocolModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BgpProtocolModel {
    #[serde(rename = "do_not_export_routes", default)]
    pub do_not_export_routes: Patch<bool>,
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(rename = "fast_failover", default)]
    pub fast_failover: Patch<bool>,
    #[serde(rename = "local_ip_address", default)]
    pub local_ip_address: Patch<String>,
    #[serde(rename = "originate_default_route", default)]
    pub originate_default_route: Patch<bool>,
    #[serde(rename = "peer_as", default)]
    pub peer_as: Patch<String>,
    #[serde(rename = "peer_ip_address", default)]
    pub peer_ip_address: Patch<String>,
    #[serde(rename = "secret", default)]
    pub secret: Patch<String>,
    #[serde(rename = "summarize_mobile_user_routes", default)]
    pub summarize_mobile_user_routes: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BgpProtocolModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "do_not_export_routes",
            "enable",
            "fast_failover",
            "local_ip_address",
            "originate_default_route",
            "peer_as",
            "peer_ip_address",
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
        if !self.fast_failover.is_unset() {
            map.serialize_entry("fast_failover", &self.fast_failover)?;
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
impl BgpProtocolModel {
    pub fn builder() -> BgpProtocolModelBuilder {
        <BgpProtocolModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct BgpProtocolModelBuilder {
    do_not_export_routes: Patch<bool>,
    enable: Patch<bool>,
    fast_failover: Patch<bool>,
    local_ip_address: Patch<String>,
    originate_default_route: Patch<bool>,
    peer_as: Patch<String>,
    peer_ip_address: Patch<String>,
    secret: Patch<String>,
    summarize_mobile_user_routes: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl BgpProtocolModelBuilder {
    pub fn do_not_export_routes(mut self, value: Patch<bool>) -> Self {
        self.do_not_export_routes = value;
        self
    }
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn fast_failover(mut self, value: Patch<bool>) -> Self {
        self.fast_failover = value;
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
    pub fn build(self) -> crate::Result<BgpProtocolModel> {
        Ok(BgpProtocolModel {
            do_not_export_routes: self.do_not_export_routes,
            enable: self.enable,
            fast_failover: self.fast_failover,
            local_ip_address: self.local_ip_address,
            originate_default_route: self.originate_default_route,
            peer_as: self.peer_as,
            peer_ip_address: self.peer_ip_address,
            secret: self.secret,
            summarize_mobile_user_routes: self.summarize_mobile_user_routes,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for BgpProtocolModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpProtocolModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for BgpProtocolModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BgpProtocolModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.service_connections.ProtocolModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ProtocolModel {
    #[serde(rename = "bgp", default)]
    pub bgp: Patch<BgpProtocolModel>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ProtocolModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["bgp"];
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
    bgp: Patch<BgpProtocolModel>,
    extensions: Extensions<JsonValue>,
}
impl ProtocolModelBuilder {
    pub fn bgp(mut self, value: Patch<BgpProtocolModel>) -> Self {
        self.bgp = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ProtocolModel> {
        Ok(ProtocolModel {
            bgp: self.bgp,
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

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.service_connections.QosModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct QosModel {
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(rename = "qos_profile", default)]
    pub qos_profile: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for QosModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["enable", "qos_profile"];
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
        if !self.qos_profile.is_unset() {
            map.serialize_entry("qos_profile", &self.qos_profile)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl QosModel {
    pub fn builder() -> QosModelBuilder {
        <QosModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct QosModelBuilder {
    enable: Patch<bool>,
    qos_profile: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl QosModelBuilder {
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn qos_profile(mut self, value: Patch<String>) -> Self {
        self.qos_profile = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<QosModel> {
        Ok(QosModel {
            enable: self.enable,
            qos_profile: self.qos_profile,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for QosModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QosModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for QosModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("QosModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.service_connections.ServiceConnectionBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ServiceConnectionBaseModel {
    #[serde(rename = "backup_SC", default)]
    pub backup_sc: Patch<String>,
    #[serde(rename = "bgp_peer", default)]
    pub bgp_peer: Patch<BgpPeerModel>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "ipsec_tunnel")]
    pub ipsec_tunnel: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "nat_pool", default)]
    pub nat_pool: Patch<String>,
    #[serde(rename = "no_export_community", default)]
    pub no_export_community: Patch<NoExportCommunity>,
    #[serde(rename = "onboarding_type", default)]
    pub onboarding_type: Optional<OnboardingType>,
    #[serde(rename = "protocol", default)]
    pub protocol: Patch<ProtocolModel>,
    #[serde(rename = "qos", default)]
    pub qos: Patch<QosModel>,
    #[serde(rename = "region")]
    pub region: String,
    #[serde(rename = "secondary_ipsec_tunnel", default)]
    pub secondary_ipsec_tunnel: Patch<String>,
    #[serde(rename = "source_nat", default)]
    pub source_nat: Patch<bool>,
    #[serde(rename = "subnets", default)]
    pub subnets: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ServiceConnectionBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "backup_SC",
            "bgp_peer",
            "folder",
            "ipsec_tunnel",
            "name",
            "nat_pool",
            "no_export_community",
            "onboarding_type",
            "protocol",
            "qos",
            "region",
            "secondary_ipsec_tunnel",
            "source_nat",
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
        if !self.backup_sc.is_unset() {
            map.serialize_entry("backup_SC", &self.backup_sc)?;
        }
        if !self.bgp_peer.is_unset() {
            map.serialize_entry("bgp_peer", &self.bgp_peer)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("ipsec_tunnel", &self.ipsec_tunnel)?;
        map.serialize_entry("name", &self.name)?;
        if !self.nat_pool.is_unset() {
            map.serialize_entry("nat_pool", &self.nat_pool)?;
        }
        if !self.no_export_community.is_unset() {
            map.serialize_entry("no_export_community", &self.no_export_community)?;
        }
        if !self.onboarding_type.is_unset() {
            map.serialize_entry("onboarding_type", &self.onboarding_type)?;
        }
        if !self.protocol.is_unset() {
            map.serialize_entry("protocol", &self.protocol)?;
        }
        if !self.qos.is_unset() {
            map.serialize_entry("qos", &self.qos)?;
        }
        map.serialize_entry("region", &self.region)?;
        if !self.secondary_ipsec_tunnel.is_unset() {
            map.serialize_entry("secondary_ipsec_tunnel", &self.secondary_ipsec_tunnel)?;
        }
        if !self.source_nat.is_unset() {
            map.serialize_entry("source_nat", &self.source_nat)?;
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
impl ServiceConnectionBaseModel {
    pub fn builder() -> ServiceConnectionBaseModelBuilder {
        <ServiceConnectionBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ServiceConnectionBaseModelBuilder {
    backup_sc: Patch<String>,
    bgp_peer: Patch<BgpPeerModel>,
    folder: Patch<String>,
    ipsec_tunnel: Option<String>,
    name: Option<String>,
    nat_pool: Patch<String>,
    no_export_community: Patch<NoExportCommunity>,
    onboarding_type: Optional<OnboardingType>,
    protocol: Patch<ProtocolModel>,
    qos: Patch<QosModel>,
    region: Option<String>,
    secondary_ipsec_tunnel: Patch<String>,
    source_nat: Patch<bool>,
    subnets: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl ServiceConnectionBaseModelBuilder {
    pub fn backup_sc(mut self, value: Patch<String>) -> Self {
        self.backup_sc = value;
        self
    }
    pub fn bgp_peer(mut self, value: Patch<BgpPeerModel>) -> Self {
        self.bgp_peer = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn ipsec_tunnel(mut self, value: String) -> Self {
        self.ipsec_tunnel = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn nat_pool(mut self, value: Patch<String>) -> Self {
        self.nat_pool = value;
        self
    }
    pub fn no_export_community(mut self, value: Patch<NoExportCommunity>) -> Self {
        self.no_export_community = value;
        self
    }
    pub fn onboarding_type(mut self, value: Optional<OnboardingType>) -> Self {
        self.onboarding_type = value;
        self
    }
    pub fn protocol(mut self, value: Patch<ProtocolModel>) -> Self {
        self.protocol = value;
        self
    }
    pub fn qos(mut self, value: Patch<QosModel>) -> Self {
        self.qos = value;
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
    pub fn source_nat(mut self, value: Patch<bool>) -> Self {
        self.source_nat = value;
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
    pub fn build(self) -> crate::Result<ServiceConnectionBaseModel> {
        Ok(ServiceConnectionBaseModel {
            backup_sc: self.backup_sc,
            bgp_peer: self.bgp_peer,
            folder: self.folder,
            ipsec_tunnel: self
                .ipsec_tunnel
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            nat_pool: self.nat_pool,
            no_export_community: self.no_export_community,
            onboarding_type: self.onboarding_type,
            protocol: self.protocol,
            qos: self.qos,
            region: self
                .region
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            secondary_ipsec_tunnel: self.secondary_ipsec_tunnel,
            source_nat: self.source_nat,
            subnets: self.subnets,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ServiceConnectionBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ServiceConnectionBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ServiceConnectionBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ServiceConnectionBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.service_connections.ServiceConnectionCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ServiceConnectionCreateModel {
    #[serde(rename = "backup_SC", default)]
    pub backup_sc: Patch<String>,
    #[serde(rename = "bgp_peer", default)]
    pub bgp_peer: Patch<BgpPeerModel>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "ipsec_tunnel")]
    pub ipsec_tunnel: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "nat_pool", default)]
    pub nat_pool: Patch<String>,
    #[serde(rename = "no_export_community", default)]
    pub no_export_community: Patch<NoExportCommunity>,
    #[serde(rename = "onboarding_type", default)]
    pub onboarding_type: Optional<OnboardingType>,
    #[serde(rename = "protocol", default)]
    pub protocol: Patch<ProtocolModel>,
    #[serde(rename = "qos", default)]
    pub qos: Patch<QosModel>,
    #[serde(rename = "region")]
    pub region: String,
    #[serde(rename = "secondary_ipsec_tunnel", default)]
    pub secondary_ipsec_tunnel: Patch<String>,
    #[serde(rename = "source_nat", default)]
    pub source_nat: Patch<bool>,
    #[serde(rename = "subnets", default)]
    pub subnets: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ServiceConnectionCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "backup_SC",
            "bgp_peer",
            "folder",
            "id",
            "ipsec_tunnel",
            "name",
            "nat_pool",
            "no_export_community",
            "onboarding_type",
            "protocol",
            "qos",
            "region",
            "secondary_ipsec_tunnel",
            "source_nat",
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
        if !self.backup_sc.is_unset() {
            map.serialize_entry("backup_SC", &self.backup_sc)?;
        }
        if !self.bgp_peer.is_unset() {
            map.serialize_entry("bgp_peer", &self.bgp_peer)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        map.serialize_entry("ipsec_tunnel", &self.ipsec_tunnel)?;
        map.serialize_entry("name", &self.name)?;
        if !self.nat_pool.is_unset() {
            map.serialize_entry("nat_pool", &self.nat_pool)?;
        }
        if !self.no_export_community.is_unset() {
            map.serialize_entry("no_export_community", &self.no_export_community)?;
        }
        if !self.onboarding_type.is_unset() {
            map.serialize_entry("onboarding_type", &self.onboarding_type)?;
        }
        if !self.protocol.is_unset() {
            map.serialize_entry("protocol", &self.protocol)?;
        }
        if !self.qos.is_unset() {
            map.serialize_entry("qos", &self.qos)?;
        }
        map.serialize_entry("region", &self.region)?;
        if !self.secondary_ipsec_tunnel.is_unset() {
            map.serialize_entry("secondary_ipsec_tunnel", &self.secondary_ipsec_tunnel)?;
        }
        if !self.source_nat.is_unset() {
            map.serialize_entry("source_nat", &self.source_nat)?;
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
impl ServiceConnectionCreateModel {
    pub fn builder() -> ServiceConnectionCreateModelBuilder {
        <ServiceConnectionCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ServiceConnectionCreateModelBuilder {
    backup_sc: Patch<String>,
    bgp_peer: Patch<BgpPeerModel>,
    folder: Patch<String>,
    id: Patch<String>,
    ipsec_tunnel: Option<String>,
    name: Option<String>,
    nat_pool: Patch<String>,
    no_export_community: Patch<NoExportCommunity>,
    onboarding_type: Optional<OnboardingType>,
    protocol: Patch<ProtocolModel>,
    qos: Patch<QosModel>,
    region: Option<String>,
    secondary_ipsec_tunnel: Patch<String>,
    source_nat: Patch<bool>,
    subnets: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl ServiceConnectionCreateModelBuilder {
    pub fn backup_sc(mut self, value: Patch<String>) -> Self {
        self.backup_sc = value;
        self
    }
    pub fn bgp_peer(mut self, value: Patch<BgpPeerModel>) -> Self {
        self.bgp_peer = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
        self
    }
    pub fn ipsec_tunnel(mut self, value: String) -> Self {
        self.ipsec_tunnel = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn nat_pool(mut self, value: Patch<String>) -> Self {
        self.nat_pool = value;
        self
    }
    pub fn no_export_community(mut self, value: Patch<NoExportCommunity>) -> Self {
        self.no_export_community = value;
        self
    }
    pub fn onboarding_type(mut self, value: Optional<OnboardingType>) -> Self {
        self.onboarding_type = value;
        self
    }
    pub fn protocol(mut self, value: Patch<ProtocolModel>) -> Self {
        self.protocol = value;
        self
    }
    pub fn qos(mut self, value: Patch<QosModel>) -> Self {
        self.qos = value;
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
    pub fn source_nat(mut self, value: Patch<bool>) -> Self {
        self.source_nat = value;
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
    pub fn build(self) -> crate::Result<ServiceConnectionCreateModel> {
        Ok(ServiceConnectionCreateModel {
            backup_sc: self.backup_sc,
            bgp_peer: self.bgp_peer,
            folder: self.folder,
            id: self.id,
            ipsec_tunnel: self
                .ipsec_tunnel
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            nat_pool: self.nat_pool,
            no_export_community: self.no_export_community,
            onboarding_type: self.onboarding_type,
            protocol: self.protocol,
            qos: self.qos,
            region: self
                .region
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            secondary_ipsec_tunnel: self.secondary_ipsec_tunnel,
            source_nat: self.source_nat,
            subnets: self.subnets,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ServiceConnectionCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ServiceConnectionCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ServiceConnectionCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ServiceConnectionCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.service_connections.ServiceConnectionResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ServiceConnectionResponseModel {
    #[serde(rename = "backup_SC", default)]
    pub backup_sc: Patch<String>,
    #[serde(rename = "bgp_peer", default)]
    pub bgp_peer: Patch<BgpPeerModel>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "ipsec_tunnel")]
    pub ipsec_tunnel: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "nat_pool", default)]
    pub nat_pool: Patch<String>,
    #[serde(rename = "no_export_community", default)]
    pub no_export_community: Patch<NoExportCommunity>,
    #[serde(rename = "onboarding_type", default)]
    pub onboarding_type: Optional<OnboardingType>,
    #[serde(rename = "protocol", default)]
    pub protocol: Patch<ProtocolModel>,
    #[serde(rename = "qos", default)]
    pub qos: Patch<QosModel>,
    #[serde(rename = "region")]
    pub region: String,
    #[serde(rename = "secondary_ipsec_tunnel", default)]
    pub secondary_ipsec_tunnel: Patch<String>,
    #[serde(rename = "source_nat", default)]
    pub source_nat: Patch<bool>,
    #[serde(rename = "subnets", default)]
    pub subnets: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ServiceConnectionResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "backup_SC",
            "bgp_peer",
            "folder",
            "id",
            "ipsec_tunnel",
            "name",
            "nat_pool",
            "no_export_community",
            "onboarding_type",
            "protocol",
            "qos",
            "region",
            "secondary_ipsec_tunnel",
            "source_nat",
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
        if !self.backup_sc.is_unset() {
            map.serialize_entry("backup_SC", &self.backup_sc)?;
        }
        if !self.bgp_peer.is_unset() {
            map.serialize_entry("bgp_peer", &self.bgp_peer)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("ipsec_tunnel", &self.ipsec_tunnel)?;
        map.serialize_entry("name", &self.name)?;
        if !self.nat_pool.is_unset() {
            map.serialize_entry("nat_pool", &self.nat_pool)?;
        }
        if !self.no_export_community.is_unset() {
            map.serialize_entry("no_export_community", &self.no_export_community)?;
        }
        if !self.onboarding_type.is_unset() {
            map.serialize_entry("onboarding_type", &self.onboarding_type)?;
        }
        if !self.protocol.is_unset() {
            map.serialize_entry("protocol", &self.protocol)?;
        }
        if !self.qos.is_unset() {
            map.serialize_entry("qos", &self.qos)?;
        }
        map.serialize_entry("region", &self.region)?;
        if !self.secondary_ipsec_tunnel.is_unset() {
            map.serialize_entry("secondary_ipsec_tunnel", &self.secondary_ipsec_tunnel)?;
        }
        if !self.source_nat.is_unset() {
            map.serialize_entry("source_nat", &self.source_nat)?;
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
impl ServiceConnectionResponseModel {
    pub fn builder() -> ServiceConnectionResponseModelBuilder {
        <ServiceConnectionResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ServiceConnectionResponseModelBuilder {
    backup_sc: Patch<String>,
    bgp_peer: Patch<BgpPeerModel>,
    folder: Patch<String>,
    id: Option<String>,
    ipsec_tunnel: Option<String>,
    name: Option<String>,
    nat_pool: Patch<String>,
    no_export_community: Patch<NoExportCommunity>,
    onboarding_type: Optional<OnboardingType>,
    protocol: Patch<ProtocolModel>,
    qos: Patch<QosModel>,
    region: Option<String>,
    secondary_ipsec_tunnel: Patch<String>,
    source_nat: Patch<bool>,
    subnets: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl ServiceConnectionResponseModelBuilder {
    pub fn backup_sc(mut self, value: Patch<String>) -> Self {
        self.backup_sc = value;
        self
    }
    pub fn bgp_peer(mut self, value: Patch<BgpPeerModel>) -> Self {
        self.bgp_peer = value;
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
    pub fn ipsec_tunnel(mut self, value: String) -> Self {
        self.ipsec_tunnel = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn nat_pool(mut self, value: Patch<String>) -> Self {
        self.nat_pool = value;
        self
    }
    pub fn no_export_community(mut self, value: Patch<NoExportCommunity>) -> Self {
        self.no_export_community = value;
        self
    }
    pub fn onboarding_type(mut self, value: Optional<OnboardingType>) -> Self {
        self.onboarding_type = value;
        self
    }
    pub fn protocol(mut self, value: Patch<ProtocolModel>) -> Self {
        self.protocol = value;
        self
    }
    pub fn qos(mut self, value: Patch<QosModel>) -> Self {
        self.qos = value;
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
    pub fn source_nat(mut self, value: Patch<bool>) -> Self {
        self.source_nat = value;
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
    pub fn build(self) -> crate::Result<ServiceConnectionResponseModel> {
        Ok(ServiceConnectionResponseModel {
            backup_sc: self.backup_sc,
            bgp_peer: self.bgp_peer,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ipsec_tunnel: self
                .ipsec_tunnel
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            nat_pool: self.nat_pool,
            no_export_community: self.no_export_community,
            onboarding_type: self.onboarding_type,
            protocol: self.protocol,
            qos: self.qos,
            region: self
                .region
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            secondary_ipsec_tunnel: self.secondary_ipsec_tunnel,
            source_nat: self.source_nat,
            subnets: self.subnets,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ServiceConnectionResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ServiceConnectionResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ServiceConnectionResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ServiceConnectionResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.service_connections.ServiceConnectionUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ServiceConnectionUpdateModel {
    #[serde(rename = "backup_SC", default)]
    pub backup_sc: Patch<String>,
    #[serde(rename = "bgp_peer", default)]
    pub bgp_peer: Patch<BgpPeerModel>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "ipsec_tunnel")]
    pub ipsec_tunnel: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "nat_pool", default)]
    pub nat_pool: Patch<String>,
    #[serde(rename = "no_export_community", default)]
    pub no_export_community: Patch<NoExportCommunity>,
    #[serde(rename = "onboarding_type", default)]
    pub onboarding_type: Optional<OnboardingType>,
    #[serde(rename = "protocol", default)]
    pub protocol: Patch<ProtocolModel>,
    #[serde(rename = "qos", default)]
    pub qos: Patch<QosModel>,
    #[serde(rename = "region")]
    pub region: String,
    #[serde(rename = "secondary_ipsec_tunnel", default)]
    pub secondary_ipsec_tunnel: Patch<String>,
    #[serde(rename = "source_nat", default)]
    pub source_nat: Patch<bool>,
    #[serde(rename = "subnets", default)]
    pub subnets: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ServiceConnectionUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "backup_SC",
            "bgp_peer",
            "folder",
            "id",
            "ipsec_tunnel",
            "name",
            "nat_pool",
            "no_export_community",
            "onboarding_type",
            "protocol",
            "qos",
            "region",
            "secondary_ipsec_tunnel",
            "source_nat",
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
        if !self.backup_sc.is_unset() {
            map.serialize_entry("backup_SC", &self.backup_sc)?;
        }
        if !self.bgp_peer.is_unset() {
            map.serialize_entry("bgp_peer", &self.bgp_peer)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("ipsec_tunnel", &self.ipsec_tunnel)?;
        map.serialize_entry("name", &self.name)?;
        if !self.nat_pool.is_unset() {
            map.serialize_entry("nat_pool", &self.nat_pool)?;
        }
        if !self.no_export_community.is_unset() {
            map.serialize_entry("no_export_community", &self.no_export_community)?;
        }
        if !self.onboarding_type.is_unset() {
            map.serialize_entry("onboarding_type", &self.onboarding_type)?;
        }
        if !self.protocol.is_unset() {
            map.serialize_entry("protocol", &self.protocol)?;
        }
        if !self.qos.is_unset() {
            map.serialize_entry("qos", &self.qos)?;
        }
        map.serialize_entry("region", &self.region)?;
        if !self.secondary_ipsec_tunnel.is_unset() {
            map.serialize_entry("secondary_ipsec_tunnel", &self.secondary_ipsec_tunnel)?;
        }
        if !self.source_nat.is_unset() {
            map.serialize_entry("source_nat", &self.source_nat)?;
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
impl ServiceConnectionUpdateModel {
    pub fn builder() -> ServiceConnectionUpdateModelBuilder {
        <ServiceConnectionUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ServiceConnectionUpdateModelBuilder {
    backup_sc: Patch<String>,
    bgp_peer: Patch<BgpPeerModel>,
    folder: Patch<String>,
    id: Option<String>,
    ipsec_tunnel: Option<String>,
    name: Option<String>,
    nat_pool: Patch<String>,
    no_export_community: Patch<NoExportCommunity>,
    onboarding_type: Optional<OnboardingType>,
    protocol: Patch<ProtocolModel>,
    qos: Patch<QosModel>,
    region: Option<String>,
    secondary_ipsec_tunnel: Patch<String>,
    source_nat: Patch<bool>,
    subnets: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl ServiceConnectionUpdateModelBuilder {
    pub fn backup_sc(mut self, value: Patch<String>) -> Self {
        self.backup_sc = value;
        self
    }
    pub fn bgp_peer(mut self, value: Patch<BgpPeerModel>) -> Self {
        self.bgp_peer = value;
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
    pub fn ipsec_tunnel(mut self, value: String) -> Self {
        self.ipsec_tunnel = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn nat_pool(mut self, value: Patch<String>) -> Self {
        self.nat_pool = value;
        self
    }
    pub fn no_export_community(mut self, value: Patch<NoExportCommunity>) -> Self {
        self.no_export_community = value;
        self
    }
    pub fn onboarding_type(mut self, value: Optional<OnboardingType>) -> Self {
        self.onboarding_type = value;
        self
    }
    pub fn protocol(mut self, value: Patch<ProtocolModel>) -> Self {
        self.protocol = value;
        self
    }
    pub fn qos(mut self, value: Patch<QosModel>) -> Self {
        self.qos = value;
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
    pub fn source_nat(mut self, value: Patch<bool>) -> Self {
        self.source_nat = value;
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
    pub fn build(self) -> crate::Result<ServiceConnectionUpdateModel> {
        Ok(ServiceConnectionUpdateModel {
            backup_sc: self.backup_sc,
            bgp_peer: self.bgp_peer,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ipsec_tunnel: self
                .ipsec_tunnel
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            nat_pool: self.nat_pool,
            no_export_community: self.no_export_community,
            onboarding_type: self.onboarding_type,
            protocol: self.protocol,
            qos: self.qos,
            region: self
                .region
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            secondary_ipsec_tunnel: self.secondary_ipsec_tunnel,
            source_nat: self.source_nat,
            subnets: self.subnets,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ServiceConnectionUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ServiceConnectionUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ServiceConnectionUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ServiceConnectionUpdateModel([REDACTED])")
    }
}
