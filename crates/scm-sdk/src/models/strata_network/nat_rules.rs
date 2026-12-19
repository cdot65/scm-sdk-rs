//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.network.nat_rules`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.network.nat_rules.BiDirectional`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum BiDirectional {
    Yes,
    No,
    Unknown(String),
}
impl BiDirectional {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Yes => "yes",
            Self::No => "no",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for BiDirectional {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for BiDirectional {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "yes" => Self::Yes,
            "no" => Self::No,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for BiDirectional {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BiDirectional([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.network.nat_rules.DistributionMethod`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DistributionMethod {
    RoundRobin,
    SourceIpHash,
    IpModulo,
    IpHash,
    LeastSessions,
    Unknown(String),
}
impl DistributionMethod {
    pub fn as_str(&self) -> &str {
        match self {
            Self::RoundRobin => "round-robin",
            Self::SourceIpHash => "source-ip-hash",
            Self::IpModulo => "ip-modulo",
            Self::IpHash => "ip-hash",
            Self::LeastSessions => "least-sessions",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for DistributionMethod {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DistributionMethod {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "round-robin" => Self::RoundRobin,
            "source-ip-hash" => Self::SourceIpHash,
            "ip-modulo" => Self::IpModulo,
            "ip-hash" => Self::IpHash,
            "least-sessions" => Self::LeastSessions,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DistributionMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DistributionMethod([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.network.nat_rules.DnsRewriteDirection`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DnsRewriteDirection {
    Reverse,
    Forward,
    Unknown(String),
}
impl DnsRewriteDirection {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Reverse => "reverse",
            Self::Forward => "forward",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for DnsRewriteDirection {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DnsRewriteDirection {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "reverse" => Self::Reverse,
            "forward" => Self::Forward,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DnsRewriteDirection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DnsRewriteDirection([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.network.nat_rules.NatMoveDestination`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum NatMoveDestination {
    Top,
    Bottom,
    Before,
    After,
    Unknown(String),
}
impl NatMoveDestination {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Top => "top",
            Self::Bottom => "bottom",
            Self::Before => "before",
            Self::After => "after",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for NatMoveDestination {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for NatMoveDestination {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "top" => Self::Top,
            "bottom" => Self::Bottom,
            "before" => Self::Before,
            "after" => Self::After,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for NatMoveDestination {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NatMoveDestination([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.network.nat_rules.NatRulebase`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum NatRulebase {
    Pre,
    Post,
    Unknown(String),
}
impl NatRulebase {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Pre => "pre",
            Self::Post => "post",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for NatRulebase {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for NatRulebase {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "pre" => Self::Pre,
            "post" => Self::Post,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for NatRulebase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NatRulebase([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.network.nat_rules.NatType`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum NatType {
    Ipv4,
    Nat64,
    Nptv6,
    Unknown(String),
}
impl NatType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Ipv4 => "ipv4",
            Self::Nat64 => "nat64",
            Self::Nptv6 => "nptv6",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for NatType {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for NatType {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "ipv4" => Self::Ipv4,
            "nat64" => Self::Nat64,
            "nptv6" => Self::Nptv6,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for NatType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NatType([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.nat_rules.DestinationTranslation`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DestinationTranslation {
    #[serde(rename = "dns_rewrite", default)]
    pub dns_rewrite: Patch<DnsRewrite>,
    #[serde(rename = "translated_address", default)]
    pub translated_address: Patch<String>,
    #[serde(rename = "translated_port", default)]
    pub translated_port: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DestinationTranslation {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["dns_rewrite", "translated_address", "translated_port"];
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
        if !self.dns_rewrite.is_unset() {
            map.serialize_entry("dns_rewrite", &self.dns_rewrite)?;
        }
        if !self.translated_address.is_unset() {
            map.serialize_entry("translated_address", &self.translated_address)?;
        }
        if !self.translated_port.is_unset() {
            map.serialize_entry("translated_port", &self.translated_port)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DestinationTranslation {
    pub fn builder() -> DestinationTranslationBuilder {
        <DestinationTranslationBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DestinationTranslationBuilder {
    dns_rewrite: Patch<DnsRewrite>,
    translated_address: Patch<String>,
    translated_port: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl DestinationTranslationBuilder {
    pub fn dns_rewrite(mut self, value: Patch<DnsRewrite>) -> Self {
        self.dns_rewrite = value;
        self
    }
    pub fn translated_address(mut self, value: Patch<String>) -> Self {
        self.translated_address = value;
        self
    }
    pub fn translated_port(mut self, value: Patch<i64>) -> Self {
        self.translated_port = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DestinationTranslation> {
        Ok(DestinationTranslation {
            dns_rewrite: self.dns_rewrite,
            translated_address: self.translated_address,
            translated_port: self.translated_port,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DestinationTranslationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DestinationTranslationBuilder([REDACTED])")
    }
}
impl fmt::Debug for DestinationTranslation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DestinationTranslation([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.nat_rules.DnsRewrite`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DnsRewrite {
    #[serde(rename = "direction")]
    pub direction: DnsRewriteDirection,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DnsRewrite {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["direction"];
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
        map.serialize_entry("direction", &self.direction)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DnsRewrite {
    pub fn builder() -> DnsRewriteBuilder {
        <DnsRewriteBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DnsRewriteBuilder {
    direction: Option<DnsRewriteDirection>,
    extensions: Extensions<JsonValue>,
}
impl DnsRewriteBuilder {
    pub fn direction(mut self, value: DnsRewriteDirection) -> Self {
        self.direction = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DnsRewrite> {
        Ok(DnsRewrite {
            direction: self
                .direction
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DnsRewriteBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DnsRewriteBuilder([REDACTED])")
    }
}
impl fmt::Debug for DnsRewrite {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DnsRewrite([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.nat_rules.DynamicIp`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DynamicIp {
    #[serde(rename = "fallback_address", default)]
    pub fallback_address: Patch<Vec<String>>,
    #[serde(rename = "fallback_interface", default)]
    pub fallback_interface: Patch<String>,
    #[serde(rename = "fallback_ip", default)]
    pub fallback_ip: Patch<String>,
    #[serde(rename = "fallback_type", default)]
    pub fallback_type: Patch<String>,
    #[serde(rename = "translated_address")]
    pub translated_address: Vec<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DynamicIp {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "fallback_address",
            "fallback_interface",
            "fallback_ip",
            "fallback_type",
            "translated_address",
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
        if !self.fallback_address.is_unset() {
            map.serialize_entry("fallback_address", &self.fallback_address)?;
        }
        if !self.fallback_interface.is_unset() {
            map.serialize_entry("fallback_interface", &self.fallback_interface)?;
        }
        if !self.fallback_ip.is_unset() {
            map.serialize_entry("fallback_ip", &self.fallback_ip)?;
        }
        if !self.fallback_type.is_unset() {
            map.serialize_entry("fallback_type", &self.fallback_type)?;
        }
        map.serialize_entry("translated_address", &self.translated_address)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DynamicIp {
    pub fn builder() -> DynamicIpBuilder {
        <DynamicIpBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DynamicIpBuilder {
    fallback_address: Patch<Vec<String>>,
    fallback_interface: Patch<String>,
    fallback_ip: Patch<String>,
    fallback_type: Patch<String>,
    translated_address: Option<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl DynamicIpBuilder {
    pub fn fallback_address(mut self, value: Patch<Vec<String>>) -> Self {
        self.fallback_address = value;
        self
    }
    pub fn fallback_interface(mut self, value: Patch<String>) -> Self {
        self.fallback_interface = value;
        self
    }
    pub fn fallback_ip(mut self, value: Patch<String>) -> Self {
        self.fallback_ip = value;
        self
    }
    pub fn fallback_type(mut self, value: Patch<String>) -> Self {
        self.fallback_type = value;
        self
    }
    pub fn translated_address(mut self, value: Vec<String>) -> Self {
        self.translated_address = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DynamicIp> {
        Ok(DynamicIp {
            fallback_address: self.fallback_address,
            fallback_interface: self.fallback_interface,
            fallback_ip: self.fallback_ip,
            fallback_type: self.fallback_type,
            translated_address: self
                .translated_address
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DynamicIpBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DynamicIpBuilder([REDACTED])")
    }
}
impl fmt::Debug for DynamicIp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DynamicIp([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.nat_rules.DynamicIpAndPort`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DynamicIpAndPort {
    #[serde(rename = "interface_address", default)]
    pub interface_address: Patch<InterfaceAddress>,
    #[serde(rename = "translated_address", default)]
    pub translated_address: Patch<Vec<String>>,
    #[serde(rename = "type", default)]
    pub r#type: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DynamicIpAndPort {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["interface_address", "translated_address", "type"];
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
        if !self.interface_address.is_unset() {
            map.serialize_entry("interface_address", &self.interface_address)?;
        }
        if !self.translated_address.is_unset() {
            map.serialize_entry("translated_address", &self.translated_address)?;
        }
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DynamicIpAndPort {
    pub fn builder() -> DynamicIpAndPortBuilder {
        <DynamicIpAndPortBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DynamicIpAndPortBuilder {
    interface_address: Patch<InterfaceAddress>,
    translated_address: Patch<Vec<String>>,
    r#type: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl DynamicIpAndPortBuilder {
    pub fn interface_address(mut self, value: Patch<InterfaceAddress>) -> Self {
        self.interface_address = value;
        self
    }
    pub fn translated_address(mut self, value: Patch<Vec<String>>) -> Self {
        self.translated_address = value;
        self
    }
    pub fn r#type(mut self, value: Optional<String>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DynamicIpAndPort> {
        Ok(DynamicIpAndPort {
            interface_address: self.interface_address,
            translated_address: self.translated_address,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DynamicIpAndPortBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DynamicIpAndPortBuilder([REDACTED])")
    }
}
impl fmt::Debug for DynamicIpAndPort {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DynamicIpAndPort([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.nat_rules.DynamicIpAndPortInterfaceAddress`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DynamicIpAndPortInterfaceAddress {
    #[serde(rename = "floating_ip", default)]
    pub floating_ip: Patch<String>,
    #[serde(rename = "interface")]
    pub interface: String,
    #[serde(rename = "ip", default)]
    pub ip: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DynamicIpAndPortInterfaceAddress {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["floating_ip", "interface", "ip"];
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
        if !self.floating_ip.is_unset() {
            map.serialize_entry("floating_ip", &self.floating_ip)?;
        }
        map.serialize_entry("interface", &self.interface)?;
        if !self.ip.is_unset() {
            map.serialize_entry("ip", &self.ip)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DynamicIpAndPortInterfaceAddress {
    pub fn builder() -> DynamicIpAndPortInterfaceAddressBuilder {
        <DynamicIpAndPortInterfaceAddressBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DynamicIpAndPortInterfaceAddressBuilder {
    floating_ip: Patch<String>,
    interface: Option<String>,
    ip: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl DynamicIpAndPortInterfaceAddressBuilder {
    pub fn floating_ip(mut self, value: Patch<String>) -> Self {
        self.floating_ip = value;
        self
    }
    pub fn interface(mut self, value: String) -> Self {
        self.interface = Some(value);
        self
    }
    pub fn ip(mut self, value: Patch<String>) -> Self {
        self.ip = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DynamicIpAndPortInterfaceAddress> {
        Ok(DynamicIpAndPortInterfaceAddress {
            floating_ip: self.floating_ip,
            interface: self
                .interface
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ip: self.ip,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DynamicIpAndPortInterfaceAddressBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DynamicIpAndPortInterfaceAddressBuilder([REDACTED])")
    }
}
impl fmt::Debug for DynamicIpAndPortInterfaceAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DynamicIpAndPortInterfaceAddress([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.nat_rules.DynamicIpAndPortTranslatedAddress`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DynamicIpAndPortTranslatedAddress {
    #[serde(rename = "translated_address")]
    pub translated_address: Vec<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DynamicIpAndPortTranslatedAddress {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["translated_address"];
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
        map.serialize_entry("translated_address", &self.translated_address)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DynamicIpAndPortTranslatedAddress {
    pub fn builder() -> DynamicIpAndPortTranslatedAddressBuilder {
        <DynamicIpAndPortTranslatedAddressBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DynamicIpAndPortTranslatedAddressBuilder {
    translated_address: Option<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl DynamicIpAndPortTranslatedAddressBuilder {
    pub fn translated_address(mut self, value: Vec<String>) -> Self {
        self.translated_address = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DynamicIpAndPortTranslatedAddress> {
        Ok(DynamicIpAndPortTranslatedAddress {
            translated_address: self
                .translated_address
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DynamicIpAndPortTranslatedAddressBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DynamicIpAndPortTranslatedAddressBuilder([REDACTED])")
    }
}
impl fmt::Debug for DynamicIpAndPortTranslatedAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DynamicIpAndPortTranslatedAddress([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.nat_rules.InterfaceAddress`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct InterfaceAddress {
    #[serde(rename = "floating_ip", default)]
    pub floating_ip: Patch<String>,
    #[serde(rename = "interface")]
    pub interface: String,
    #[serde(rename = "ip", default)]
    pub ip: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for InterfaceAddress {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["floating_ip", "interface", "ip"];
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
        if !self.floating_ip.is_unset() {
            map.serialize_entry("floating_ip", &self.floating_ip)?;
        }
        map.serialize_entry("interface", &self.interface)?;
        if !self.ip.is_unset() {
            map.serialize_entry("ip", &self.ip)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl InterfaceAddress {
    pub fn builder() -> InterfaceAddressBuilder {
        <InterfaceAddressBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct InterfaceAddressBuilder {
    floating_ip: Patch<String>,
    interface: Option<String>,
    ip: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl InterfaceAddressBuilder {
    pub fn floating_ip(mut self, value: Patch<String>) -> Self {
        self.floating_ip = value;
        self
    }
    pub fn interface(mut self, value: String) -> Self {
        self.interface = Some(value);
        self
    }
    pub fn ip(mut self, value: Patch<String>) -> Self {
        self.ip = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<InterfaceAddress> {
        Ok(InterfaceAddress {
            floating_ip: self.floating_ip,
            interface: self
                .interface
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ip: self.ip,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for InterfaceAddressBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InterfaceAddressBuilder([REDACTED])")
    }
}
impl fmt::Debug for InterfaceAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InterfaceAddress([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.nat_rules.NatRuleBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct NatRuleBaseModel {
    #[serde(rename = "active_active_device_binding", default)]
    pub active_active_device_binding: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "destination", default)]
    pub destination: Optional<Vec<String>>,
    #[serde(rename = "destination_translation", default)]
    pub destination_translation: Patch<DestinationTranslation>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "disabled", default)]
    pub disabled: Optional<bool>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "from", default)]
    pub from: Optional<Vec<String>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "nat_type", default)]
    pub nat_type: Optional<NatType>,
    #[serde(rename = "service", default)]
    pub service: Patch<String>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "source", default)]
    pub source: Optional<Vec<String>>,
    #[serde(rename = "source_translation", default)]
    pub source_translation: Patch<SourceTranslation>,
    #[serde(rename = "tag", default)]
    pub tag: Optional<Vec<String>>,
    #[serde(rename = "to", default)]
    pub to: Optional<Vec<String>>,
    #[serde(rename = "to_interface", default)]
    pub to_interface: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for NatRuleBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "active_active_device_binding",
            "description",
            "destination",
            "destination_translation",
            "device",
            "disabled",
            "folder",
            "from",
            "name",
            "nat_type",
            "service",
            "snippet",
            "source",
            "source_translation",
            "tag",
            "to",
            "to_interface",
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
        if !self.active_active_device_binding.is_unset() {
            map.serialize_entry(
                "active_active_device_binding",
                &self.active_active_device_binding,
            )?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.destination.is_unset() {
            map.serialize_entry("destination", &self.destination)?;
        }
        if !self.destination_translation.is_unset() {
            map.serialize_entry("destination_translation", &self.destination_translation)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.disabled.is_unset() {
            map.serialize_entry("disabled", &self.disabled)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.from.is_unset() {
            map.serialize_entry("from", &self.from)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.nat_type.is_unset() {
            map.serialize_entry("nat_type", &self.nat_type)?;
        }
        if !self.service.is_unset() {
            map.serialize_entry("service", &self.service)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.source.is_unset() {
            map.serialize_entry("source", &self.source)?;
        }
        if !self.source_translation.is_unset() {
            map.serialize_entry("source_translation", &self.source_translation)?;
        }
        if !self.tag.is_unset() {
            map.serialize_entry("tag", &self.tag)?;
        }
        if !self.to.is_unset() {
            map.serialize_entry("to", &self.to)?;
        }
        if !self.to_interface.is_unset() {
            map.serialize_entry("to_interface", &self.to_interface)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl NatRuleBaseModel {
    pub fn builder() -> NatRuleBaseModelBuilder {
        <NatRuleBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct NatRuleBaseModelBuilder {
    active_active_device_binding: Patch<String>,
    description: Patch<String>,
    destination: Optional<Vec<String>>,
    destination_translation: Patch<DestinationTranslation>,
    device: Patch<String>,
    disabled: Optional<bool>,
    folder: Patch<String>,
    from: Optional<Vec<String>>,
    name: Option<String>,
    nat_type: Optional<NatType>,
    service: Patch<String>,
    snippet: Patch<String>,
    source: Optional<Vec<String>>,
    source_translation: Patch<SourceTranslation>,
    tag: Optional<Vec<String>>,
    to: Optional<Vec<String>>,
    to_interface: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl NatRuleBaseModelBuilder {
    pub fn active_active_device_binding(mut self, value: Patch<String>) -> Self {
        self.active_active_device_binding = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn destination(mut self, value: Optional<Vec<String>>) -> Self {
        self.destination = value;
        self
    }
    pub fn destination_translation(mut self, value: Patch<DestinationTranslation>) -> Self {
        self.destination_translation = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn disabled(mut self, value: Optional<bool>) -> Self {
        self.disabled = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn from(mut self, value: Optional<Vec<String>>) -> Self {
        self.from = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn nat_type(mut self, value: Optional<NatType>) -> Self {
        self.nat_type = value;
        self
    }
    pub fn service(mut self, value: Patch<String>) -> Self {
        self.service = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn source(mut self, value: Optional<Vec<String>>) -> Self {
        self.source = value;
        self
    }
    pub fn source_translation(mut self, value: Patch<SourceTranslation>) -> Self {
        self.source_translation = value;
        self
    }
    pub fn tag(mut self, value: Optional<Vec<String>>) -> Self {
        self.tag = value;
        self
    }
    pub fn to(mut self, value: Optional<Vec<String>>) -> Self {
        self.to = value;
        self
    }
    pub fn to_interface(mut self, value: Patch<String>) -> Self {
        self.to_interface = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<NatRuleBaseModel> {
        Ok(NatRuleBaseModel {
            active_active_device_binding: self.active_active_device_binding,
            description: self.description,
            destination: self.destination,
            destination_translation: self.destination_translation,
            device: self.device,
            disabled: self.disabled,
            folder: self.folder,
            from: self.from,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            nat_type: self.nat_type,
            service: self.service,
            snippet: self.snippet,
            source: self.source,
            source_translation: self.source_translation,
            tag: self.tag,
            to: self.to,
            to_interface: self.to_interface,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for NatRuleBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NatRuleBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for NatRuleBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NatRuleBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.nat_rules.NatRuleCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct NatRuleCreateModel {
    #[serde(rename = "active_active_device_binding", default)]
    pub active_active_device_binding: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "destination", default)]
    pub destination: Optional<Vec<String>>,
    #[serde(rename = "destination_translation", default)]
    pub destination_translation: Patch<DestinationTranslation>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "disabled", default)]
    pub disabled: Optional<bool>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "from", default)]
    pub from: Optional<Vec<String>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "nat_type", default)]
    pub nat_type: Optional<NatType>,
    #[serde(rename = "service", default)]
    pub service: Patch<String>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "source", default)]
    pub source: Optional<Vec<String>>,
    #[serde(rename = "source_translation", default)]
    pub source_translation: Patch<SourceTranslation>,
    #[serde(rename = "tag", default)]
    pub tag: Optional<Vec<String>>,
    #[serde(rename = "to", default)]
    pub to: Optional<Vec<String>>,
    #[serde(rename = "to_interface", default)]
    pub to_interface: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for NatRuleCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "active_active_device_binding",
            "description",
            "destination",
            "destination_translation",
            "device",
            "disabled",
            "folder",
            "from",
            "name",
            "nat_type",
            "service",
            "snippet",
            "source",
            "source_translation",
            "tag",
            "to",
            "to_interface",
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
        if !self.active_active_device_binding.is_unset() {
            map.serialize_entry(
                "active_active_device_binding",
                &self.active_active_device_binding,
            )?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.destination.is_unset() {
            map.serialize_entry("destination", &self.destination)?;
        }
        if !self.destination_translation.is_unset() {
            map.serialize_entry("destination_translation", &self.destination_translation)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.disabled.is_unset() {
            map.serialize_entry("disabled", &self.disabled)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.from.is_unset() {
            map.serialize_entry("from", &self.from)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.nat_type.is_unset() {
            map.serialize_entry("nat_type", &self.nat_type)?;
        }
        if !self.service.is_unset() {
            map.serialize_entry("service", &self.service)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.source.is_unset() {
            map.serialize_entry("source", &self.source)?;
        }
        if !self.source_translation.is_unset() {
            map.serialize_entry("source_translation", &self.source_translation)?;
        }
        if !self.tag.is_unset() {
            map.serialize_entry("tag", &self.tag)?;
        }
        if !self.to.is_unset() {
            map.serialize_entry("to", &self.to)?;
        }
        if !self.to_interface.is_unset() {
            map.serialize_entry("to_interface", &self.to_interface)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl NatRuleCreateModel {
    pub fn builder() -> NatRuleCreateModelBuilder {
        <NatRuleCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct NatRuleCreateModelBuilder {
    active_active_device_binding: Patch<String>,
    description: Patch<String>,
    destination: Optional<Vec<String>>,
    destination_translation: Patch<DestinationTranslation>,
    device: Patch<String>,
    disabled: Optional<bool>,
    folder: Patch<String>,
    from: Optional<Vec<String>>,
    name: Option<String>,
    nat_type: Optional<NatType>,
    service: Patch<String>,
    snippet: Patch<String>,
    source: Optional<Vec<String>>,
    source_translation: Patch<SourceTranslation>,
    tag: Optional<Vec<String>>,
    to: Optional<Vec<String>>,
    to_interface: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl NatRuleCreateModelBuilder {
    pub fn active_active_device_binding(mut self, value: Patch<String>) -> Self {
        self.active_active_device_binding = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn destination(mut self, value: Optional<Vec<String>>) -> Self {
        self.destination = value;
        self
    }
    pub fn destination_translation(mut self, value: Patch<DestinationTranslation>) -> Self {
        self.destination_translation = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn disabled(mut self, value: Optional<bool>) -> Self {
        self.disabled = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn from(mut self, value: Optional<Vec<String>>) -> Self {
        self.from = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn nat_type(mut self, value: Optional<NatType>) -> Self {
        self.nat_type = value;
        self
    }
    pub fn service(mut self, value: Patch<String>) -> Self {
        self.service = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn source(mut self, value: Optional<Vec<String>>) -> Self {
        self.source = value;
        self
    }
    pub fn source_translation(mut self, value: Patch<SourceTranslation>) -> Self {
        self.source_translation = value;
        self
    }
    pub fn tag(mut self, value: Optional<Vec<String>>) -> Self {
        self.tag = value;
        self
    }
    pub fn to(mut self, value: Optional<Vec<String>>) -> Self {
        self.to = value;
        self
    }
    pub fn to_interface(mut self, value: Patch<String>) -> Self {
        self.to_interface = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<NatRuleCreateModel> {
        Ok(NatRuleCreateModel {
            active_active_device_binding: self.active_active_device_binding,
            description: self.description,
            destination: self.destination,
            destination_translation: self.destination_translation,
            device: self.device,
            disabled: self.disabled,
            folder: self.folder,
            from: self.from,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            nat_type: self.nat_type,
            service: self.service,
            snippet: self.snippet,
            source: self.source,
            source_translation: self.source_translation,
            tag: self.tag,
            to: self.to,
            to_interface: self.to_interface,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for NatRuleCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NatRuleCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for NatRuleCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NatRuleCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.nat_rules.NatRuleMoveModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct NatRuleMoveModel {
    #[serde(rename = "destination")]
    pub destination: NatMoveDestination,
    #[serde(rename = "destination_rule", default)]
    pub destination_rule: Patch<String>,
    #[serde(rename = "rulebase")]
    pub rulebase: NatRulebase,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for NatRuleMoveModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["destination", "destination_rule", "rulebase"];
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
        map.serialize_entry("destination", &self.destination)?;
        if !self.destination_rule.is_unset() {
            map.serialize_entry("destination_rule", &self.destination_rule)?;
        }
        map.serialize_entry("rulebase", &self.rulebase)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl NatRuleMoveModel {
    pub fn builder() -> NatRuleMoveModelBuilder {
        <NatRuleMoveModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct NatRuleMoveModelBuilder {
    destination: Option<NatMoveDestination>,
    destination_rule: Patch<String>,
    rulebase: Option<NatRulebase>,
    extensions: Extensions<JsonValue>,
}
impl NatRuleMoveModelBuilder {
    pub fn destination(mut self, value: NatMoveDestination) -> Self {
        self.destination = Some(value);
        self
    }
    pub fn destination_rule(mut self, value: Patch<String>) -> Self {
        self.destination_rule = value;
        self
    }
    pub fn rulebase(mut self, value: NatRulebase) -> Self {
        self.rulebase = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<NatRuleMoveModel> {
        Ok(NatRuleMoveModel {
            destination: self
                .destination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            destination_rule: self.destination_rule,
            rulebase: self
                .rulebase
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for NatRuleMoveModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NatRuleMoveModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for NatRuleMoveModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NatRuleMoveModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.nat_rules.NatRuleResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct NatRuleResponseModel {
    #[serde(rename = "active_active_device_binding", default)]
    pub active_active_device_binding: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "destination", default)]
    pub destination: Optional<Vec<String>>,
    #[serde(rename = "destination_translation", default)]
    pub destination_translation: Patch<DestinationTranslation>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "disabled", default)]
    pub disabled: Optional<bool>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "from", default)]
    pub from: Optional<Vec<String>>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "nat_type", default)]
    pub nat_type: Optional<NatType>,
    #[serde(rename = "service", default)]
    pub service: Patch<String>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "source", default)]
    pub source: Optional<Vec<String>>,
    #[serde(rename = "source_translation", default)]
    pub source_translation: Patch<SourceTranslation>,
    #[serde(rename = "tag", default)]
    pub tag: Optional<Vec<String>>,
    #[serde(rename = "to", default)]
    pub to: Optional<Vec<String>>,
    #[serde(rename = "to_interface", default)]
    pub to_interface: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for NatRuleResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "active_active_device_binding",
            "description",
            "destination",
            "destination_translation",
            "device",
            "disabled",
            "folder",
            "from",
            "id",
            "name",
            "nat_type",
            "service",
            "snippet",
            "source",
            "source_translation",
            "tag",
            "to",
            "to_interface",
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
        if !self.active_active_device_binding.is_unset() {
            map.serialize_entry(
                "active_active_device_binding",
                &self.active_active_device_binding,
            )?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.destination.is_unset() {
            map.serialize_entry("destination", &self.destination)?;
        }
        if !self.destination_translation.is_unset() {
            map.serialize_entry("destination_translation", &self.destination_translation)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.disabled.is_unset() {
            map.serialize_entry("disabled", &self.disabled)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.from.is_unset() {
            map.serialize_entry("from", &self.from)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        if !self.nat_type.is_unset() {
            map.serialize_entry("nat_type", &self.nat_type)?;
        }
        if !self.service.is_unset() {
            map.serialize_entry("service", &self.service)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.source.is_unset() {
            map.serialize_entry("source", &self.source)?;
        }
        if !self.source_translation.is_unset() {
            map.serialize_entry("source_translation", &self.source_translation)?;
        }
        if !self.tag.is_unset() {
            map.serialize_entry("tag", &self.tag)?;
        }
        if !self.to.is_unset() {
            map.serialize_entry("to", &self.to)?;
        }
        if !self.to_interface.is_unset() {
            map.serialize_entry("to_interface", &self.to_interface)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl NatRuleResponseModel {
    pub fn builder() -> NatRuleResponseModelBuilder {
        <NatRuleResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct NatRuleResponseModelBuilder {
    active_active_device_binding: Patch<String>,
    description: Patch<String>,
    destination: Optional<Vec<String>>,
    destination_translation: Patch<DestinationTranslation>,
    device: Patch<String>,
    disabled: Optional<bool>,
    folder: Patch<String>,
    from: Optional<Vec<String>>,
    id: Option<String>,
    name: Option<String>,
    nat_type: Optional<NatType>,
    service: Patch<String>,
    snippet: Patch<String>,
    source: Optional<Vec<String>>,
    source_translation: Patch<SourceTranslation>,
    tag: Optional<Vec<String>>,
    to: Optional<Vec<String>>,
    to_interface: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl NatRuleResponseModelBuilder {
    pub fn active_active_device_binding(mut self, value: Patch<String>) -> Self {
        self.active_active_device_binding = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn destination(mut self, value: Optional<Vec<String>>) -> Self {
        self.destination = value;
        self
    }
    pub fn destination_translation(mut self, value: Patch<DestinationTranslation>) -> Self {
        self.destination_translation = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn disabled(mut self, value: Optional<bool>) -> Self {
        self.disabled = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn from(mut self, value: Optional<Vec<String>>) -> Self {
        self.from = value;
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
    pub fn nat_type(mut self, value: Optional<NatType>) -> Self {
        self.nat_type = value;
        self
    }
    pub fn service(mut self, value: Patch<String>) -> Self {
        self.service = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn source(mut self, value: Optional<Vec<String>>) -> Self {
        self.source = value;
        self
    }
    pub fn source_translation(mut self, value: Patch<SourceTranslation>) -> Self {
        self.source_translation = value;
        self
    }
    pub fn tag(mut self, value: Optional<Vec<String>>) -> Self {
        self.tag = value;
        self
    }
    pub fn to(mut self, value: Optional<Vec<String>>) -> Self {
        self.to = value;
        self
    }
    pub fn to_interface(mut self, value: Patch<String>) -> Self {
        self.to_interface = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<NatRuleResponseModel> {
        Ok(NatRuleResponseModel {
            active_active_device_binding: self.active_active_device_binding,
            description: self.description,
            destination: self.destination,
            destination_translation: self.destination_translation,
            device: self.device,
            disabled: self.disabled,
            folder: self.folder,
            from: self.from,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            nat_type: self.nat_type,
            service: self.service,
            snippet: self.snippet,
            source: self.source,
            source_translation: self.source_translation,
            tag: self.tag,
            to: self.to,
            to_interface: self.to_interface,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for NatRuleResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NatRuleResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for NatRuleResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NatRuleResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.nat_rules.NatRuleUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct NatRuleUpdateModel {
    #[serde(rename = "active_active_device_binding", default)]
    pub active_active_device_binding: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "destination", default)]
    pub destination: Optional<Vec<String>>,
    #[serde(rename = "destination_translation", default)]
    pub destination_translation: Patch<DestinationTranslation>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "disabled", default)]
    pub disabled: Optional<bool>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "from", default)]
    pub from: Optional<Vec<String>>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "nat_type", default)]
    pub nat_type: Optional<NatType>,
    #[serde(rename = "service", default)]
    pub service: Patch<String>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "source", default)]
    pub source: Optional<Vec<String>>,
    #[serde(rename = "source_translation", default)]
    pub source_translation: Patch<SourceTranslation>,
    #[serde(rename = "tag", default)]
    pub tag: Optional<Vec<String>>,
    #[serde(rename = "to", default)]
    pub to: Optional<Vec<String>>,
    #[serde(rename = "to_interface", default)]
    pub to_interface: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for NatRuleUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "active_active_device_binding",
            "description",
            "destination",
            "destination_translation",
            "device",
            "disabled",
            "folder",
            "from",
            "id",
            "name",
            "nat_type",
            "service",
            "snippet",
            "source",
            "source_translation",
            "tag",
            "to",
            "to_interface",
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
        if !self.active_active_device_binding.is_unset() {
            map.serialize_entry(
                "active_active_device_binding",
                &self.active_active_device_binding,
            )?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.destination.is_unset() {
            map.serialize_entry("destination", &self.destination)?;
        }
        if !self.destination_translation.is_unset() {
            map.serialize_entry("destination_translation", &self.destination_translation)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.disabled.is_unset() {
            map.serialize_entry("disabled", &self.disabled)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.from.is_unset() {
            map.serialize_entry("from", &self.from)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        if !self.nat_type.is_unset() {
            map.serialize_entry("nat_type", &self.nat_type)?;
        }
        if !self.service.is_unset() {
            map.serialize_entry("service", &self.service)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.source.is_unset() {
            map.serialize_entry("source", &self.source)?;
        }
        if !self.source_translation.is_unset() {
            map.serialize_entry("source_translation", &self.source_translation)?;
        }
        if !self.tag.is_unset() {
            map.serialize_entry("tag", &self.tag)?;
        }
        if !self.to.is_unset() {
            map.serialize_entry("to", &self.to)?;
        }
        if !self.to_interface.is_unset() {
            map.serialize_entry("to_interface", &self.to_interface)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl NatRuleUpdateModel {
    pub fn builder() -> NatRuleUpdateModelBuilder {
        <NatRuleUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct NatRuleUpdateModelBuilder {
    active_active_device_binding: Patch<String>,
    description: Patch<String>,
    destination: Optional<Vec<String>>,
    destination_translation: Patch<DestinationTranslation>,
    device: Patch<String>,
    disabled: Optional<bool>,
    folder: Patch<String>,
    from: Optional<Vec<String>>,
    id: Option<String>,
    name: Option<String>,
    nat_type: Optional<NatType>,
    service: Patch<String>,
    snippet: Patch<String>,
    source: Optional<Vec<String>>,
    source_translation: Patch<SourceTranslation>,
    tag: Optional<Vec<String>>,
    to: Optional<Vec<String>>,
    to_interface: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl NatRuleUpdateModelBuilder {
    pub fn active_active_device_binding(mut self, value: Patch<String>) -> Self {
        self.active_active_device_binding = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn destination(mut self, value: Optional<Vec<String>>) -> Self {
        self.destination = value;
        self
    }
    pub fn destination_translation(mut self, value: Patch<DestinationTranslation>) -> Self {
        self.destination_translation = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn disabled(mut self, value: Optional<bool>) -> Self {
        self.disabled = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn from(mut self, value: Optional<Vec<String>>) -> Self {
        self.from = value;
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
    pub fn nat_type(mut self, value: Optional<NatType>) -> Self {
        self.nat_type = value;
        self
    }
    pub fn service(mut self, value: Patch<String>) -> Self {
        self.service = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn source(mut self, value: Optional<Vec<String>>) -> Self {
        self.source = value;
        self
    }
    pub fn source_translation(mut self, value: Patch<SourceTranslation>) -> Self {
        self.source_translation = value;
        self
    }
    pub fn tag(mut self, value: Optional<Vec<String>>) -> Self {
        self.tag = value;
        self
    }
    pub fn to(mut self, value: Optional<Vec<String>>) -> Self {
        self.to = value;
        self
    }
    pub fn to_interface(mut self, value: Patch<String>) -> Self {
        self.to_interface = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<NatRuleUpdateModel> {
        Ok(NatRuleUpdateModel {
            active_active_device_binding: self.active_active_device_binding,
            description: self.description,
            destination: self.destination,
            destination_translation: self.destination_translation,
            device: self.device,
            disabled: self.disabled,
            folder: self.folder,
            from: self.from,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            nat_type: self.nat_type,
            service: self.service,
            snippet: self.snippet,
            source: self.source,
            source_translation: self.source_translation,
            tag: self.tag,
            to: self.to,
            to_interface: self.to_interface,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for NatRuleUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NatRuleUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for NatRuleUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("NatRuleUpdateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.nat_rules.SourceTranslation`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SourceTranslation {
    #[serde(rename = "dynamic_ip", default)]
    pub dynamic_ip: Patch<DynamicIp>,
    #[serde(rename = "dynamic_ip_and_port", default)]
    pub dynamic_ip_and_port: Patch<DynamicIpAndPort>,
    #[serde(rename = "static_ip", default)]
    pub static_ip: Patch<StaticIp>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SourceTranslation {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["dynamic_ip", "dynamic_ip_and_port", "static_ip"];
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
        if !self.dynamic_ip.is_unset() {
            map.serialize_entry("dynamic_ip", &self.dynamic_ip)?;
        }
        if !self.dynamic_ip_and_port.is_unset() {
            map.serialize_entry("dynamic_ip_and_port", &self.dynamic_ip_and_port)?;
        }
        if !self.static_ip.is_unset() {
            map.serialize_entry("static_ip", &self.static_ip)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SourceTranslation {
    pub fn builder() -> SourceTranslationBuilder {
        <SourceTranslationBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SourceTranslationBuilder {
    dynamic_ip: Patch<DynamicIp>,
    dynamic_ip_and_port: Patch<DynamicIpAndPort>,
    static_ip: Patch<StaticIp>,
    extensions: Extensions<JsonValue>,
}
impl SourceTranslationBuilder {
    pub fn dynamic_ip(mut self, value: Patch<DynamicIp>) -> Self {
        self.dynamic_ip = value;
        self
    }
    pub fn dynamic_ip_and_port(mut self, value: Patch<DynamicIpAndPort>) -> Self {
        self.dynamic_ip_and_port = value;
        self
    }
    pub fn static_ip(mut self, value: Patch<StaticIp>) -> Self {
        self.static_ip = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SourceTranslation> {
        Ok(SourceTranslation {
            dynamic_ip: self.dynamic_ip,
            dynamic_ip_and_port: self.dynamic_ip_and_port,
            static_ip: self.static_ip,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SourceTranslationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SourceTranslationBuilder([REDACTED])")
    }
}
impl fmt::Debug for SourceTranslation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SourceTranslation([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.nat_rules.StaticIp`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct StaticIp {
    #[serde(rename = "bi_directional", default)]
    pub bi_directional: Patch<BiDirectional>,
    #[serde(rename = "translated_address")]
    pub translated_address: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for StaticIp {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["bi_directional", "translated_address"];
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
        if !self.bi_directional.is_unset() {
            map.serialize_entry("bi_directional", &self.bi_directional)?;
        }
        map.serialize_entry("translated_address", &self.translated_address)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl StaticIp {
    pub fn builder() -> StaticIpBuilder {
        <StaticIpBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct StaticIpBuilder {
    bi_directional: Patch<BiDirectional>,
    translated_address: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl StaticIpBuilder {
    pub fn bi_directional(mut self, value: Patch<BiDirectional>) -> Self {
        self.bi_directional = value;
        self
    }
    pub fn translated_address(mut self, value: String) -> Self {
        self.translated_address = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<StaticIp> {
        Ok(StaticIp {
            bi_directional: self.bi_directional,
            translated_address: self
                .translated_address
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for StaticIpBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StaticIpBuilder([REDACTED])")
    }
}
impl fmt::Debug for StaticIp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StaticIp([REDACTED])")
    }
}
