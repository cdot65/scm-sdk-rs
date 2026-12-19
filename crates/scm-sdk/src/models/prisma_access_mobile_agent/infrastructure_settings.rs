//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.mobile_agent.infrastructure_settings`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.infrastructure_settings.CustomDomain`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomDomain {
    #[serde(rename = "cname", default)]
    pub cname: Patch<String>,
    #[serde(rename = "hostname", default)]
    pub hostname: Patch<String>,
    #[serde(rename = "ssl_tls_service_profile", default)]
    pub ssl_tls_service_profile: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomDomain {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["cname", "hostname", "ssl_tls_service_profile"];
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
        if !self.cname.is_unset() {
            map.serialize_entry("cname", &self.cname)?;
        }
        if !self.hostname.is_unset() {
            map.serialize_entry("hostname", &self.hostname)?;
        }
        if !self.ssl_tls_service_profile.is_unset() {
            map.serialize_entry("ssl_tls_service_profile", &self.ssl_tls_service_profile)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomDomain {
    pub fn builder() -> CustomDomainBuilder {
        <CustomDomainBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct CustomDomainBuilder {
    cname: Patch<String>,
    hostname: Patch<String>,
    ssl_tls_service_profile: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl CustomDomainBuilder {
    pub fn cname(mut self, value: Patch<String>) -> Self {
        self.cname = value;
        self
    }
    pub fn hostname(mut self, value: Patch<String>) -> Self {
        self.hostname = value;
        self
    }
    pub fn ssl_tls_service_profile(mut self, value: Patch<String>) -> Self {
        self.ssl_tls_service_profile = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomDomain> {
        Ok(CustomDomain {
            cname: self.cname,
            hostname: self.hostname,
            ssl_tls_service_profile: self.ssl_tls_service_profile,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for CustomDomainBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomDomainBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomDomain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomDomain([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.infrastructure_settings.DefaultDomain`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DefaultDomain {
    #[serde(rename = "hostname", default)]
    pub hostname: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DefaultDomain {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["hostname"];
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
        if !self.hostname.is_unset() {
            map.serialize_entry("hostname", &self.hostname)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DefaultDomain {
    pub fn builder() -> DefaultDomainBuilder {
        <DefaultDomainBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DefaultDomainBuilder {
    hostname: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl DefaultDomainBuilder {
    pub fn hostname(mut self, value: Patch<String>) -> Self {
        self.hostname = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DefaultDomain> {
        Ok(DefaultDomain {
            hostname: self.hostname,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DefaultDomainBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DefaultDomainBuilder([REDACTED])")
    }
}
impl fmt::Debug for DefaultDomain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DefaultDomain([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.infrastructure_settings.DnsServerEntry`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DnsServerEntry {
    #[serde(rename = "dns_suffix", default)]
    pub dns_suffix: Patch<Vec<String>>,
    #[serde(rename = "internal_dns_match", default)]
    pub internal_dns_match: Patch<Vec<InternalDnsMatch>>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "primary_public_dns", default)]
    pub primary_public_dns: Patch<PublicDnsServer>,
    #[serde(rename = "secondary_public_dns", default)]
    pub secondary_public_dns: Patch<PublicDnsServer>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DnsServerEntry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "dns_suffix",
            "internal_dns_match",
            "name",
            "primary_public_dns",
            "secondary_public_dns",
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
        if !self.dns_suffix.is_unset() {
            map.serialize_entry("dns_suffix", &self.dns_suffix)?;
        }
        if !self.internal_dns_match.is_unset() {
            map.serialize_entry("internal_dns_match", &self.internal_dns_match)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.primary_public_dns.is_unset() {
            map.serialize_entry("primary_public_dns", &self.primary_public_dns)?;
        }
        if !self.secondary_public_dns.is_unset() {
            map.serialize_entry("secondary_public_dns", &self.secondary_public_dns)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DnsServerEntry {
    pub fn builder() -> DnsServerEntryBuilder {
        <DnsServerEntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DnsServerEntryBuilder {
    dns_suffix: Patch<Vec<String>>,
    internal_dns_match: Patch<Vec<InternalDnsMatch>>,
    name: Patch<String>,
    primary_public_dns: Patch<PublicDnsServer>,
    secondary_public_dns: Patch<PublicDnsServer>,
    extensions: Extensions<JsonValue>,
}
impl DnsServerEntryBuilder {
    pub fn dns_suffix(mut self, value: Patch<Vec<String>>) -> Self {
        self.dns_suffix = value;
        self
    }
    pub fn internal_dns_match(mut self, value: Patch<Vec<InternalDnsMatch>>) -> Self {
        self.internal_dns_match = value;
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn primary_public_dns(mut self, value: Patch<PublicDnsServer>) -> Self {
        self.primary_public_dns = value;
        self
    }
    pub fn secondary_public_dns(mut self, value: Patch<PublicDnsServer>) -> Self {
        self.secondary_public_dns = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DnsServerEntry> {
        Ok(DnsServerEntry {
            dns_suffix: self.dns_suffix,
            internal_dns_match: self.internal_dns_match,
            name: self.name,
            primary_public_dns: self.primary_public_dns,
            secondary_public_dns: self.secondary_public_dns,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DnsServerEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DnsServerEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for DnsServerEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DnsServerEntry([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.infrastructure_settings.DnsServerSelection`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DnsServerSelection {
    #[serde(rename = "dns_server", default)]
    pub dns_server: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "use_cloud_default", default)]
    pub use_cloud_default: Patch<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DnsServerSelection {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["dns_server", "use_cloud_default"];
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
        if !self.dns_server.is_unset() {
            map.serialize_entry("dns_server", &self.dns_server)?;
        }
        if !self.use_cloud_default.is_unset() {
            map.serialize_entry("use_cloud_default", &self.use_cloud_default)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DnsServerSelection {
    pub fn builder() -> DnsServerSelectionBuilder {
        <DnsServerSelectionBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DnsServerSelectionBuilder {
    dns_server: Patch<TypedMap<JsonValue>>,
    use_cloud_default: Patch<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl DnsServerSelectionBuilder {
    pub fn dns_server(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.dns_server = value;
        self
    }
    pub fn use_cloud_default(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.use_cloud_default = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DnsServerSelection> {
        Ok(DnsServerSelection {
            dns_server: self.dns_server,
            use_cloud_default: self.use_cloud_default,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DnsServerSelectionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DnsServerSelectionBuilder([REDACTED])")
    }
}
impl fmt::Debug for DnsServerSelection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DnsServerSelection([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.infrastructure_settings.EnableWins`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct EnableWins {
    #[serde(rename = "no", default)]
    pub no: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "yes", default)]
    pub yes: Patch<EnableWinsYes>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for EnableWins {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["no", "yes"];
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
        if !self.no.is_unset() {
            map.serialize_entry("no", &self.no)?;
        }
        if !self.yes.is_unset() {
            map.serialize_entry("yes", &self.yes)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl EnableWins {
    pub fn builder() -> EnableWinsBuilder {
        <EnableWinsBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct EnableWinsBuilder {
    no: Patch<TypedMap<JsonValue>>,
    yes: Patch<EnableWinsYes>,
    extensions: Extensions<JsonValue>,
}
impl EnableWinsBuilder {
    pub fn no(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.no = value;
        self
    }
    pub fn yes(mut self, value: Patch<EnableWinsYes>) -> Self {
        self.yes = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<EnableWins> {
        Ok(EnableWins {
            no: self.no,
            yes: self.yes,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for EnableWinsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EnableWinsBuilder([REDACTED])")
    }
}
impl fmt::Debug for EnableWins {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EnableWins([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.infrastructure_settings.EnableWinsYes`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct EnableWinsYes {
    #[serde(rename = "wins_servers", default)]
    pub wins_servers: Patch<Vec<WinsServerEntry>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for EnableWinsYes {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["wins_servers"];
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
        if !self.wins_servers.is_unset() {
            map.serialize_entry("wins_servers", &self.wins_servers)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl EnableWinsYes {
    pub fn builder() -> EnableWinsYesBuilder {
        <EnableWinsYesBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct EnableWinsYesBuilder {
    wins_servers: Patch<Vec<WinsServerEntry>>,
    extensions: Extensions<JsonValue>,
}
impl EnableWinsYesBuilder {
    pub fn wins_servers(mut self, value: Patch<Vec<WinsServerEntry>>) -> Self {
        self.wins_servers = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<EnableWinsYes> {
        Ok(EnableWinsYes {
            wins_servers: self.wins_servers,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for EnableWinsYesBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EnableWinsYesBuilder([REDACTED])")
    }
}
impl fmt::Debug for EnableWinsYes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EnableWinsYes([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.infrastructure_settings.InfrastructureSettingsBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct InfrastructureSettingsBaseModel {
    #[serde(rename = "dns_servers")]
    pub dns_servers: Vec<DnsServerEntry>,
    #[serde(rename = "enable_wins", default)]
    pub enable_wins: Patch<EnableWins>,
    #[serde(rename = "ip_pools")]
    pub ip_pools: Vec<IpPool>,
    #[serde(rename = "ipv6", default)]
    pub ipv6: Patch<bool>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "portal_hostname")]
    pub portal_hostname: PortalHostname,
    #[serde(rename = "static_ip_pools", default)]
    pub static_ip_pools: Patch<Vec<StaticIpPool>>,
    #[serde(rename = "udp_queries", default)]
    pub udp_queries: Patch<UdpQueries>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for InfrastructureSettingsBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "dns_servers",
            "enable_wins",
            "ip_pools",
            "ipv6",
            "name",
            "portal_hostname",
            "static_ip_pools",
            "udp_queries",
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
        map.serialize_entry("dns_servers", &self.dns_servers)?;
        if !self.enable_wins.is_unset() {
            map.serialize_entry("enable_wins", &self.enable_wins)?;
        }
        map.serialize_entry("ip_pools", &self.ip_pools)?;
        if !self.ipv6.is_unset() {
            map.serialize_entry("ipv6", &self.ipv6)?;
        }
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("portal_hostname", &self.portal_hostname)?;
        if !self.static_ip_pools.is_unset() {
            map.serialize_entry("static_ip_pools", &self.static_ip_pools)?;
        }
        if !self.udp_queries.is_unset() {
            map.serialize_entry("udp_queries", &self.udp_queries)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl InfrastructureSettingsBaseModel {
    pub fn builder() -> InfrastructureSettingsBaseModelBuilder {
        <InfrastructureSettingsBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct InfrastructureSettingsBaseModelBuilder {
    dns_servers: Option<Vec<DnsServerEntry>>,
    enable_wins: Patch<EnableWins>,
    ip_pools: Option<Vec<IpPool>>,
    ipv6: Patch<bool>,
    name: Option<String>,
    portal_hostname: Option<PortalHostname>,
    static_ip_pools: Patch<Vec<StaticIpPool>>,
    udp_queries: Patch<UdpQueries>,
    extensions: Extensions<JsonValue>,
}
impl InfrastructureSettingsBaseModelBuilder {
    pub fn dns_servers(mut self, value: Vec<DnsServerEntry>) -> Self {
        self.dns_servers = Some(value);
        self
    }
    pub fn enable_wins(mut self, value: Patch<EnableWins>) -> Self {
        self.enable_wins = value;
        self
    }
    pub fn ip_pools(mut self, value: Vec<IpPool>) -> Self {
        self.ip_pools = Some(value);
        self
    }
    pub fn ipv6(mut self, value: Patch<bool>) -> Self {
        self.ipv6 = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn portal_hostname(mut self, value: PortalHostname) -> Self {
        self.portal_hostname = Some(value);
        self
    }
    pub fn static_ip_pools(mut self, value: Patch<Vec<StaticIpPool>>) -> Self {
        self.static_ip_pools = value;
        self
    }
    pub fn udp_queries(mut self, value: Patch<UdpQueries>) -> Self {
        self.udp_queries = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<InfrastructureSettingsBaseModel> {
        Ok(InfrastructureSettingsBaseModel {
            dns_servers: self
                .dns_servers
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            enable_wins: self.enable_wins,
            ip_pools: self
                .ip_pools
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ipv6: self.ipv6,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            portal_hostname: self
                .portal_hostname
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            static_ip_pools: self.static_ip_pools,
            udp_queries: self.udp_queries,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for InfrastructureSettingsBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InfrastructureSettingsBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for InfrastructureSettingsBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InfrastructureSettingsBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.infrastructure_settings.InfrastructureSettingsCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct InfrastructureSettingsCreateModel {
    #[serde(rename = "dns_servers")]
    pub dns_servers: Vec<DnsServerEntry>,
    #[serde(rename = "enable_wins", default)]
    pub enable_wins: Patch<EnableWins>,
    #[serde(rename = "ip_pools")]
    pub ip_pools: Vec<IpPool>,
    #[serde(rename = "ipv6", default)]
    pub ipv6: Patch<bool>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "portal_hostname")]
    pub portal_hostname: PortalHostname,
    #[serde(rename = "static_ip_pools", default)]
    pub static_ip_pools: Patch<Vec<StaticIpPool>>,
    #[serde(rename = "udp_queries", default)]
    pub udp_queries: Patch<UdpQueries>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for InfrastructureSettingsCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "dns_servers",
            "enable_wins",
            "ip_pools",
            "ipv6",
            "name",
            "portal_hostname",
            "static_ip_pools",
            "udp_queries",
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
        map.serialize_entry("dns_servers", &self.dns_servers)?;
        if !self.enable_wins.is_unset() {
            map.serialize_entry("enable_wins", &self.enable_wins)?;
        }
        map.serialize_entry("ip_pools", &self.ip_pools)?;
        if !self.ipv6.is_unset() {
            map.serialize_entry("ipv6", &self.ipv6)?;
        }
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("portal_hostname", &self.portal_hostname)?;
        if !self.static_ip_pools.is_unset() {
            map.serialize_entry("static_ip_pools", &self.static_ip_pools)?;
        }
        if !self.udp_queries.is_unset() {
            map.serialize_entry("udp_queries", &self.udp_queries)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl InfrastructureSettingsCreateModel {
    pub fn builder() -> InfrastructureSettingsCreateModelBuilder {
        <InfrastructureSettingsCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct InfrastructureSettingsCreateModelBuilder {
    dns_servers: Option<Vec<DnsServerEntry>>,
    enable_wins: Patch<EnableWins>,
    ip_pools: Option<Vec<IpPool>>,
    ipv6: Patch<bool>,
    name: Option<String>,
    portal_hostname: Option<PortalHostname>,
    static_ip_pools: Patch<Vec<StaticIpPool>>,
    udp_queries: Patch<UdpQueries>,
    extensions: Extensions<JsonValue>,
}
impl InfrastructureSettingsCreateModelBuilder {
    pub fn dns_servers(mut self, value: Vec<DnsServerEntry>) -> Self {
        self.dns_servers = Some(value);
        self
    }
    pub fn enable_wins(mut self, value: Patch<EnableWins>) -> Self {
        self.enable_wins = value;
        self
    }
    pub fn ip_pools(mut self, value: Vec<IpPool>) -> Self {
        self.ip_pools = Some(value);
        self
    }
    pub fn ipv6(mut self, value: Patch<bool>) -> Self {
        self.ipv6 = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn portal_hostname(mut self, value: PortalHostname) -> Self {
        self.portal_hostname = Some(value);
        self
    }
    pub fn static_ip_pools(mut self, value: Patch<Vec<StaticIpPool>>) -> Self {
        self.static_ip_pools = value;
        self
    }
    pub fn udp_queries(mut self, value: Patch<UdpQueries>) -> Self {
        self.udp_queries = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<InfrastructureSettingsCreateModel> {
        Ok(InfrastructureSettingsCreateModel {
            dns_servers: self
                .dns_servers
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            enable_wins: self.enable_wins,
            ip_pools: self
                .ip_pools
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ipv6: self.ipv6,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            portal_hostname: self
                .portal_hostname
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            static_ip_pools: self.static_ip_pools,
            udp_queries: self.udp_queries,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for InfrastructureSettingsCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InfrastructureSettingsCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for InfrastructureSettingsCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InfrastructureSettingsCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.infrastructure_settings.InfrastructureSettingsResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct InfrastructureSettingsResponseModel {
    #[serde(rename = "dns_servers")]
    pub dns_servers: Vec<DnsServerEntry>,
    #[serde(rename = "enable_wins", default)]
    pub enable_wins: Patch<EnableWins>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "ip_pools")]
    pub ip_pools: Vec<IpPool>,
    #[serde(rename = "ipv6", default)]
    pub ipv6: Patch<bool>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "portal_hostname")]
    pub portal_hostname: PortalHostname,
    #[serde(rename = "static_ip_pools", default)]
    pub static_ip_pools: Patch<Vec<StaticIpPool>>,
    #[serde(rename = "udp_queries", default)]
    pub udp_queries: Patch<UdpQueries>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for InfrastructureSettingsResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "dns_servers",
            "enable_wins",
            "id",
            "ip_pools",
            "ipv6",
            "name",
            "portal_hostname",
            "static_ip_pools",
            "udp_queries",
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
        map.serialize_entry("dns_servers", &self.dns_servers)?;
        if !self.enable_wins.is_unset() {
            map.serialize_entry("enable_wins", &self.enable_wins)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("ip_pools", &self.ip_pools)?;
        if !self.ipv6.is_unset() {
            map.serialize_entry("ipv6", &self.ipv6)?;
        }
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("portal_hostname", &self.portal_hostname)?;
        if !self.static_ip_pools.is_unset() {
            map.serialize_entry("static_ip_pools", &self.static_ip_pools)?;
        }
        if !self.udp_queries.is_unset() {
            map.serialize_entry("udp_queries", &self.udp_queries)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl InfrastructureSettingsResponseModel {
    pub fn builder() -> InfrastructureSettingsResponseModelBuilder {
        <InfrastructureSettingsResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct InfrastructureSettingsResponseModelBuilder {
    dns_servers: Option<Vec<DnsServerEntry>>,
    enable_wins: Patch<EnableWins>,
    id: Option<String>,
    ip_pools: Option<Vec<IpPool>>,
    ipv6: Patch<bool>,
    name: Option<String>,
    portal_hostname: Option<PortalHostname>,
    static_ip_pools: Patch<Vec<StaticIpPool>>,
    udp_queries: Patch<UdpQueries>,
    extensions: Extensions<JsonValue>,
}
impl InfrastructureSettingsResponseModelBuilder {
    pub fn dns_servers(mut self, value: Vec<DnsServerEntry>) -> Self {
        self.dns_servers = Some(value);
        self
    }
    pub fn enable_wins(mut self, value: Patch<EnableWins>) -> Self {
        self.enable_wins = value;
        self
    }
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn ip_pools(mut self, value: Vec<IpPool>) -> Self {
        self.ip_pools = Some(value);
        self
    }
    pub fn ipv6(mut self, value: Patch<bool>) -> Self {
        self.ipv6 = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn portal_hostname(mut self, value: PortalHostname) -> Self {
        self.portal_hostname = Some(value);
        self
    }
    pub fn static_ip_pools(mut self, value: Patch<Vec<StaticIpPool>>) -> Self {
        self.static_ip_pools = value;
        self
    }
    pub fn udp_queries(mut self, value: Patch<UdpQueries>) -> Self {
        self.udp_queries = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<InfrastructureSettingsResponseModel> {
        Ok(InfrastructureSettingsResponseModel {
            dns_servers: self
                .dns_servers
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            enable_wins: self.enable_wins,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ip_pools: self
                .ip_pools
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ipv6: self.ipv6,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            portal_hostname: self
                .portal_hostname
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            static_ip_pools: self.static_ip_pools,
            udp_queries: self.udp_queries,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for InfrastructureSettingsResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InfrastructureSettingsResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for InfrastructureSettingsResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InfrastructureSettingsResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.infrastructure_settings.InfrastructureSettingsUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct InfrastructureSettingsUpdateModel {
    #[serde(rename = "dns_servers")]
    pub dns_servers: Vec<DnsServerEntry>,
    #[serde(rename = "enable_wins", default)]
    pub enable_wins: Patch<EnableWins>,
    #[serde(rename = "ip_pools")]
    pub ip_pools: Vec<IpPool>,
    #[serde(rename = "ipv6", default)]
    pub ipv6: Patch<bool>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "portal_hostname")]
    pub portal_hostname: PortalHostname,
    #[serde(rename = "static_ip_pools", default)]
    pub static_ip_pools: Patch<Vec<StaticIpPool>>,
    #[serde(rename = "udp_queries", default)]
    pub udp_queries: Patch<UdpQueries>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for InfrastructureSettingsUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "dns_servers",
            "enable_wins",
            "ip_pools",
            "ipv6",
            "name",
            "portal_hostname",
            "static_ip_pools",
            "udp_queries",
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
        map.serialize_entry("dns_servers", &self.dns_servers)?;
        if !self.enable_wins.is_unset() {
            map.serialize_entry("enable_wins", &self.enable_wins)?;
        }
        map.serialize_entry("ip_pools", &self.ip_pools)?;
        if !self.ipv6.is_unset() {
            map.serialize_entry("ipv6", &self.ipv6)?;
        }
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("portal_hostname", &self.portal_hostname)?;
        if !self.static_ip_pools.is_unset() {
            map.serialize_entry("static_ip_pools", &self.static_ip_pools)?;
        }
        if !self.udp_queries.is_unset() {
            map.serialize_entry("udp_queries", &self.udp_queries)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl InfrastructureSettingsUpdateModel {
    pub fn builder() -> InfrastructureSettingsUpdateModelBuilder {
        <InfrastructureSettingsUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct InfrastructureSettingsUpdateModelBuilder {
    dns_servers: Option<Vec<DnsServerEntry>>,
    enable_wins: Patch<EnableWins>,
    ip_pools: Option<Vec<IpPool>>,
    ipv6: Patch<bool>,
    name: Option<String>,
    portal_hostname: Option<PortalHostname>,
    static_ip_pools: Patch<Vec<StaticIpPool>>,
    udp_queries: Patch<UdpQueries>,
    extensions: Extensions<JsonValue>,
}
impl InfrastructureSettingsUpdateModelBuilder {
    pub fn dns_servers(mut self, value: Vec<DnsServerEntry>) -> Self {
        self.dns_servers = Some(value);
        self
    }
    pub fn enable_wins(mut self, value: Patch<EnableWins>) -> Self {
        self.enable_wins = value;
        self
    }
    pub fn ip_pools(mut self, value: Vec<IpPool>) -> Self {
        self.ip_pools = Some(value);
        self
    }
    pub fn ipv6(mut self, value: Patch<bool>) -> Self {
        self.ipv6 = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn portal_hostname(mut self, value: PortalHostname) -> Self {
        self.portal_hostname = Some(value);
        self
    }
    pub fn static_ip_pools(mut self, value: Patch<Vec<StaticIpPool>>) -> Self {
        self.static_ip_pools = value;
        self
    }
    pub fn udp_queries(mut self, value: Patch<UdpQueries>) -> Self {
        self.udp_queries = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<InfrastructureSettingsUpdateModel> {
        Ok(InfrastructureSettingsUpdateModel {
            dns_servers: self
                .dns_servers
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            enable_wins: self.enable_wins,
            ip_pools: self
                .ip_pools
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ipv6: self.ipv6,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            portal_hostname: self
                .portal_hostname
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            static_ip_pools: self.static_ip_pools,
            udp_queries: self.udp_queries,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for InfrastructureSettingsUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InfrastructureSettingsUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for InfrastructureSettingsUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InfrastructureSettingsUpdateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.infrastructure_settings.InternalDnsMatch`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct InternalDnsMatch {
    #[serde(rename = "domain_list", default)]
    pub domain_list: Patch<Vec<String>>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "primary", default)]
    pub primary: Patch<DnsServerSelection>,
    #[serde(rename = "secondary", default)]
    pub secondary: Patch<DnsServerSelection>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for InternalDnsMatch {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["domain_list", "name", "primary", "secondary"];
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
        if !self.domain_list.is_unset() {
            map.serialize_entry("domain_list", &self.domain_list)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.primary.is_unset() {
            map.serialize_entry("primary", &self.primary)?;
        }
        if !self.secondary.is_unset() {
            map.serialize_entry("secondary", &self.secondary)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl InternalDnsMatch {
    pub fn builder() -> InternalDnsMatchBuilder {
        <InternalDnsMatchBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct InternalDnsMatchBuilder {
    domain_list: Patch<Vec<String>>,
    name: Patch<String>,
    primary: Patch<DnsServerSelection>,
    secondary: Patch<DnsServerSelection>,
    extensions: Extensions<JsonValue>,
}
impl InternalDnsMatchBuilder {
    pub fn domain_list(mut self, value: Patch<Vec<String>>) -> Self {
        self.domain_list = value;
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn primary(mut self, value: Patch<DnsServerSelection>) -> Self {
        self.primary = value;
        self
    }
    pub fn secondary(mut self, value: Patch<DnsServerSelection>) -> Self {
        self.secondary = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<InternalDnsMatch> {
        Ok(InternalDnsMatch {
            domain_list: self.domain_list,
            name: self.name,
            primary: self.primary,
            secondary: self.secondary,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for InternalDnsMatchBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InternalDnsMatchBuilder([REDACTED])")
    }
}
impl fmt::Debug for InternalDnsMatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InternalDnsMatch([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.infrastructure_settings.IpPool`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IpPool {
    #[serde(rename = "ip_pool", default)]
    pub ip_pool: Patch<Vec<String>>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IpPool {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ip_pool", "name"];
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
        if !self.ip_pool.is_unset() {
            map.serialize_entry("ip_pool", &self.ip_pool)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IpPool {
    pub fn builder() -> IpPoolBuilder {
        <IpPoolBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct IpPoolBuilder {
    ip_pool: Patch<Vec<String>>,
    name: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl IpPoolBuilder {
    pub fn ip_pool(mut self, value: Patch<Vec<String>>) -> Self {
        self.ip_pool = value;
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IpPool> {
        Ok(IpPool {
            ip_pool: self.ip_pool,
            name: self.name,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for IpPoolBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IpPoolBuilder([REDACTED])")
    }
}
impl fmt::Debug for IpPool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IpPool([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.infrastructure_settings.PortalHostname`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PortalHostname {
    #[serde(rename = "custom_domain", default)]
    pub custom_domain: Patch<CustomDomain>,
    #[serde(rename = "default_domain", default)]
    pub default_domain: Patch<DefaultDomain>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PortalHostname {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["custom_domain", "default_domain"];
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
        if !self.custom_domain.is_unset() {
            map.serialize_entry("custom_domain", &self.custom_domain)?;
        }
        if !self.default_domain.is_unset() {
            map.serialize_entry("default_domain", &self.default_domain)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PortalHostname {
    pub fn builder() -> PortalHostnameBuilder {
        <PortalHostnameBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct PortalHostnameBuilder {
    custom_domain: Patch<CustomDomain>,
    default_domain: Patch<DefaultDomain>,
    extensions: Extensions<JsonValue>,
}
impl PortalHostnameBuilder {
    pub fn custom_domain(mut self, value: Patch<CustomDomain>) -> Self {
        self.custom_domain = value;
        self
    }
    pub fn default_domain(mut self, value: Patch<DefaultDomain>) -> Self {
        self.default_domain = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PortalHostname> {
        Ok(PortalHostname {
            custom_domain: self.custom_domain,
            default_domain: self.default_domain,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for PortalHostnameBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PortalHostnameBuilder([REDACTED])")
    }
}
impl fmt::Debug for PortalHostname {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PortalHostname([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.infrastructure_settings.PublicDnsServer`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PublicDnsServer {
    #[serde(rename = "dns_server", default)]
    pub dns_server: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PublicDnsServer {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["dns_server"];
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
        if !self.dns_server.is_unset() {
            map.serialize_entry("dns_server", &self.dns_server)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PublicDnsServer {
    pub fn builder() -> PublicDnsServerBuilder {
        <PublicDnsServerBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct PublicDnsServerBuilder {
    dns_server: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl PublicDnsServerBuilder {
    pub fn dns_server(mut self, value: Patch<String>) -> Self {
        self.dns_server = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PublicDnsServer> {
        Ok(PublicDnsServer {
            dns_server: self.dns_server,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for PublicDnsServerBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PublicDnsServerBuilder([REDACTED])")
    }
}
impl fmt::Debug for PublicDnsServer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PublicDnsServer([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.infrastructure_settings.StaticIpPool`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct StaticIpPool {
    #[serde(rename = "ip_pool", default)]
    pub ip_pool: Patch<Vec<String>>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "pool_type", default)]
    pub pool_type: Patch<String>,
    #[serde(rename = "theatres", default)]
    pub theatres: Patch<Vec<String>>,
    #[serde(rename = "user_groups", default)]
    pub user_groups: Patch<Vec<UserGroup>>,
    #[serde(rename = "users", default)]
    pub users: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for StaticIpPool {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "ip_pool",
            "name",
            "pool_type",
            "theatres",
            "user_groups",
            "users",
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
        if !self.ip_pool.is_unset() {
            map.serialize_entry("ip_pool", &self.ip_pool)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.pool_type.is_unset() {
            map.serialize_entry("pool_type", &self.pool_type)?;
        }
        if !self.theatres.is_unset() {
            map.serialize_entry("theatres", &self.theatres)?;
        }
        if !self.user_groups.is_unset() {
            map.serialize_entry("user_groups", &self.user_groups)?;
        }
        if !self.users.is_unset() {
            map.serialize_entry("users", &self.users)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl StaticIpPool {
    pub fn builder() -> StaticIpPoolBuilder {
        <StaticIpPoolBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct StaticIpPoolBuilder {
    ip_pool: Patch<Vec<String>>,
    name: Patch<String>,
    pool_type: Patch<String>,
    theatres: Patch<Vec<String>>,
    user_groups: Patch<Vec<UserGroup>>,
    users: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl StaticIpPoolBuilder {
    pub fn ip_pool(mut self, value: Patch<Vec<String>>) -> Self {
        self.ip_pool = value;
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn pool_type(mut self, value: Patch<String>) -> Self {
        self.pool_type = value;
        self
    }
    pub fn theatres(mut self, value: Patch<Vec<String>>) -> Self {
        self.theatres = value;
        self
    }
    pub fn user_groups(mut self, value: Patch<Vec<UserGroup>>) -> Self {
        self.user_groups = value;
        self
    }
    pub fn users(mut self, value: Patch<Vec<String>>) -> Self {
        self.users = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<StaticIpPool> {
        Ok(StaticIpPool {
            ip_pool: self.ip_pool,
            name: self.name,
            pool_type: self.pool_type,
            theatres: self.theatres,
            user_groups: self.user_groups,
            users: self.users,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for StaticIpPoolBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StaticIpPoolBuilder([REDACTED])")
    }
}
impl fmt::Debug for StaticIpPool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StaticIpPool([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.infrastructure_settings.UdpQueries`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct UdpQueries {
    #[serde(rename = "retries", default)]
    pub retries: Patch<UdpQueryRetries>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for UdpQueries {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["retries"];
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
        if !self.retries.is_unset() {
            map.serialize_entry("retries", &self.retries)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl UdpQueries {
    pub fn builder() -> UdpQueriesBuilder {
        <UdpQueriesBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct UdpQueriesBuilder {
    retries: Patch<UdpQueryRetries>,
    extensions: Extensions<JsonValue>,
}
impl UdpQueriesBuilder {
    pub fn retries(mut self, value: Patch<UdpQueryRetries>) -> Self {
        self.retries = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<UdpQueries> {
        Ok(UdpQueries {
            retries: self.retries,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for UdpQueriesBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UdpQueriesBuilder([REDACTED])")
    }
}
impl fmt::Debug for UdpQueries {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UdpQueries([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.infrastructure_settings.UdpQueryRetries`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct UdpQueryRetries {
    #[serde(rename = "attempts", default)]
    pub attempts: Patch<i64>,
    #[serde(rename = "interval", default)]
    pub interval: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for UdpQueryRetries {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["attempts", "interval"];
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
        if !self.attempts.is_unset() {
            map.serialize_entry("attempts", &self.attempts)?;
        }
        if !self.interval.is_unset() {
            map.serialize_entry("interval", &self.interval)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl UdpQueryRetries {
    pub fn builder() -> UdpQueryRetriesBuilder {
        <UdpQueryRetriesBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct UdpQueryRetriesBuilder {
    attempts: Patch<i64>,
    interval: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl UdpQueryRetriesBuilder {
    pub fn attempts(mut self, value: Patch<i64>) -> Self {
        self.attempts = value;
        self
    }
    pub fn interval(mut self, value: Patch<i64>) -> Self {
        self.interval = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<UdpQueryRetries> {
        Ok(UdpQueryRetries {
            attempts: self.attempts,
            interval: self.interval,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for UdpQueryRetriesBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UdpQueryRetriesBuilder([REDACTED])")
    }
}
impl fmt::Debug for UdpQueryRetries {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UdpQueryRetries([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.infrastructure_settings.UserGroup`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct UserGroup {
    #[serde(rename = "directory", default)]
    pub directory: Patch<String>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for UserGroup {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["directory", "name"];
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
        if !self.directory.is_unset() {
            map.serialize_entry("directory", &self.directory)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl UserGroup {
    pub fn builder() -> UserGroupBuilder {
        <UserGroupBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct UserGroupBuilder {
    directory: Patch<String>,
    name: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl UserGroupBuilder {
    pub fn directory(mut self, value: Patch<String>) -> Self {
        self.directory = value;
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<UserGroup> {
        Ok(UserGroup {
            directory: self.directory,
            name: self.name,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for UserGroupBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UserGroupBuilder([REDACTED])")
    }
}
impl fmt::Debug for UserGroup {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UserGroup([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.infrastructure_settings.WinsServerEntry`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct WinsServerEntry {
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "primary", default)]
    pub primary: Patch<String>,
    #[serde(rename = "secondary", default)]
    pub secondary: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for WinsServerEntry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "primary", "secondary"];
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
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.primary.is_unset() {
            map.serialize_entry("primary", &self.primary)?;
        }
        if !self.secondary.is_unset() {
            map.serialize_entry("secondary", &self.secondary)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl WinsServerEntry {
    pub fn builder() -> WinsServerEntryBuilder {
        <WinsServerEntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct WinsServerEntryBuilder {
    name: Patch<String>,
    primary: Patch<String>,
    secondary: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl WinsServerEntryBuilder {
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn primary(mut self, value: Patch<String>) -> Self {
        self.primary = value;
        self
    }
    pub fn secondary(mut self, value: Patch<String>) -> Self {
        self.secondary = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<WinsServerEntry> {
        Ok(WinsServerEntry {
            name: self.name,
            primary: self.primary,
            secondary: self.secondary,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for WinsServerEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WinsServerEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for WinsServerEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WinsServerEntry([REDACTED])")
    }
}
