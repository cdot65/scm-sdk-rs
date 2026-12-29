//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.network.dns_proxy`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.dns_proxy.DnsProxyBaseModel`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DnsProxyBaseModel {
    #[serde(rename = "cache", default)]
    pub cache: Patch<DnsProxyCache>,
    #[serde(rename = "default", default)]
    pub default: Patch<DnsProxyDefaultServer>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "domain_servers", default)]
    pub domain_servers: Patch<Vec<DnsProxyDomainServer>>,
    #[serde(rename = "enabled", default)]
    pub enabled: Patch<bool>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "interface", default)]
    pub interface: Patch<Vec<String>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "static_entries", default)]
    pub static_entries: Patch<Vec<DnsProxyStaticEntry>>,
    #[serde(rename = "tcp_queries", default)]
    pub tcp_queries: Patch<DnsProxyTcpQueries>,
    #[serde(rename = "udp_queries", default)]
    pub udp_queries: Patch<DnsProxyUdpQueries>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DnsProxyBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "cache",
            "default",
            "device",
            "domain_servers",
            "enabled",
            "folder",
            "interface",
            "name",
            "snippet",
            "static_entries",
            "tcp_queries",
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
        if !self.cache.is_unset() {
            map.serialize_entry("cache", &self.cache)?;
        }
        if !self.default.is_unset() {
            map.serialize_entry("default", &self.default)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.domain_servers.is_unset() {
            map.serialize_entry("domain_servers", &self.domain_servers)?;
        }
        if !self.enabled.is_unset() {
            map.serialize_entry("enabled", &self.enabled)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.interface.is_unset() {
            map.serialize_entry("interface", &self.interface)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.static_entries.is_unset() {
            map.serialize_entry("static_entries", &self.static_entries)?;
        }
        if !self.tcp_queries.is_unset() {
            map.serialize_entry("tcp_queries", &self.tcp_queries)?;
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
impl DnsProxyBaseModel {
    pub fn builder() -> DnsProxyBaseModelBuilder {
        <DnsProxyBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DnsProxyBaseModelBuilder {
    cache: Patch<DnsProxyCache>,
    default: Patch<DnsProxyDefaultServer>,
    device: Patch<String>,
    domain_servers: Patch<Vec<DnsProxyDomainServer>>,
    enabled: Patch<bool>,
    folder: Patch<String>,
    interface: Patch<Vec<String>>,
    name: Option<String>,
    snippet: Patch<String>,
    static_entries: Patch<Vec<DnsProxyStaticEntry>>,
    tcp_queries: Patch<DnsProxyTcpQueries>,
    udp_queries: Patch<DnsProxyUdpQueries>,
    extensions: Extensions<JsonValue>,
}
impl DnsProxyBaseModelBuilder {
    pub fn cache(mut self, value: Patch<DnsProxyCache>) -> Self {
        self.cache = value;
        self
    }
    pub fn default(mut self, value: Patch<DnsProxyDefaultServer>) -> Self {
        self.default = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn domain_servers(mut self, value: Patch<Vec<DnsProxyDomainServer>>) -> Self {
        self.domain_servers = value;
        self
    }
    pub fn enabled(mut self, value: Patch<bool>) -> Self {
        self.enabled = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn interface(mut self, value: Patch<Vec<String>>) -> Self {
        self.interface = value;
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
    pub fn static_entries(mut self, value: Patch<Vec<DnsProxyStaticEntry>>) -> Self {
        self.static_entries = value;
        self
    }
    pub fn tcp_queries(mut self, value: Patch<DnsProxyTcpQueries>) -> Self {
        self.tcp_queries = value;
        self
    }
    pub fn udp_queries(mut self, value: Patch<DnsProxyUdpQueries>) -> Self {
        self.udp_queries = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DnsProxyBaseModel> {
        Ok(DnsProxyBaseModel {
            cache: self.cache,
            default: self.default,
            device: self.device,
            domain_servers: self.domain_servers,
            enabled: self.enabled,
            folder: self.folder,
            interface: self.interface,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            static_entries: self.static_entries,
            tcp_queries: self.tcp_queries,
            udp_queries: self.udp_queries,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DnsProxyBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DnsProxyBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DnsProxyBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DnsProxyBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.dns_proxy.DnsProxyCache`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DnsProxyCache {
    #[serde(rename = "cache_edns", default)]
    pub cache_edns: Patch<bool>,
    #[serde(rename = "enabled")]
    pub enabled: bool,
    #[serde(rename = "max_ttl", default)]
    pub max_ttl: Patch<DnsProxyCacheMaxTtl>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DnsProxyCache {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["cache_edns", "enabled", "max_ttl"];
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
        if !self.cache_edns.is_unset() {
            map.serialize_entry("cache_edns", &self.cache_edns)?;
        }
        map.serialize_entry("enabled", &self.enabled)?;
        if !self.max_ttl.is_unset() {
            map.serialize_entry("max_ttl", &self.max_ttl)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DnsProxyCache {
    pub fn builder() -> DnsProxyCacheBuilder {
        <DnsProxyCacheBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DnsProxyCacheBuilder {
    cache_edns: Patch<bool>,
    enabled: Option<bool>,
    max_ttl: Patch<DnsProxyCacheMaxTtl>,
    extensions: Extensions<JsonValue>,
}
impl DnsProxyCacheBuilder {
    pub fn cache_edns(mut self, value: Patch<bool>) -> Self {
        self.cache_edns = value;
        self
    }
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }
    pub fn max_ttl(mut self, value: Patch<DnsProxyCacheMaxTtl>) -> Self {
        self.max_ttl = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DnsProxyCache> {
        Ok(DnsProxyCache {
            cache_edns: self.cache_edns,
            enabled: self
                .enabled
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            max_ttl: self.max_ttl,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DnsProxyCacheBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DnsProxyCacheBuilder([REDACTED])")
    }
}
impl fmt::Debug for DnsProxyCache {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DnsProxyCache([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.dns_proxy.DnsProxyCacheMaxTtl`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DnsProxyCacheMaxTtl {
    #[serde(rename = "enabled")]
    pub enabled: bool,
    #[serde(rename = "time_to_live", default)]
    pub time_to_live: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DnsProxyCacheMaxTtl {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["enabled", "time_to_live"];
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
        map.serialize_entry("enabled", &self.enabled)?;
        if !self.time_to_live.is_unset() {
            map.serialize_entry("time_to_live", &self.time_to_live)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DnsProxyCacheMaxTtl {
    pub fn builder() -> DnsProxyCacheMaxTtlBuilder {
        <DnsProxyCacheMaxTtlBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DnsProxyCacheMaxTtlBuilder {
    enabled: Option<bool>,
    time_to_live: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl DnsProxyCacheMaxTtlBuilder {
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }
    pub fn time_to_live(mut self, value: Patch<i64>) -> Self {
        self.time_to_live = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DnsProxyCacheMaxTtl> {
        Ok(DnsProxyCacheMaxTtl {
            enabled: self
                .enabled
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            time_to_live: self.time_to_live,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DnsProxyCacheMaxTtlBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DnsProxyCacheMaxTtlBuilder([REDACTED])")
    }
}
impl fmt::Debug for DnsProxyCacheMaxTtl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DnsProxyCacheMaxTtl([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.dns_proxy.DnsProxyCreateModel`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DnsProxyCreateModel {
    #[serde(rename = "cache", default)]
    pub cache: Patch<DnsProxyCache>,
    #[serde(rename = "default", default)]
    pub default: Patch<DnsProxyDefaultServer>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "domain_servers", default)]
    pub domain_servers: Patch<Vec<DnsProxyDomainServer>>,
    #[serde(rename = "enabled", default)]
    pub enabled: Patch<bool>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "interface", default)]
    pub interface: Patch<Vec<String>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "static_entries", default)]
    pub static_entries: Patch<Vec<DnsProxyStaticEntry>>,
    #[serde(rename = "tcp_queries", default)]
    pub tcp_queries: Patch<DnsProxyTcpQueries>,
    #[serde(rename = "udp_queries", default)]
    pub udp_queries: Patch<DnsProxyUdpQueries>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DnsProxyCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "cache",
            "default",
            "device",
            "domain_servers",
            "enabled",
            "folder",
            "interface",
            "name",
            "snippet",
            "static_entries",
            "tcp_queries",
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
        if !self.cache.is_unset() {
            map.serialize_entry("cache", &self.cache)?;
        }
        if !self.default.is_unset() {
            map.serialize_entry("default", &self.default)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.domain_servers.is_unset() {
            map.serialize_entry("domain_servers", &self.domain_servers)?;
        }
        if !self.enabled.is_unset() {
            map.serialize_entry("enabled", &self.enabled)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.interface.is_unset() {
            map.serialize_entry("interface", &self.interface)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.static_entries.is_unset() {
            map.serialize_entry("static_entries", &self.static_entries)?;
        }
        if !self.tcp_queries.is_unset() {
            map.serialize_entry("tcp_queries", &self.tcp_queries)?;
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
impl DnsProxyCreateModel {
    pub fn builder() -> DnsProxyCreateModelBuilder {
        <DnsProxyCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DnsProxyCreateModelBuilder {
    cache: Patch<DnsProxyCache>,
    default: Patch<DnsProxyDefaultServer>,
    device: Patch<String>,
    domain_servers: Patch<Vec<DnsProxyDomainServer>>,
    enabled: Patch<bool>,
    folder: Patch<String>,
    interface: Patch<Vec<String>>,
    name: Option<String>,
    snippet: Patch<String>,
    static_entries: Patch<Vec<DnsProxyStaticEntry>>,
    tcp_queries: Patch<DnsProxyTcpQueries>,
    udp_queries: Patch<DnsProxyUdpQueries>,
    extensions: Extensions<JsonValue>,
}
impl DnsProxyCreateModelBuilder {
    pub fn cache(mut self, value: Patch<DnsProxyCache>) -> Self {
        self.cache = value;
        self
    }
    pub fn default(mut self, value: Patch<DnsProxyDefaultServer>) -> Self {
        self.default = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn domain_servers(mut self, value: Patch<Vec<DnsProxyDomainServer>>) -> Self {
        self.domain_servers = value;
        self
    }
    pub fn enabled(mut self, value: Patch<bool>) -> Self {
        self.enabled = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn interface(mut self, value: Patch<Vec<String>>) -> Self {
        self.interface = value;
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
    pub fn static_entries(mut self, value: Patch<Vec<DnsProxyStaticEntry>>) -> Self {
        self.static_entries = value;
        self
    }
    pub fn tcp_queries(mut self, value: Patch<DnsProxyTcpQueries>) -> Self {
        self.tcp_queries = value;
        self
    }
    pub fn udp_queries(mut self, value: Patch<DnsProxyUdpQueries>) -> Self {
        self.udp_queries = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DnsProxyCreateModel> {
        Ok(DnsProxyCreateModel {
            cache: self.cache,
            default: self.default,
            device: self.device,
            domain_servers: self.domain_servers,
            enabled: self.enabled,
            folder: self.folder,
            interface: self.interface,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            static_entries: self.static_entries,
            tcp_queries: self.tcp_queries,
            udp_queries: self.udp_queries,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DnsProxyCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DnsProxyCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DnsProxyCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DnsProxyCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.dns_proxy.DnsProxyDefaultServer`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DnsProxyDefaultServer {
    #[serde(rename = "inheritance", default)]
    pub inheritance: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "primary")]
    pub primary: String,
    #[serde(rename = "secondary", default)]
    pub secondary: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DnsProxyDefaultServer {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["inheritance", "primary", "secondary"];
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
        if !self.inheritance.is_unset() {
            map.serialize_entry("inheritance", &self.inheritance)?;
        }
        map.serialize_entry("primary", &self.primary)?;
        if !self.secondary.is_unset() {
            map.serialize_entry("secondary", &self.secondary)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DnsProxyDefaultServer {
    pub fn builder() -> DnsProxyDefaultServerBuilder {
        <DnsProxyDefaultServerBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DnsProxyDefaultServerBuilder {
    inheritance: Patch<TypedMap<JsonValue>>,
    primary: Option<String>,
    secondary: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl DnsProxyDefaultServerBuilder {
    pub fn inheritance(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.inheritance = value;
        self
    }
    pub fn primary(mut self, value: String) -> Self {
        self.primary = Some(value);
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
    pub fn build(self) -> crate::Result<DnsProxyDefaultServer> {
        Ok(DnsProxyDefaultServer {
            inheritance: self.inheritance,
            primary: self
                .primary
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            secondary: self.secondary,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DnsProxyDefaultServerBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DnsProxyDefaultServerBuilder([REDACTED])")
    }
}
impl fmt::Debug for DnsProxyDefaultServer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DnsProxyDefaultServer([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.dns_proxy.DnsProxyDomainServer`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DnsProxyDomainServer {
    #[serde(rename = "cacheable", default)]
    pub cacheable: Patch<bool>,
    #[serde(rename = "domain_name", default)]
    pub domain_name: Patch<Vec<String>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "primary")]
    pub primary: String,
    #[serde(rename = "secondary", default)]
    pub secondary: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DnsProxyDomainServer {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["cacheable", "domain_name", "name", "primary", "secondary"];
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
        if !self.cacheable.is_unset() {
            map.serialize_entry("cacheable", &self.cacheable)?;
        }
        if !self.domain_name.is_unset() {
            map.serialize_entry("domain_name", &self.domain_name)?;
        }
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("primary", &self.primary)?;
        if !self.secondary.is_unset() {
            map.serialize_entry("secondary", &self.secondary)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DnsProxyDomainServer {
    pub fn builder() -> DnsProxyDomainServerBuilder {
        <DnsProxyDomainServerBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DnsProxyDomainServerBuilder {
    cacheable: Patch<bool>,
    domain_name: Patch<Vec<String>>,
    name: Option<String>,
    primary: Option<String>,
    secondary: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl DnsProxyDomainServerBuilder {
    pub fn cacheable(mut self, value: Patch<bool>) -> Self {
        self.cacheable = value;
        self
    }
    pub fn domain_name(mut self, value: Patch<Vec<String>>) -> Self {
        self.domain_name = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn primary(mut self, value: String) -> Self {
        self.primary = Some(value);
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
    pub fn build(self) -> crate::Result<DnsProxyDomainServer> {
        Ok(DnsProxyDomainServer {
            cacheable: self.cacheable,
            domain_name: self.domain_name,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            primary: self
                .primary
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            secondary: self.secondary,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DnsProxyDomainServerBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DnsProxyDomainServerBuilder([REDACTED])")
    }
}
impl fmt::Debug for DnsProxyDomainServer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DnsProxyDomainServer([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.dns_proxy.DnsProxyResponseModel`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DnsProxyResponseModel {
    #[serde(rename = "cache", default)]
    pub cache: Patch<DnsProxyCache>,
    #[serde(rename = "default", default)]
    pub default: Patch<DnsProxyDefaultServer>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "domain_servers", default)]
    pub domain_servers: Patch<Vec<DnsProxyDomainServer>>,
    #[serde(rename = "enabled", default)]
    pub enabled: Patch<bool>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "interface", default)]
    pub interface: Patch<Vec<String>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "static_entries", default)]
    pub static_entries: Patch<Vec<DnsProxyStaticEntry>>,
    #[serde(rename = "tcp_queries", default)]
    pub tcp_queries: Patch<DnsProxyTcpQueries>,
    #[serde(rename = "udp_queries", default)]
    pub udp_queries: Patch<DnsProxyUdpQueries>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DnsProxyResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "cache",
            "default",
            "device",
            "domain_servers",
            "enabled",
            "folder",
            "id",
            "interface",
            "name",
            "snippet",
            "static_entries",
            "tcp_queries",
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
        if !self.cache.is_unset() {
            map.serialize_entry("cache", &self.cache)?;
        }
        if !self.default.is_unset() {
            map.serialize_entry("default", &self.default)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.domain_servers.is_unset() {
            map.serialize_entry("domain_servers", &self.domain_servers)?;
        }
        if !self.enabled.is_unset() {
            map.serialize_entry("enabled", &self.enabled)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.interface.is_unset() {
            map.serialize_entry("interface", &self.interface)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.static_entries.is_unset() {
            map.serialize_entry("static_entries", &self.static_entries)?;
        }
        if !self.tcp_queries.is_unset() {
            map.serialize_entry("tcp_queries", &self.tcp_queries)?;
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
impl DnsProxyResponseModel {
    pub fn builder() -> DnsProxyResponseModelBuilder {
        <DnsProxyResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DnsProxyResponseModelBuilder {
    cache: Patch<DnsProxyCache>,
    default: Patch<DnsProxyDefaultServer>,
    device: Patch<String>,
    domain_servers: Patch<Vec<DnsProxyDomainServer>>,
    enabled: Patch<bool>,
    folder: Patch<String>,
    id: Option<String>,
    interface: Patch<Vec<String>>,
    name: Option<String>,
    snippet: Patch<String>,
    static_entries: Patch<Vec<DnsProxyStaticEntry>>,
    tcp_queries: Patch<DnsProxyTcpQueries>,
    udp_queries: Patch<DnsProxyUdpQueries>,
    extensions: Extensions<JsonValue>,
}
impl DnsProxyResponseModelBuilder {
    pub fn cache(mut self, value: Patch<DnsProxyCache>) -> Self {
        self.cache = value;
        self
    }
    pub fn default(mut self, value: Patch<DnsProxyDefaultServer>) -> Self {
        self.default = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn domain_servers(mut self, value: Patch<Vec<DnsProxyDomainServer>>) -> Self {
        self.domain_servers = value;
        self
    }
    pub fn enabled(mut self, value: Patch<bool>) -> Self {
        self.enabled = value;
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
    pub fn interface(mut self, value: Patch<Vec<String>>) -> Self {
        self.interface = value;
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
    pub fn static_entries(mut self, value: Patch<Vec<DnsProxyStaticEntry>>) -> Self {
        self.static_entries = value;
        self
    }
    pub fn tcp_queries(mut self, value: Patch<DnsProxyTcpQueries>) -> Self {
        self.tcp_queries = value;
        self
    }
    pub fn udp_queries(mut self, value: Patch<DnsProxyUdpQueries>) -> Self {
        self.udp_queries = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DnsProxyResponseModel> {
        Ok(DnsProxyResponseModel {
            cache: self.cache,
            default: self.default,
            device: self.device,
            domain_servers: self.domain_servers,
            enabled: self.enabled,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            interface: self.interface,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            static_entries: self.static_entries,
            tcp_queries: self.tcp_queries,
            udp_queries: self.udp_queries,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DnsProxyResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DnsProxyResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DnsProxyResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DnsProxyResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.dns_proxy.DnsProxyStaticEntry`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DnsProxyStaticEntry {
    #[serde(rename = "address")]
    pub address: Vec<String>,
    #[serde(rename = "domain")]
    pub domain: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DnsProxyStaticEntry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["address", "domain", "name"];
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
        map.serialize_entry("address", &self.address)?;
        map.serialize_entry("domain", &self.domain)?;
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DnsProxyStaticEntry {
    pub fn builder() -> DnsProxyStaticEntryBuilder {
        <DnsProxyStaticEntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DnsProxyStaticEntryBuilder {
    address: Option<Vec<String>>,
    domain: Option<String>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl DnsProxyStaticEntryBuilder {
    pub fn address(mut self, value: Vec<String>) -> Self {
        self.address = Some(value);
        self
    }
    pub fn domain(mut self, value: String) -> Self {
        self.domain = Some(value);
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
    pub fn build(self) -> crate::Result<DnsProxyStaticEntry> {
        Ok(DnsProxyStaticEntry {
            address: self
                .address
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            domain: self
                .domain
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DnsProxyStaticEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DnsProxyStaticEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for DnsProxyStaticEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DnsProxyStaticEntry([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.dns_proxy.DnsProxyTcpQueries`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DnsProxyTcpQueries {
    #[serde(rename = "enabled")]
    pub enabled: bool,
    #[serde(rename = "max_pending_requests", default)]
    pub max_pending_requests: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DnsProxyTcpQueries {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["enabled", "max_pending_requests"];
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
        map.serialize_entry("enabled", &self.enabled)?;
        if !self.max_pending_requests.is_unset() {
            map.serialize_entry("max_pending_requests", &self.max_pending_requests)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DnsProxyTcpQueries {
    pub fn builder() -> DnsProxyTcpQueriesBuilder {
        <DnsProxyTcpQueriesBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DnsProxyTcpQueriesBuilder {
    enabled: Option<bool>,
    max_pending_requests: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl DnsProxyTcpQueriesBuilder {
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }
    pub fn max_pending_requests(mut self, value: Patch<i64>) -> Self {
        self.max_pending_requests = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DnsProxyTcpQueries> {
        Ok(DnsProxyTcpQueries {
            enabled: self
                .enabled
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            max_pending_requests: self.max_pending_requests,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DnsProxyTcpQueriesBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DnsProxyTcpQueriesBuilder([REDACTED])")
    }
}
impl fmt::Debug for DnsProxyTcpQueries {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DnsProxyTcpQueries([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.dns_proxy.DnsProxyUdpQueries`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DnsProxyUdpQueries {
    #[serde(rename = "retries", default)]
    pub retries: Patch<DnsProxyUdpRetries>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DnsProxyUdpQueries {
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
impl DnsProxyUdpQueries {
    pub fn builder() -> DnsProxyUdpQueriesBuilder {
        <DnsProxyUdpQueriesBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DnsProxyUdpQueriesBuilder {
    retries: Patch<DnsProxyUdpRetries>,
    extensions: Extensions<JsonValue>,
}
impl DnsProxyUdpQueriesBuilder {
    pub fn retries(mut self, value: Patch<DnsProxyUdpRetries>) -> Self {
        self.retries = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DnsProxyUdpQueries> {
        Ok(DnsProxyUdpQueries {
            retries: self.retries,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DnsProxyUdpQueriesBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DnsProxyUdpQueriesBuilder([REDACTED])")
    }
}
impl fmt::Debug for DnsProxyUdpQueries {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DnsProxyUdpQueries([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.dns_proxy.DnsProxyUdpRetries`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DnsProxyUdpRetries {
    #[serde(rename = "attempts", default)]
    pub attempts: Patch<i64>,
    #[serde(rename = "interval", default)]
    pub interval: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DnsProxyUdpRetries {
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
impl DnsProxyUdpRetries {
    pub fn builder() -> DnsProxyUdpRetriesBuilder {
        <DnsProxyUdpRetriesBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DnsProxyUdpRetriesBuilder {
    attempts: Patch<i64>,
    interval: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl DnsProxyUdpRetriesBuilder {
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
    pub fn build(self) -> crate::Result<DnsProxyUdpRetries> {
        Ok(DnsProxyUdpRetries {
            attempts: self.attempts,
            interval: self.interval,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DnsProxyUdpRetriesBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DnsProxyUdpRetriesBuilder([REDACTED])")
    }
}
impl fmt::Debug for DnsProxyUdpRetries {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DnsProxyUdpRetries([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.dns_proxy.DnsProxyUpdateModel`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DnsProxyUpdateModel {
    #[serde(rename = "cache", default)]
    pub cache: Patch<DnsProxyCache>,
    #[serde(rename = "default", default)]
    pub default: Patch<DnsProxyDefaultServer>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "domain_servers", default)]
    pub domain_servers: Patch<Vec<DnsProxyDomainServer>>,
    #[serde(rename = "enabled", default)]
    pub enabled: Patch<bool>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "interface", default)]
    pub interface: Patch<Vec<String>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "static_entries", default)]
    pub static_entries: Patch<Vec<DnsProxyStaticEntry>>,
    #[serde(rename = "tcp_queries", default)]
    pub tcp_queries: Patch<DnsProxyTcpQueries>,
    #[serde(rename = "udp_queries", default)]
    pub udp_queries: Patch<DnsProxyUdpQueries>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DnsProxyUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "cache",
            "default",
            "device",
            "domain_servers",
            "enabled",
            "folder",
            "id",
            "interface",
            "name",
            "snippet",
            "static_entries",
            "tcp_queries",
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
        if !self.cache.is_unset() {
            map.serialize_entry("cache", &self.cache)?;
        }
        if !self.default.is_unset() {
            map.serialize_entry("default", &self.default)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.domain_servers.is_unset() {
            map.serialize_entry("domain_servers", &self.domain_servers)?;
        }
        if !self.enabled.is_unset() {
            map.serialize_entry("enabled", &self.enabled)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.interface.is_unset() {
            map.serialize_entry("interface", &self.interface)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.static_entries.is_unset() {
            map.serialize_entry("static_entries", &self.static_entries)?;
        }
        if !self.tcp_queries.is_unset() {
            map.serialize_entry("tcp_queries", &self.tcp_queries)?;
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
impl DnsProxyUpdateModel {
    pub fn builder() -> DnsProxyUpdateModelBuilder {
        <DnsProxyUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DnsProxyUpdateModelBuilder {
    cache: Patch<DnsProxyCache>,
    default: Patch<DnsProxyDefaultServer>,
    device: Patch<String>,
    domain_servers: Patch<Vec<DnsProxyDomainServer>>,
    enabled: Patch<bool>,
    folder: Patch<String>,
    id: Option<String>,
    interface: Patch<Vec<String>>,
    name: Option<String>,
    snippet: Patch<String>,
    static_entries: Patch<Vec<DnsProxyStaticEntry>>,
    tcp_queries: Patch<DnsProxyTcpQueries>,
    udp_queries: Patch<DnsProxyUdpQueries>,
    extensions: Extensions<JsonValue>,
}
impl DnsProxyUpdateModelBuilder {
    pub fn cache(mut self, value: Patch<DnsProxyCache>) -> Self {
        self.cache = value;
        self
    }
    pub fn default(mut self, value: Patch<DnsProxyDefaultServer>) -> Self {
        self.default = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn domain_servers(mut self, value: Patch<Vec<DnsProxyDomainServer>>) -> Self {
        self.domain_servers = value;
        self
    }
    pub fn enabled(mut self, value: Patch<bool>) -> Self {
        self.enabled = value;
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
    pub fn interface(mut self, value: Patch<Vec<String>>) -> Self {
        self.interface = value;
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
    pub fn static_entries(mut self, value: Patch<Vec<DnsProxyStaticEntry>>) -> Self {
        self.static_entries = value;
        self
    }
    pub fn tcp_queries(mut self, value: Patch<DnsProxyTcpQueries>) -> Self {
        self.tcp_queries = value;
        self
    }
    pub fn udp_queries(mut self, value: Patch<DnsProxyUdpQueries>) -> Self {
        self.udp_queries = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DnsProxyUpdateModel> {
        Ok(DnsProxyUpdateModel {
            cache: self.cache,
            default: self.default,
            device: self.device,
            domain_servers: self.domain_servers,
            enabled: self.enabled,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            interface: self.interface,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            static_entries: self.static_entries,
            tcp_queries: self.tcp_queries,
            udp_queries: self.udp_queries,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DnsProxyUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DnsProxyUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DnsProxyUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DnsProxyUpdateModel([REDACTED])")
    }
}
