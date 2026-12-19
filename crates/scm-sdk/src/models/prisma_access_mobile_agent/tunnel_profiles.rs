//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.mobile_agent.tunnel_profiles`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.tunnel_profiles.TunnelOperatingSystem`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TunnelOperatingSystem {
    Android,
    Chrome,
    IoT,
    Linux,
    Mac,
    Windows,
    WindowsUwp,
    IOs,
    Unknown(String),
}
impl TunnelOperatingSystem {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Android => "Android",
            Self::Chrome => "Chrome",
            Self::IoT => "IoT",
            Self::Linux => "Linux",
            Self::Mac => "Mac",
            Self::Windows => "Windows",
            Self::WindowsUwp => "WindowsUWP",
            Self::IOs => "iOS",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for TunnelOperatingSystem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for TunnelOperatingSystem {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "Android" => Self::Android,
            "Chrome" => Self::Chrome,
            "IoT" => Self::IoT,
            "Linux" => Self::Linux,
            "Mac" => Self::Mac,
            "Windows" => Self::Windows,
            "WindowsUWP" => Self::WindowsUwp,
            "iOS" => Self::IOs,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for TunnelOperatingSystem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TunnelOperatingSystem([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.tunnel_profiles.AcceptCookie`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AcceptCookie {
    #[serde(rename = "cookie_encrypt_decrypt_cert", default)]
    pub cookie_encrypt_decrypt_cert: Patch<String>,
    #[serde(rename = "cookie_lifetime", default)]
    pub cookie_lifetime: Patch<CookieLifetime>,
    #[serde(rename = "generate_cookie", default)]
    pub generate_cookie: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AcceptCookie {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "cookie_encrypt_decrypt_cert",
            "cookie_lifetime",
            "generate_cookie",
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
        if !self.cookie_encrypt_decrypt_cert.is_unset() {
            map.serialize_entry(
                "cookie_encrypt_decrypt_cert",
                &self.cookie_encrypt_decrypt_cert,
            )?;
        }
        if !self.cookie_lifetime.is_unset() {
            map.serialize_entry("cookie_lifetime", &self.cookie_lifetime)?;
        }
        if !self.generate_cookie.is_unset() {
            map.serialize_entry("generate_cookie", &self.generate_cookie)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AcceptCookie {
    pub fn builder() -> AcceptCookieBuilder {
        <AcceptCookieBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AcceptCookieBuilder {
    cookie_encrypt_decrypt_cert: Patch<String>,
    cookie_lifetime: Patch<CookieLifetime>,
    generate_cookie: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl AcceptCookieBuilder {
    pub fn cookie_encrypt_decrypt_cert(mut self, value: Patch<String>) -> Self {
        self.cookie_encrypt_decrypt_cert = value;
        self
    }
    pub fn cookie_lifetime(mut self, value: Patch<CookieLifetime>) -> Self {
        self.cookie_lifetime = value;
        self
    }
    pub fn generate_cookie(mut self, value: Patch<bool>) -> Self {
        self.generate_cookie = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AcceptCookie> {
        Ok(AcceptCookie {
            cookie_encrypt_decrypt_cert: self.cookie_encrypt_decrypt_cert,
            cookie_lifetime: self.cookie_lifetime,
            generate_cookie: self.generate_cookie,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AcceptCookieBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AcceptCookieBuilder([REDACTED])")
    }
}
impl fmt::Debug for AcceptCookie {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AcceptCookie([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.tunnel_profiles.AuthenticationOverride`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AuthenticationOverride {
    #[serde(rename = "accept_cookie", default)]
    pub accept_cookie: Patch<AcceptCookie>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AuthenticationOverride {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["accept_cookie"];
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
        if !self.accept_cookie.is_unset() {
            map.serialize_entry("accept_cookie", &self.accept_cookie)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AuthenticationOverride {
    pub fn builder() -> AuthenticationOverrideBuilder {
        <AuthenticationOverrideBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AuthenticationOverrideBuilder {
    accept_cookie: Patch<AcceptCookie>,
    extensions: Extensions<JsonValue>,
}
impl AuthenticationOverrideBuilder {
    pub fn accept_cookie(mut self, value: Patch<AcceptCookie>) -> Self {
        self.accept_cookie = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AuthenticationOverride> {
        Ok(AuthenticationOverride {
            accept_cookie: self.accept_cookie,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AuthenticationOverrideBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthenticationOverrideBuilder([REDACTED])")
    }
}
impl fmt::Debug for AuthenticationOverride {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthenticationOverride([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.tunnel_profiles.CookieLifetime`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CookieLifetime {
    #[serde(rename = "lifetime_in_days", default)]
    pub lifetime_in_days: Patch<i64>,
    #[serde(rename = "lifetime_in_hours", default)]
    pub lifetime_in_hours: Patch<i64>,
    #[serde(rename = "lifetime_in_minutes", default)]
    pub lifetime_in_minutes: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CookieLifetime {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "lifetime_in_days",
            "lifetime_in_hours",
            "lifetime_in_minutes",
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
        if !self.lifetime_in_days.is_unset() {
            map.serialize_entry("lifetime_in_days", &self.lifetime_in_days)?;
        }
        if !self.lifetime_in_hours.is_unset() {
            map.serialize_entry("lifetime_in_hours", &self.lifetime_in_hours)?;
        }
        if !self.lifetime_in_minutes.is_unset() {
            map.serialize_entry("lifetime_in_minutes", &self.lifetime_in_minutes)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CookieLifetime {
    pub fn builder() -> CookieLifetimeBuilder {
        <CookieLifetimeBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct CookieLifetimeBuilder {
    lifetime_in_days: Patch<i64>,
    lifetime_in_hours: Patch<i64>,
    lifetime_in_minutes: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl CookieLifetimeBuilder {
    pub fn lifetime_in_days(mut self, value: Patch<i64>) -> Self {
        self.lifetime_in_days = value;
        self
    }
    pub fn lifetime_in_hours(mut self, value: Patch<i64>) -> Self {
        self.lifetime_in_hours = value;
        self
    }
    pub fn lifetime_in_minutes(mut self, value: Patch<i64>) -> Self {
        self.lifetime_in_minutes = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CookieLifetime> {
        Ok(CookieLifetime {
            lifetime_in_days: self.lifetime_in_days,
            lifetime_in_hours: self.lifetime_in_hours,
            lifetime_in_minutes: self.lifetime_in_minutes,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for CookieLifetimeBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CookieLifetimeBuilder([REDACTED])")
    }
}
impl fmt::Debug for CookieLifetime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CookieLifetime([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.tunnel_profiles.SourceAddress`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SourceAddress {
    #[serde(rename = "ip_address", default)]
    pub ip_address: Patch<Vec<String>>,
    #[serde(rename = "region", default)]
    pub region: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SourceAddress {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ip_address", "region"];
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
        if !self.ip_address.is_unset() {
            map.serialize_entry("ip_address", &self.ip_address)?;
        }
        if !self.region.is_unset() {
            map.serialize_entry("region", &self.region)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SourceAddress {
    pub fn builder() -> SourceAddressBuilder {
        <SourceAddressBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SourceAddressBuilder {
    ip_address: Patch<Vec<String>>,
    region: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl SourceAddressBuilder {
    pub fn ip_address(mut self, value: Patch<Vec<String>>) -> Self {
        self.ip_address = value;
        self
    }
    pub fn region(mut self, value: Patch<Vec<String>>) -> Self {
        self.region = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SourceAddress> {
        Ok(SourceAddress {
            ip_address: self.ip_address,
            region: self.region,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SourceAddressBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SourceAddressBuilder([REDACTED])")
    }
}
impl fmt::Debug for SourceAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SourceAddress([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.tunnel_profiles.SplitTunneling`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SplitTunneling {
    #[serde(rename = "access_route", default)]
    pub access_route: Patch<Vec<String>>,
    #[serde(rename = "exclude_access_route", default)]
    pub exclude_access_route: Patch<Vec<String>>,
    #[serde(rename = "exclude_applications", default)]
    pub exclude_applications: Patch<Vec<String>>,
    #[serde(rename = "exclude_domains", default)]
    pub exclude_domains: Patch<SplitTunnelingDomains>,
    #[serde(rename = "include_applications", default)]
    pub include_applications: Patch<Vec<String>>,
    #[serde(rename = "include_domains", default)]
    pub include_domains: Patch<SplitTunnelingDomains>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SplitTunneling {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "access_route",
            "exclude_access_route",
            "exclude_applications",
            "exclude_domains",
            "include_applications",
            "include_domains",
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
        if !self.access_route.is_unset() {
            map.serialize_entry("access_route", &self.access_route)?;
        }
        if !self.exclude_access_route.is_unset() {
            map.serialize_entry("exclude_access_route", &self.exclude_access_route)?;
        }
        if !self.exclude_applications.is_unset() {
            map.serialize_entry("exclude_applications", &self.exclude_applications)?;
        }
        if !self.exclude_domains.is_unset() {
            map.serialize_entry("exclude_domains", &self.exclude_domains)?;
        }
        if !self.include_applications.is_unset() {
            map.serialize_entry("include_applications", &self.include_applications)?;
        }
        if !self.include_domains.is_unset() {
            map.serialize_entry("include_domains", &self.include_domains)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SplitTunneling {
    pub fn builder() -> SplitTunnelingBuilder {
        <SplitTunnelingBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SplitTunnelingBuilder {
    access_route: Patch<Vec<String>>,
    exclude_access_route: Patch<Vec<String>>,
    exclude_applications: Patch<Vec<String>>,
    exclude_domains: Patch<SplitTunnelingDomains>,
    include_applications: Patch<Vec<String>>,
    include_domains: Patch<SplitTunnelingDomains>,
    extensions: Extensions<JsonValue>,
}
impl SplitTunnelingBuilder {
    pub fn access_route(mut self, value: Patch<Vec<String>>) -> Self {
        self.access_route = value;
        self
    }
    pub fn exclude_access_route(mut self, value: Patch<Vec<String>>) -> Self {
        self.exclude_access_route = value;
        self
    }
    pub fn exclude_applications(mut self, value: Patch<Vec<String>>) -> Self {
        self.exclude_applications = value;
        self
    }
    pub fn exclude_domains(mut self, value: Patch<SplitTunnelingDomains>) -> Self {
        self.exclude_domains = value;
        self
    }
    pub fn include_applications(mut self, value: Patch<Vec<String>>) -> Self {
        self.include_applications = value;
        self
    }
    pub fn include_domains(mut self, value: Patch<SplitTunnelingDomains>) -> Self {
        self.include_domains = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SplitTunneling> {
        Ok(SplitTunneling {
            access_route: self.access_route,
            exclude_access_route: self.exclude_access_route,
            exclude_applications: self.exclude_applications,
            exclude_domains: self.exclude_domains,
            include_applications: self.include_applications,
            include_domains: self.include_domains,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SplitTunnelingBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SplitTunnelingBuilder([REDACTED])")
    }
}
impl fmt::Debug for SplitTunneling {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SplitTunneling([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.tunnel_profiles.SplitTunnelingDomainEntry`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SplitTunnelingDomainEntry {
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "ports", default)]
    pub ports: Patch<Vec<i64>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SplitTunnelingDomainEntry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "ports"];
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
        if !self.ports.is_unset() {
            map.serialize_entry("ports", &self.ports)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SplitTunnelingDomainEntry {
    pub fn builder() -> SplitTunnelingDomainEntryBuilder {
        <SplitTunnelingDomainEntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SplitTunnelingDomainEntryBuilder {
    name: Patch<String>,
    ports: Patch<Vec<i64>>,
    extensions: Extensions<JsonValue>,
}
impl SplitTunnelingDomainEntryBuilder {
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn ports(mut self, value: Patch<Vec<i64>>) -> Self {
        self.ports = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SplitTunnelingDomainEntry> {
        Ok(SplitTunnelingDomainEntry {
            name: self.name,
            ports: self.ports,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SplitTunnelingDomainEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SplitTunnelingDomainEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for SplitTunnelingDomainEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SplitTunnelingDomainEntry([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.tunnel_profiles.SplitTunnelingDomains`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SplitTunnelingDomains {
    #[serde(rename = "list", default)]
    pub list: Patch<Vec<SplitTunnelingDomainEntry>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SplitTunnelingDomains {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["list"];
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
        if !self.list.is_unset() {
            map.serialize_entry("list", &self.list)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SplitTunnelingDomains {
    pub fn builder() -> SplitTunnelingDomainsBuilder {
        <SplitTunnelingDomainsBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SplitTunnelingDomainsBuilder {
    list: Patch<Vec<SplitTunnelingDomainEntry>>,
    extensions: Extensions<JsonValue>,
}
impl SplitTunnelingDomainsBuilder {
    pub fn list(mut self, value: Patch<Vec<SplitTunnelingDomainEntry>>) -> Self {
        self.list = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SplitTunnelingDomains> {
        Ok(SplitTunnelingDomains {
            list: self.list,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SplitTunnelingDomainsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SplitTunnelingDomainsBuilder([REDACTED])")
    }
}
impl fmt::Debug for SplitTunnelingDomains {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SplitTunnelingDomains([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.tunnel_profiles.TunnelProfileBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TunnelProfileBaseModel {
    #[serde(rename = "authentication_override", default)]
    pub authentication_override: Patch<AuthenticationOverride>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "no_direct_access_to_local_network", default)]
    pub no_direct_access_to_local_network: Patch<bool>,
    #[serde(rename = "os", default)]
    pub os: Patch<Vec<TunnelOperatingSystem>>,
    #[serde(rename = "retrieve_framed_ip_address", default)]
    pub retrieve_framed_ip_address: Patch<bool>,
    #[serde(rename = "source_address", default)]
    pub source_address: Patch<SourceAddress>,
    #[serde(rename = "source_user", default)]
    pub source_user: Patch<Vec<String>>,
    #[serde(rename = "split_tunneling", default)]
    pub split_tunneling: Patch<SplitTunneling>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TunnelProfileBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "authentication_override",
            "name",
            "no_direct_access_to_local_network",
            "os",
            "retrieve_framed_ip_address",
            "source_address",
            "source_user",
            "split_tunneling",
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
        if !self.authentication_override.is_unset() {
            map.serialize_entry("authentication_override", &self.authentication_override)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.no_direct_access_to_local_network.is_unset() {
            map.serialize_entry(
                "no_direct_access_to_local_network",
                &self.no_direct_access_to_local_network,
            )?;
        }
        if !self.os.is_unset() {
            map.serialize_entry("os", &self.os)?;
        }
        if !self.retrieve_framed_ip_address.is_unset() {
            map.serialize_entry(
                "retrieve_framed_ip_address",
                &self.retrieve_framed_ip_address,
            )?;
        }
        if !self.source_address.is_unset() {
            map.serialize_entry("source_address", &self.source_address)?;
        }
        if !self.source_user.is_unset() {
            map.serialize_entry("source_user", &self.source_user)?;
        }
        if !self.split_tunneling.is_unset() {
            map.serialize_entry("split_tunneling", &self.split_tunneling)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TunnelProfileBaseModel {
    pub fn builder() -> TunnelProfileBaseModelBuilder {
        <TunnelProfileBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct TunnelProfileBaseModelBuilder {
    authentication_override: Patch<AuthenticationOverride>,
    name: Option<String>,
    no_direct_access_to_local_network: Patch<bool>,
    os: Patch<Vec<TunnelOperatingSystem>>,
    retrieve_framed_ip_address: Patch<bool>,
    source_address: Patch<SourceAddress>,
    source_user: Patch<Vec<String>>,
    split_tunneling: Patch<SplitTunneling>,
    extensions: Extensions<JsonValue>,
}
impl TunnelProfileBaseModelBuilder {
    pub fn authentication_override(mut self, value: Patch<AuthenticationOverride>) -> Self {
        self.authentication_override = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn no_direct_access_to_local_network(mut self, value: Patch<bool>) -> Self {
        self.no_direct_access_to_local_network = value;
        self
    }
    pub fn os(mut self, value: Patch<Vec<TunnelOperatingSystem>>) -> Self {
        self.os = value;
        self
    }
    pub fn retrieve_framed_ip_address(mut self, value: Patch<bool>) -> Self {
        self.retrieve_framed_ip_address = value;
        self
    }
    pub fn source_address(mut self, value: Patch<SourceAddress>) -> Self {
        self.source_address = value;
        self
    }
    pub fn source_user(mut self, value: Patch<Vec<String>>) -> Self {
        self.source_user = value;
        self
    }
    pub fn split_tunneling(mut self, value: Patch<SplitTunneling>) -> Self {
        self.split_tunneling = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TunnelProfileBaseModel> {
        Ok(TunnelProfileBaseModel {
            authentication_override: self.authentication_override,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            no_direct_access_to_local_network: self.no_direct_access_to_local_network,
            os: self.os,
            retrieve_framed_ip_address: self.retrieve_framed_ip_address,
            source_address: self.source_address,
            source_user: self.source_user,
            split_tunneling: self.split_tunneling,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for TunnelProfileBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TunnelProfileBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for TunnelProfileBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TunnelProfileBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.tunnel_profiles.TunnelProfileCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TunnelProfileCreateModel {
    #[serde(rename = "authentication_override", default)]
    pub authentication_override: Patch<AuthenticationOverride>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "no_direct_access_to_local_network", default)]
    pub no_direct_access_to_local_network: Patch<bool>,
    #[serde(rename = "os", default)]
    pub os: Patch<Vec<TunnelOperatingSystem>>,
    #[serde(rename = "retrieve_framed_ip_address", default)]
    pub retrieve_framed_ip_address: Patch<bool>,
    #[serde(rename = "source_address", default)]
    pub source_address: Patch<SourceAddress>,
    #[serde(rename = "source_user", default)]
    pub source_user: Patch<Vec<String>>,
    #[serde(rename = "split_tunneling", default)]
    pub split_tunneling: Patch<SplitTunneling>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TunnelProfileCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "authentication_override",
            "name",
            "no_direct_access_to_local_network",
            "os",
            "retrieve_framed_ip_address",
            "source_address",
            "source_user",
            "split_tunneling",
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
        if !self.authentication_override.is_unset() {
            map.serialize_entry("authentication_override", &self.authentication_override)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.no_direct_access_to_local_network.is_unset() {
            map.serialize_entry(
                "no_direct_access_to_local_network",
                &self.no_direct_access_to_local_network,
            )?;
        }
        if !self.os.is_unset() {
            map.serialize_entry("os", &self.os)?;
        }
        if !self.retrieve_framed_ip_address.is_unset() {
            map.serialize_entry(
                "retrieve_framed_ip_address",
                &self.retrieve_framed_ip_address,
            )?;
        }
        if !self.source_address.is_unset() {
            map.serialize_entry("source_address", &self.source_address)?;
        }
        if !self.source_user.is_unset() {
            map.serialize_entry("source_user", &self.source_user)?;
        }
        if !self.split_tunneling.is_unset() {
            map.serialize_entry("split_tunneling", &self.split_tunneling)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TunnelProfileCreateModel {
    pub fn builder() -> TunnelProfileCreateModelBuilder {
        <TunnelProfileCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct TunnelProfileCreateModelBuilder {
    authentication_override: Patch<AuthenticationOverride>,
    name: Option<String>,
    no_direct_access_to_local_network: Patch<bool>,
    os: Patch<Vec<TunnelOperatingSystem>>,
    retrieve_framed_ip_address: Patch<bool>,
    source_address: Patch<SourceAddress>,
    source_user: Patch<Vec<String>>,
    split_tunneling: Patch<SplitTunneling>,
    extensions: Extensions<JsonValue>,
}
impl TunnelProfileCreateModelBuilder {
    pub fn authentication_override(mut self, value: Patch<AuthenticationOverride>) -> Self {
        self.authentication_override = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn no_direct_access_to_local_network(mut self, value: Patch<bool>) -> Self {
        self.no_direct_access_to_local_network = value;
        self
    }
    pub fn os(mut self, value: Patch<Vec<TunnelOperatingSystem>>) -> Self {
        self.os = value;
        self
    }
    pub fn retrieve_framed_ip_address(mut self, value: Patch<bool>) -> Self {
        self.retrieve_framed_ip_address = value;
        self
    }
    pub fn source_address(mut self, value: Patch<SourceAddress>) -> Self {
        self.source_address = value;
        self
    }
    pub fn source_user(mut self, value: Patch<Vec<String>>) -> Self {
        self.source_user = value;
        self
    }
    pub fn split_tunneling(mut self, value: Patch<SplitTunneling>) -> Self {
        self.split_tunneling = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TunnelProfileCreateModel> {
        Ok(TunnelProfileCreateModel {
            authentication_override: self.authentication_override,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            no_direct_access_to_local_network: self.no_direct_access_to_local_network,
            os: self.os,
            retrieve_framed_ip_address: self.retrieve_framed_ip_address,
            source_address: self.source_address,
            source_user: self.source_user,
            split_tunneling: self.split_tunneling,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for TunnelProfileCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TunnelProfileCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for TunnelProfileCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TunnelProfileCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.tunnel_profiles.TunnelProfileResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TunnelProfileResponseModel {
    #[serde(rename = "authentication_override", default)]
    pub authentication_override: Patch<AuthenticationOverride>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "no_direct_access_to_local_network", default)]
    pub no_direct_access_to_local_network: Patch<bool>,
    #[serde(rename = "os", default)]
    pub os: Patch<Vec<TunnelOperatingSystem>>,
    #[serde(rename = "retrieve_framed_ip_address", default)]
    pub retrieve_framed_ip_address: Patch<bool>,
    #[serde(rename = "source_address", default)]
    pub source_address: Patch<SourceAddress>,
    #[serde(rename = "source_user", default)]
    pub source_user: Patch<Vec<String>>,
    #[serde(rename = "split_tunneling", default)]
    pub split_tunneling: Patch<SplitTunneling>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TunnelProfileResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "authentication_override",
            "folder",
            "name",
            "no_direct_access_to_local_network",
            "os",
            "retrieve_framed_ip_address",
            "source_address",
            "source_user",
            "split_tunneling",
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
        if !self.authentication_override.is_unset() {
            map.serialize_entry("authentication_override", &self.authentication_override)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.no_direct_access_to_local_network.is_unset() {
            map.serialize_entry(
                "no_direct_access_to_local_network",
                &self.no_direct_access_to_local_network,
            )?;
        }
        if !self.os.is_unset() {
            map.serialize_entry("os", &self.os)?;
        }
        if !self.retrieve_framed_ip_address.is_unset() {
            map.serialize_entry(
                "retrieve_framed_ip_address",
                &self.retrieve_framed_ip_address,
            )?;
        }
        if !self.source_address.is_unset() {
            map.serialize_entry("source_address", &self.source_address)?;
        }
        if !self.source_user.is_unset() {
            map.serialize_entry("source_user", &self.source_user)?;
        }
        if !self.split_tunneling.is_unset() {
            map.serialize_entry("split_tunneling", &self.split_tunneling)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TunnelProfileResponseModel {
    pub fn builder() -> TunnelProfileResponseModelBuilder {
        <TunnelProfileResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct TunnelProfileResponseModelBuilder {
    authentication_override: Patch<AuthenticationOverride>,
    folder: Patch<String>,
    name: Option<String>,
    no_direct_access_to_local_network: Patch<bool>,
    os: Patch<Vec<TunnelOperatingSystem>>,
    retrieve_framed_ip_address: Patch<bool>,
    source_address: Patch<SourceAddress>,
    source_user: Patch<Vec<String>>,
    split_tunneling: Patch<SplitTunneling>,
    extensions: Extensions<JsonValue>,
}
impl TunnelProfileResponseModelBuilder {
    pub fn authentication_override(mut self, value: Patch<AuthenticationOverride>) -> Self {
        self.authentication_override = value;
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
    pub fn no_direct_access_to_local_network(mut self, value: Patch<bool>) -> Self {
        self.no_direct_access_to_local_network = value;
        self
    }
    pub fn os(mut self, value: Patch<Vec<TunnelOperatingSystem>>) -> Self {
        self.os = value;
        self
    }
    pub fn retrieve_framed_ip_address(mut self, value: Patch<bool>) -> Self {
        self.retrieve_framed_ip_address = value;
        self
    }
    pub fn source_address(mut self, value: Patch<SourceAddress>) -> Self {
        self.source_address = value;
        self
    }
    pub fn source_user(mut self, value: Patch<Vec<String>>) -> Self {
        self.source_user = value;
        self
    }
    pub fn split_tunneling(mut self, value: Patch<SplitTunneling>) -> Self {
        self.split_tunneling = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TunnelProfileResponseModel> {
        Ok(TunnelProfileResponseModel {
            authentication_override: self.authentication_override,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            no_direct_access_to_local_network: self.no_direct_access_to_local_network,
            os: self.os,
            retrieve_framed_ip_address: self.retrieve_framed_ip_address,
            source_address: self.source_address,
            source_user: self.source_user,
            split_tunneling: self.split_tunneling,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for TunnelProfileResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TunnelProfileResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for TunnelProfileResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TunnelProfileResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.tunnel_profiles.TunnelProfileUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TunnelProfileUpdateModel {
    #[serde(rename = "authentication_override", default)]
    pub authentication_override: Patch<AuthenticationOverride>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "no_direct_access_to_local_network", default)]
    pub no_direct_access_to_local_network: Patch<bool>,
    #[serde(rename = "os", default)]
    pub os: Patch<Vec<TunnelOperatingSystem>>,
    #[serde(rename = "retrieve_framed_ip_address", default)]
    pub retrieve_framed_ip_address: Patch<bool>,
    #[serde(rename = "source_address", default)]
    pub source_address: Patch<SourceAddress>,
    #[serde(rename = "source_user", default)]
    pub source_user: Patch<Vec<String>>,
    #[serde(rename = "split_tunneling", default)]
    pub split_tunneling: Patch<SplitTunneling>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TunnelProfileUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "authentication_override",
            "name",
            "no_direct_access_to_local_network",
            "os",
            "retrieve_framed_ip_address",
            "source_address",
            "source_user",
            "split_tunneling",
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
        if !self.authentication_override.is_unset() {
            map.serialize_entry("authentication_override", &self.authentication_override)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.no_direct_access_to_local_network.is_unset() {
            map.serialize_entry(
                "no_direct_access_to_local_network",
                &self.no_direct_access_to_local_network,
            )?;
        }
        if !self.os.is_unset() {
            map.serialize_entry("os", &self.os)?;
        }
        if !self.retrieve_framed_ip_address.is_unset() {
            map.serialize_entry(
                "retrieve_framed_ip_address",
                &self.retrieve_framed_ip_address,
            )?;
        }
        if !self.source_address.is_unset() {
            map.serialize_entry("source_address", &self.source_address)?;
        }
        if !self.source_user.is_unset() {
            map.serialize_entry("source_user", &self.source_user)?;
        }
        if !self.split_tunneling.is_unset() {
            map.serialize_entry("split_tunneling", &self.split_tunneling)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TunnelProfileUpdateModel {
    pub fn builder() -> TunnelProfileUpdateModelBuilder {
        <TunnelProfileUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct TunnelProfileUpdateModelBuilder {
    authentication_override: Patch<AuthenticationOverride>,
    name: Option<String>,
    no_direct_access_to_local_network: Patch<bool>,
    os: Patch<Vec<TunnelOperatingSystem>>,
    retrieve_framed_ip_address: Patch<bool>,
    source_address: Patch<SourceAddress>,
    source_user: Patch<Vec<String>>,
    split_tunneling: Patch<SplitTunneling>,
    extensions: Extensions<JsonValue>,
}
impl TunnelProfileUpdateModelBuilder {
    pub fn authentication_override(mut self, value: Patch<AuthenticationOverride>) -> Self {
        self.authentication_override = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn no_direct_access_to_local_network(mut self, value: Patch<bool>) -> Self {
        self.no_direct_access_to_local_network = value;
        self
    }
    pub fn os(mut self, value: Patch<Vec<TunnelOperatingSystem>>) -> Self {
        self.os = value;
        self
    }
    pub fn retrieve_framed_ip_address(mut self, value: Patch<bool>) -> Self {
        self.retrieve_framed_ip_address = value;
        self
    }
    pub fn source_address(mut self, value: Patch<SourceAddress>) -> Self {
        self.source_address = value;
        self
    }
    pub fn source_user(mut self, value: Patch<Vec<String>>) -> Self {
        self.source_user = value;
        self
    }
    pub fn split_tunneling(mut self, value: Patch<SplitTunneling>) -> Self {
        self.split_tunneling = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TunnelProfileUpdateModel> {
        Ok(TunnelProfileUpdateModel {
            authentication_override: self.authentication_override,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            no_direct_access_to_local_network: self.no_direct_access_to_local_network,
            os: self.os,
            retrieve_framed_ip_address: self.retrieve_framed_ip_address,
            source_address: self.source_address,
            source_user: self.source_user,
            split_tunneling: self.split_tunneling,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for TunnelProfileUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TunnelProfileUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for TunnelProfileUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TunnelProfileUpdateModel([REDACTED])")
    }
}
