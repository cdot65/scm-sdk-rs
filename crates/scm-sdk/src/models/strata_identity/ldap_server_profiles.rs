//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.identity.ldap_server_profiles`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.identity.ldap_server_profiles.LdapType`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum LdapType {
    ActiveDirectory,
    EDirectory,
    Sun,
    Other,
    Unknown(String),
}
impl LdapType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ActiveDirectory => "active-directory",
            Self::EDirectory => "e-directory",
            Self::Sun => "sun",
            Self::Other => "other",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for LdapType {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for LdapType {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "active-directory" => Self::ActiveDirectory,
            "e-directory" => Self::EDirectory,
            "sun" => Self::Sun,
            "other" => Self::Other,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for LdapType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LdapType([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.identity.ldap_server_profiles.LdapServer`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LdapServer {
    #[serde(rename = "address", default)]
    pub address: Patch<String>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "port", default)]
    pub port: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LdapServer {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["address", "name", "port"];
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
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.port.is_unset() {
            map.serialize_entry("port", &self.port)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LdapServer {
    pub fn builder() -> LdapServerBuilder {
        <LdapServerBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct LdapServerBuilder {
    address: Patch<String>,
    name: Patch<String>,
    port: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl LdapServerBuilder {
    pub fn address(mut self, value: Patch<String>) -> Self {
        self.address = value;
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn port(mut self, value: Patch<i64>) -> Self {
        self.port = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LdapServer> {
        Ok(LdapServer {
            address: self.address,
            name: self.name,
            port: self.port,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for LdapServerBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LdapServerBuilder([REDACTED])")
    }
}
impl fmt::Debug for LdapServer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LdapServer([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.identity.ldap_server_profiles.LdapServerProfileBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LdapServerProfileBaseModel {
    #[serde(rename = "base", default)]
    pub base: Patch<String>,
    #[serde(rename = "bind_dn", default)]
    pub bind_dn: Patch<String>,
    #[serde(rename = "bind_password", default)]
    pub bind_password: Patch<String>,
    #[serde(rename = "bind_timelimit", default)]
    pub bind_timelimit: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "ldap_type", default)]
    pub ldap_type: Patch<LdapType>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "retry_interval", default)]
    pub retry_interval: Patch<i64>,
    #[serde(rename = "server", default)]
    pub server: Patch<Vec<LdapServer>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "ssl", default)]
    pub ssl: Patch<bool>,
    #[serde(rename = "timelimit", default)]
    pub timelimit: Patch<i64>,
    #[serde(rename = "verify_server_certificate", default)]
    pub verify_server_certificate: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LdapServerProfileBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "base",
            "bind_dn",
            "bind_password",
            "bind_timelimit",
            "device",
            "folder",
            "ldap_type",
            "name",
            "retry_interval",
            "server",
            "snippet",
            "ssl",
            "timelimit",
            "verify_server_certificate",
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
        if !self.base.is_unset() {
            map.serialize_entry("base", &self.base)?;
        }
        if !self.bind_dn.is_unset() {
            map.serialize_entry("bind_dn", &self.bind_dn)?;
        }
        if !self.bind_password.is_unset() {
            map.serialize_entry("bind_password", &self.bind_password)?;
        }
        if !self.bind_timelimit.is_unset() {
            map.serialize_entry("bind_timelimit", &self.bind_timelimit)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.ldap_type.is_unset() {
            map.serialize_entry("ldap_type", &self.ldap_type)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.retry_interval.is_unset() {
            map.serialize_entry("retry_interval", &self.retry_interval)?;
        }
        if !self.server.is_unset() {
            map.serialize_entry("server", &self.server)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.ssl.is_unset() {
            map.serialize_entry("ssl", &self.ssl)?;
        }
        if !self.timelimit.is_unset() {
            map.serialize_entry("timelimit", &self.timelimit)?;
        }
        if !self.verify_server_certificate.is_unset() {
            map.serialize_entry("verify_server_certificate", &self.verify_server_certificate)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LdapServerProfileBaseModel {
    pub fn builder() -> LdapServerProfileBaseModelBuilder {
        <LdapServerProfileBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct LdapServerProfileBaseModelBuilder {
    base: Patch<String>,
    bind_dn: Patch<String>,
    bind_password: Patch<String>,
    bind_timelimit: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    ldap_type: Patch<LdapType>,
    name: Option<String>,
    retry_interval: Patch<i64>,
    server: Patch<Vec<LdapServer>>,
    snippet: Patch<String>,
    ssl: Patch<bool>,
    timelimit: Patch<i64>,
    verify_server_certificate: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl LdapServerProfileBaseModelBuilder {
    pub fn base(mut self, value: Patch<String>) -> Self {
        self.base = value;
        self
    }
    pub fn bind_dn(mut self, value: Patch<String>) -> Self {
        self.bind_dn = value;
        self
    }
    pub fn bind_password(mut self, value: Patch<String>) -> Self {
        self.bind_password = value;
        self
    }
    pub fn bind_timelimit(mut self, value: Patch<String>) -> Self {
        self.bind_timelimit = value;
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
    pub fn ldap_type(mut self, value: Patch<LdapType>) -> Self {
        self.ldap_type = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn retry_interval(mut self, value: Patch<i64>) -> Self {
        self.retry_interval = value;
        self
    }
    pub fn server(mut self, value: Patch<Vec<LdapServer>>) -> Self {
        self.server = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn ssl(mut self, value: Patch<bool>) -> Self {
        self.ssl = value;
        self
    }
    pub fn timelimit(mut self, value: Patch<i64>) -> Self {
        self.timelimit = value;
        self
    }
    pub fn verify_server_certificate(mut self, value: Patch<bool>) -> Self {
        self.verify_server_certificate = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LdapServerProfileBaseModel> {
        Ok(LdapServerProfileBaseModel {
            base: self.base,
            bind_dn: self.bind_dn,
            bind_password: self.bind_password,
            bind_timelimit: self.bind_timelimit,
            device: self.device,
            folder: self.folder,
            ldap_type: self.ldap_type,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            retry_interval: self.retry_interval,
            server: self.server,
            snippet: self.snippet,
            ssl: self.ssl,
            timelimit: self.timelimit,
            verify_server_certificate: self.verify_server_certificate,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for LdapServerProfileBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LdapServerProfileBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for LdapServerProfileBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LdapServerProfileBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.identity.ldap_server_profiles.LdapServerProfileCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LdapServerProfileCreateModel {
    #[serde(rename = "base", default)]
    pub base: Patch<String>,
    #[serde(rename = "bind_dn", default)]
    pub bind_dn: Patch<String>,
    #[serde(rename = "bind_password", default)]
    pub bind_password: Patch<String>,
    #[serde(rename = "bind_timelimit", default)]
    pub bind_timelimit: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "ldap_type", default)]
    pub ldap_type: Patch<LdapType>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "retry_interval", default)]
    pub retry_interval: Patch<i64>,
    #[serde(rename = "server", default)]
    pub server: Patch<Vec<LdapServer>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "ssl", default)]
    pub ssl: Patch<bool>,
    #[serde(rename = "timelimit", default)]
    pub timelimit: Patch<i64>,
    #[serde(rename = "verify_server_certificate", default)]
    pub verify_server_certificate: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LdapServerProfileCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "base",
            "bind_dn",
            "bind_password",
            "bind_timelimit",
            "device",
            "folder",
            "ldap_type",
            "name",
            "retry_interval",
            "server",
            "snippet",
            "ssl",
            "timelimit",
            "verify_server_certificate",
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
        if !self.base.is_unset() {
            map.serialize_entry("base", &self.base)?;
        }
        if !self.bind_dn.is_unset() {
            map.serialize_entry("bind_dn", &self.bind_dn)?;
        }
        if !self.bind_password.is_unset() {
            map.serialize_entry("bind_password", &self.bind_password)?;
        }
        if !self.bind_timelimit.is_unset() {
            map.serialize_entry("bind_timelimit", &self.bind_timelimit)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.ldap_type.is_unset() {
            map.serialize_entry("ldap_type", &self.ldap_type)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.retry_interval.is_unset() {
            map.serialize_entry("retry_interval", &self.retry_interval)?;
        }
        if !self.server.is_unset() {
            map.serialize_entry("server", &self.server)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.ssl.is_unset() {
            map.serialize_entry("ssl", &self.ssl)?;
        }
        if !self.timelimit.is_unset() {
            map.serialize_entry("timelimit", &self.timelimit)?;
        }
        if !self.verify_server_certificate.is_unset() {
            map.serialize_entry("verify_server_certificate", &self.verify_server_certificate)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LdapServerProfileCreateModel {
    pub fn builder() -> LdapServerProfileCreateModelBuilder {
        <LdapServerProfileCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct LdapServerProfileCreateModelBuilder {
    base: Patch<String>,
    bind_dn: Patch<String>,
    bind_password: Patch<String>,
    bind_timelimit: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    ldap_type: Patch<LdapType>,
    name: Option<String>,
    retry_interval: Patch<i64>,
    server: Patch<Vec<LdapServer>>,
    snippet: Patch<String>,
    ssl: Patch<bool>,
    timelimit: Patch<i64>,
    verify_server_certificate: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl LdapServerProfileCreateModelBuilder {
    pub fn base(mut self, value: Patch<String>) -> Self {
        self.base = value;
        self
    }
    pub fn bind_dn(mut self, value: Patch<String>) -> Self {
        self.bind_dn = value;
        self
    }
    pub fn bind_password(mut self, value: Patch<String>) -> Self {
        self.bind_password = value;
        self
    }
    pub fn bind_timelimit(mut self, value: Patch<String>) -> Self {
        self.bind_timelimit = value;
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
    pub fn ldap_type(mut self, value: Patch<LdapType>) -> Self {
        self.ldap_type = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn retry_interval(mut self, value: Patch<i64>) -> Self {
        self.retry_interval = value;
        self
    }
    pub fn server(mut self, value: Patch<Vec<LdapServer>>) -> Self {
        self.server = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn ssl(mut self, value: Patch<bool>) -> Self {
        self.ssl = value;
        self
    }
    pub fn timelimit(mut self, value: Patch<i64>) -> Self {
        self.timelimit = value;
        self
    }
    pub fn verify_server_certificate(mut self, value: Patch<bool>) -> Self {
        self.verify_server_certificate = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LdapServerProfileCreateModel> {
        Ok(LdapServerProfileCreateModel {
            base: self.base,
            bind_dn: self.bind_dn,
            bind_password: self.bind_password,
            bind_timelimit: self.bind_timelimit,
            device: self.device,
            folder: self.folder,
            ldap_type: self.ldap_type,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            retry_interval: self.retry_interval,
            server: self.server,
            snippet: self.snippet,
            ssl: self.ssl,
            timelimit: self.timelimit,
            verify_server_certificate: self.verify_server_certificate,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for LdapServerProfileCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LdapServerProfileCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for LdapServerProfileCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LdapServerProfileCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.identity.ldap_server_profiles.LdapServerProfileResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LdapServerProfileResponseModel {
    #[serde(rename = "base", default)]
    pub base: Patch<String>,
    #[serde(rename = "bind_dn", default)]
    pub bind_dn: Patch<String>,
    #[serde(rename = "bind_password", default)]
    pub bind_password: Patch<String>,
    #[serde(rename = "bind_timelimit", default)]
    pub bind_timelimit: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "ldap_type", default)]
    pub ldap_type: Patch<LdapType>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "retry_interval", default)]
    pub retry_interval: Patch<i64>,
    #[serde(rename = "server", default)]
    pub server: Patch<Vec<LdapServer>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "ssl", default)]
    pub ssl: Patch<bool>,
    #[serde(rename = "timelimit", default)]
    pub timelimit: Patch<i64>,
    #[serde(rename = "verify_server_certificate", default)]
    pub verify_server_certificate: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LdapServerProfileResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "base",
            "bind_dn",
            "bind_password",
            "bind_timelimit",
            "device",
            "folder",
            "id",
            "ldap_type",
            "name",
            "retry_interval",
            "server",
            "snippet",
            "ssl",
            "timelimit",
            "verify_server_certificate",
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
        if !self.base.is_unset() {
            map.serialize_entry("base", &self.base)?;
        }
        if !self.bind_dn.is_unset() {
            map.serialize_entry("bind_dn", &self.bind_dn)?;
        }
        if !self.bind_password.is_unset() {
            map.serialize_entry("bind_password", &self.bind_password)?;
        }
        if !self.bind_timelimit.is_unset() {
            map.serialize_entry("bind_timelimit", &self.bind_timelimit)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.ldap_type.is_unset() {
            map.serialize_entry("ldap_type", &self.ldap_type)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.retry_interval.is_unset() {
            map.serialize_entry("retry_interval", &self.retry_interval)?;
        }
        if !self.server.is_unset() {
            map.serialize_entry("server", &self.server)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.ssl.is_unset() {
            map.serialize_entry("ssl", &self.ssl)?;
        }
        if !self.timelimit.is_unset() {
            map.serialize_entry("timelimit", &self.timelimit)?;
        }
        if !self.verify_server_certificate.is_unset() {
            map.serialize_entry("verify_server_certificate", &self.verify_server_certificate)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LdapServerProfileResponseModel {
    pub fn builder() -> LdapServerProfileResponseModelBuilder {
        <LdapServerProfileResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct LdapServerProfileResponseModelBuilder {
    base: Patch<String>,
    bind_dn: Patch<String>,
    bind_password: Patch<String>,
    bind_timelimit: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    ldap_type: Patch<LdapType>,
    name: Option<String>,
    retry_interval: Patch<i64>,
    server: Patch<Vec<LdapServer>>,
    snippet: Patch<String>,
    ssl: Patch<bool>,
    timelimit: Patch<i64>,
    verify_server_certificate: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl LdapServerProfileResponseModelBuilder {
    pub fn base(mut self, value: Patch<String>) -> Self {
        self.base = value;
        self
    }
    pub fn bind_dn(mut self, value: Patch<String>) -> Self {
        self.bind_dn = value;
        self
    }
    pub fn bind_password(mut self, value: Patch<String>) -> Self {
        self.bind_password = value;
        self
    }
    pub fn bind_timelimit(mut self, value: Patch<String>) -> Self {
        self.bind_timelimit = value;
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
    pub fn ldap_type(mut self, value: Patch<LdapType>) -> Self {
        self.ldap_type = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn retry_interval(mut self, value: Patch<i64>) -> Self {
        self.retry_interval = value;
        self
    }
    pub fn server(mut self, value: Patch<Vec<LdapServer>>) -> Self {
        self.server = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn ssl(mut self, value: Patch<bool>) -> Self {
        self.ssl = value;
        self
    }
    pub fn timelimit(mut self, value: Patch<i64>) -> Self {
        self.timelimit = value;
        self
    }
    pub fn verify_server_certificate(mut self, value: Patch<bool>) -> Self {
        self.verify_server_certificate = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LdapServerProfileResponseModel> {
        Ok(LdapServerProfileResponseModel {
            base: self.base,
            bind_dn: self.bind_dn,
            bind_password: self.bind_password,
            bind_timelimit: self.bind_timelimit,
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ldap_type: self.ldap_type,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            retry_interval: self.retry_interval,
            server: self.server,
            snippet: self.snippet,
            ssl: self.ssl,
            timelimit: self.timelimit,
            verify_server_certificate: self.verify_server_certificate,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for LdapServerProfileResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LdapServerProfileResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for LdapServerProfileResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LdapServerProfileResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.identity.ldap_server_profiles.LdapServerProfileUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LdapServerProfileUpdateModel {
    #[serde(rename = "base", default)]
    pub base: Patch<String>,
    #[serde(rename = "bind_dn", default)]
    pub bind_dn: Patch<String>,
    #[serde(rename = "bind_password", default)]
    pub bind_password: Patch<String>,
    #[serde(rename = "bind_timelimit", default)]
    pub bind_timelimit: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "ldap_type", default)]
    pub ldap_type: Patch<LdapType>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "retry_interval", default)]
    pub retry_interval: Patch<i64>,
    #[serde(rename = "server", default)]
    pub server: Patch<Vec<LdapServer>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "ssl", default)]
    pub ssl: Patch<bool>,
    #[serde(rename = "timelimit", default)]
    pub timelimit: Patch<i64>,
    #[serde(rename = "verify_server_certificate", default)]
    pub verify_server_certificate: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LdapServerProfileUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "base",
            "bind_dn",
            "bind_password",
            "bind_timelimit",
            "device",
            "folder",
            "id",
            "ldap_type",
            "name",
            "retry_interval",
            "server",
            "snippet",
            "ssl",
            "timelimit",
            "verify_server_certificate",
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
        if !self.base.is_unset() {
            map.serialize_entry("base", &self.base)?;
        }
        if !self.bind_dn.is_unset() {
            map.serialize_entry("bind_dn", &self.bind_dn)?;
        }
        if !self.bind_password.is_unset() {
            map.serialize_entry("bind_password", &self.bind_password)?;
        }
        if !self.bind_timelimit.is_unset() {
            map.serialize_entry("bind_timelimit", &self.bind_timelimit)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.ldap_type.is_unset() {
            map.serialize_entry("ldap_type", &self.ldap_type)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.retry_interval.is_unset() {
            map.serialize_entry("retry_interval", &self.retry_interval)?;
        }
        if !self.server.is_unset() {
            map.serialize_entry("server", &self.server)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.ssl.is_unset() {
            map.serialize_entry("ssl", &self.ssl)?;
        }
        if !self.timelimit.is_unset() {
            map.serialize_entry("timelimit", &self.timelimit)?;
        }
        if !self.verify_server_certificate.is_unset() {
            map.serialize_entry("verify_server_certificate", &self.verify_server_certificate)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LdapServerProfileUpdateModel {
    pub fn builder() -> LdapServerProfileUpdateModelBuilder {
        <LdapServerProfileUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct LdapServerProfileUpdateModelBuilder {
    base: Patch<String>,
    bind_dn: Patch<String>,
    bind_password: Patch<String>,
    bind_timelimit: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    ldap_type: Patch<LdapType>,
    name: Option<String>,
    retry_interval: Patch<i64>,
    server: Patch<Vec<LdapServer>>,
    snippet: Patch<String>,
    ssl: Patch<bool>,
    timelimit: Patch<i64>,
    verify_server_certificate: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl LdapServerProfileUpdateModelBuilder {
    pub fn base(mut self, value: Patch<String>) -> Self {
        self.base = value;
        self
    }
    pub fn bind_dn(mut self, value: Patch<String>) -> Self {
        self.bind_dn = value;
        self
    }
    pub fn bind_password(mut self, value: Patch<String>) -> Self {
        self.bind_password = value;
        self
    }
    pub fn bind_timelimit(mut self, value: Patch<String>) -> Self {
        self.bind_timelimit = value;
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
    pub fn ldap_type(mut self, value: Patch<LdapType>) -> Self {
        self.ldap_type = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn retry_interval(mut self, value: Patch<i64>) -> Self {
        self.retry_interval = value;
        self
    }
    pub fn server(mut self, value: Patch<Vec<LdapServer>>) -> Self {
        self.server = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn ssl(mut self, value: Patch<bool>) -> Self {
        self.ssl = value;
        self
    }
    pub fn timelimit(mut self, value: Patch<i64>) -> Self {
        self.timelimit = value;
        self
    }
    pub fn verify_server_certificate(mut self, value: Patch<bool>) -> Self {
        self.verify_server_certificate = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LdapServerProfileUpdateModel> {
        Ok(LdapServerProfileUpdateModel {
            base: self.base,
            bind_dn: self.bind_dn,
            bind_password: self.bind_password,
            bind_timelimit: self.bind_timelimit,
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ldap_type: self.ldap_type,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            retry_interval: self.retry_interval,
            server: self.server,
            snippet: self.snippet,
            ssl: self.ssl,
            timelimit: self.timelimit,
            verify_server_certificate: self.verify_server_certificate,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for LdapServerProfileUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LdapServerProfileUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for LdapServerProfileUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LdapServerProfileUpdateModel([REDACTED])")
    }
}
