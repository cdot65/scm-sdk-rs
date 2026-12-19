//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.identity.tacacs_server_profiles`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.identity.tacacs_server_profiles.TacacsProtocol`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum TacacsProtocol {
    Chap,
    Pap,
    Unknown(String),
}
impl TacacsProtocol {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Chap => "CHAP",
            Self::Pap => "PAP",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for TacacsProtocol {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for TacacsProtocol {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "CHAP" => Self::Chap,
            "PAP" => Self::Pap,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for TacacsProtocol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TacacsProtocol([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.identity.tacacs_server_profiles.TacacsServer`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TacacsServer {
    #[serde(rename = "address", default)]
    pub address: Patch<String>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "port", default)]
    pub port: Patch<i64>,
    #[serde(rename = "secret", default)]
    pub secret: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TacacsServer {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["address", "name", "port", "secret"];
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
        if !self.secret.is_unset() {
            map.serialize_entry("secret", &self.secret)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TacacsServer {
    pub fn builder() -> TacacsServerBuilder {
        <TacacsServerBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct TacacsServerBuilder {
    address: Patch<String>,
    name: Patch<String>,
    port: Patch<i64>,
    secret: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl TacacsServerBuilder {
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
    pub fn secret(mut self, value: Patch<String>) -> Self {
        self.secret = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TacacsServer> {
        Ok(TacacsServer {
            address: self.address,
            name: self.name,
            port: self.port,
            secret: self.secret,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for TacacsServerBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TacacsServerBuilder([REDACTED])")
    }
}
impl fmt::Debug for TacacsServer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TacacsServer([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.identity.tacacs_server_profiles.TacacsServerProfileBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TacacsServerProfileBaseModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "protocol", default)]
    pub protocol: Patch<TacacsProtocol>,
    #[serde(rename = "server", default)]
    pub server: Patch<Vec<TacacsServer>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "timeout", default)]
    pub timeout: Patch<i64>,
    #[serde(rename = "use_single_connection", default)]
    pub use_single_connection: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TacacsServerProfileBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "device",
            "folder",
            "name",
            "protocol",
            "server",
            "snippet",
            "timeout",
            "use_single_connection",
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
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.protocol.is_unset() {
            map.serialize_entry("protocol", &self.protocol)?;
        }
        if !self.server.is_unset() {
            map.serialize_entry("server", &self.server)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.timeout.is_unset() {
            map.serialize_entry("timeout", &self.timeout)?;
        }
        if !self.use_single_connection.is_unset() {
            map.serialize_entry("use_single_connection", &self.use_single_connection)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TacacsServerProfileBaseModel {
    pub fn builder() -> TacacsServerProfileBaseModelBuilder {
        <TacacsServerProfileBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct TacacsServerProfileBaseModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    name: Option<String>,
    protocol: Patch<TacacsProtocol>,
    server: Patch<Vec<TacacsServer>>,
    snippet: Patch<String>,
    timeout: Patch<i64>,
    use_single_connection: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl TacacsServerProfileBaseModelBuilder {
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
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
    pub fn protocol(mut self, value: Patch<TacacsProtocol>) -> Self {
        self.protocol = value;
        self
    }
    pub fn server(mut self, value: Patch<Vec<TacacsServer>>) -> Self {
        self.server = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn timeout(mut self, value: Patch<i64>) -> Self {
        self.timeout = value;
        self
    }
    pub fn use_single_connection(mut self, value: Patch<bool>) -> Self {
        self.use_single_connection = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TacacsServerProfileBaseModel> {
        Ok(TacacsServerProfileBaseModel {
            device: self.device,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            protocol: self.protocol,
            server: self.server,
            snippet: self.snippet,
            timeout: self.timeout,
            use_single_connection: self.use_single_connection,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for TacacsServerProfileBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TacacsServerProfileBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for TacacsServerProfileBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TacacsServerProfileBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.identity.tacacs_server_profiles.TacacsServerProfileCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TacacsServerProfileCreateModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "protocol", default)]
    pub protocol: Patch<TacacsProtocol>,
    #[serde(rename = "server", default)]
    pub server: Patch<Vec<TacacsServer>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "timeout", default)]
    pub timeout: Patch<i64>,
    #[serde(rename = "use_single_connection", default)]
    pub use_single_connection: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TacacsServerProfileCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "device",
            "folder",
            "name",
            "protocol",
            "server",
            "snippet",
            "timeout",
            "use_single_connection",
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
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.protocol.is_unset() {
            map.serialize_entry("protocol", &self.protocol)?;
        }
        if !self.server.is_unset() {
            map.serialize_entry("server", &self.server)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.timeout.is_unset() {
            map.serialize_entry("timeout", &self.timeout)?;
        }
        if !self.use_single_connection.is_unset() {
            map.serialize_entry("use_single_connection", &self.use_single_connection)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TacacsServerProfileCreateModel {
    pub fn builder() -> TacacsServerProfileCreateModelBuilder {
        <TacacsServerProfileCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct TacacsServerProfileCreateModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    name: Option<String>,
    protocol: Patch<TacacsProtocol>,
    server: Patch<Vec<TacacsServer>>,
    snippet: Patch<String>,
    timeout: Patch<i64>,
    use_single_connection: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl TacacsServerProfileCreateModelBuilder {
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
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
    pub fn protocol(mut self, value: Patch<TacacsProtocol>) -> Self {
        self.protocol = value;
        self
    }
    pub fn server(mut self, value: Patch<Vec<TacacsServer>>) -> Self {
        self.server = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn timeout(mut self, value: Patch<i64>) -> Self {
        self.timeout = value;
        self
    }
    pub fn use_single_connection(mut self, value: Patch<bool>) -> Self {
        self.use_single_connection = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TacacsServerProfileCreateModel> {
        Ok(TacacsServerProfileCreateModel {
            device: self.device,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            protocol: self.protocol,
            server: self.server,
            snippet: self.snippet,
            timeout: self.timeout,
            use_single_connection: self.use_single_connection,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for TacacsServerProfileCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TacacsServerProfileCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for TacacsServerProfileCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TacacsServerProfileCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.identity.tacacs_server_profiles.TacacsServerProfileResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TacacsServerProfileResponseModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "protocol", default)]
    pub protocol: Patch<TacacsProtocol>,
    #[serde(rename = "server", default)]
    pub server: Patch<Vec<TacacsServer>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "timeout", default)]
    pub timeout: Patch<i64>,
    #[serde(rename = "use_single_connection", default)]
    pub use_single_connection: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TacacsServerProfileResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "device",
            "folder",
            "id",
            "name",
            "protocol",
            "server",
            "snippet",
            "timeout",
            "use_single_connection",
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
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        if !self.protocol.is_unset() {
            map.serialize_entry("protocol", &self.protocol)?;
        }
        if !self.server.is_unset() {
            map.serialize_entry("server", &self.server)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.timeout.is_unset() {
            map.serialize_entry("timeout", &self.timeout)?;
        }
        if !self.use_single_connection.is_unset() {
            map.serialize_entry("use_single_connection", &self.use_single_connection)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TacacsServerProfileResponseModel {
    pub fn builder() -> TacacsServerProfileResponseModelBuilder {
        <TacacsServerProfileResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct TacacsServerProfileResponseModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    protocol: Patch<TacacsProtocol>,
    server: Patch<Vec<TacacsServer>>,
    snippet: Patch<String>,
    timeout: Patch<i64>,
    use_single_connection: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl TacacsServerProfileResponseModelBuilder {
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
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn protocol(mut self, value: Patch<TacacsProtocol>) -> Self {
        self.protocol = value;
        self
    }
    pub fn server(mut self, value: Patch<Vec<TacacsServer>>) -> Self {
        self.server = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn timeout(mut self, value: Patch<i64>) -> Self {
        self.timeout = value;
        self
    }
    pub fn use_single_connection(mut self, value: Patch<bool>) -> Self {
        self.use_single_connection = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TacacsServerProfileResponseModel> {
        Ok(TacacsServerProfileResponseModel {
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            protocol: self.protocol,
            server: self.server,
            snippet: self.snippet,
            timeout: self.timeout,
            use_single_connection: self.use_single_connection,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for TacacsServerProfileResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TacacsServerProfileResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for TacacsServerProfileResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TacacsServerProfileResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.identity.tacacs_server_profiles.TacacsServerProfileUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TacacsServerProfileUpdateModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "protocol", default)]
    pub protocol: Patch<TacacsProtocol>,
    #[serde(rename = "server", default)]
    pub server: Patch<Vec<TacacsServer>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "timeout", default)]
    pub timeout: Patch<i64>,
    #[serde(rename = "use_single_connection", default)]
    pub use_single_connection: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TacacsServerProfileUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "device",
            "folder",
            "id",
            "name",
            "protocol",
            "server",
            "snippet",
            "timeout",
            "use_single_connection",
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
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        if !self.protocol.is_unset() {
            map.serialize_entry("protocol", &self.protocol)?;
        }
        if !self.server.is_unset() {
            map.serialize_entry("server", &self.server)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.timeout.is_unset() {
            map.serialize_entry("timeout", &self.timeout)?;
        }
        if !self.use_single_connection.is_unset() {
            map.serialize_entry("use_single_connection", &self.use_single_connection)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TacacsServerProfileUpdateModel {
    pub fn builder() -> TacacsServerProfileUpdateModelBuilder {
        <TacacsServerProfileUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct TacacsServerProfileUpdateModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    protocol: Patch<TacacsProtocol>,
    server: Patch<Vec<TacacsServer>>,
    snippet: Patch<String>,
    timeout: Patch<i64>,
    use_single_connection: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl TacacsServerProfileUpdateModelBuilder {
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
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn protocol(mut self, value: Patch<TacacsProtocol>) -> Self {
        self.protocol = value;
        self
    }
    pub fn server(mut self, value: Patch<Vec<TacacsServer>>) -> Self {
        self.server = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn timeout(mut self, value: Patch<i64>) -> Self {
        self.timeout = value;
        self
    }
    pub fn use_single_connection(mut self, value: Patch<bool>) -> Self {
        self.use_single_connection = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TacacsServerProfileUpdateModel> {
        Ok(TacacsServerProfileUpdateModel {
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            protocol: self.protocol,
            server: self.server,
            snippet: self.snippet,
            timeout: self.timeout,
            use_single_connection: self.use_single_connection,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for TacacsServerProfileUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TacacsServerProfileUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for TacacsServerProfileUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TacacsServerProfileUpdateModel([REDACTED])")
    }
}
