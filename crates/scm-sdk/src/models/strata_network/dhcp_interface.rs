//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.network.dhcp_interface`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.network.dhcp_interface.DhcpServerMode`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DhcpServerMode {
    Auto,
    Enabled,
    Disabled,
    Unknown(String),
}
impl DhcpServerMode {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Auto => "auto",
            Self::Enabled => "enabled",
            Self::Disabled => "disabled",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for DhcpServerMode {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DhcpServerMode {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "auto" => Self::Auto,
            "enabled" => Self::Enabled,
            "disabled" => Self::Disabled,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DhcpServerMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DhcpServerMode([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.dhcp_interface.DhcpDualServer`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DhcpDualServer {
    #[serde(rename = "primary", default)]
    pub primary: Patch<String>,
    #[serde(rename = "secondary", default)]
    pub secondary: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DhcpDualServer {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["primary", "secondary"];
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
impl DhcpDualServer {
    pub fn builder() -> DhcpDualServerBuilder {
        <DhcpDualServerBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DhcpDualServerBuilder {
    primary: Patch<String>,
    secondary: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl DhcpDualServerBuilder {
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
    pub fn build(self) -> crate::Result<DhcpDualServer> {
        Ok(DhcpDualServer {
            primary: self.primary,
            secondary: self.secondary,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DhcpDualServerBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DhcpDualServerBuilder([REDACTED])")
    }
}
impl fmt::Debug for DhcpDualServer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DhcpDualServer([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.dhcp_interface.DhcpInheritance`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DhcpInheritance {
    #[serde(rename = "source", default)]
    pub source: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DhcpInheritance {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["source"];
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
        if !self.source.is_unset() {
            map.serialize_entry("source", &self.source)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DhcpInheritance {
    pub fn builder() -> DhcpInheritanceBuilder {
        <DhcpInheritanceBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DhcpInheritanceBuilder {
    source: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl DhcpInheritanceBuilder {
    pub fn source(mut self, value: Patch<String>) -> Self {
        self.source = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DhcpInheritance> {
        Ok(DhcpInheritance {
            source: self.source,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DhcpInheritanceBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DhcpInheritanceBuilder([REDACTED])")
    }
}
impl fmt::Debug for DhcpInheritance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DhcpInheritance([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.dhcp_interface.DhcpInterfaceBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DhcpInterfaceBaseModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "relay", default)]
    pub relay: Patch<DhcpRelay>,
    #[serde(rename = "server", default)]
    pub server: Patch<DhcpServer>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DhcpInterfaceBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["device", "folder", "name", "relay", "server", "snippet"];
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
        if !self.relay.is_unset() {
            map.serialize_entry("relay", &self.relay)?;
        }
        if !self.server.is_unset() {
            map.serialize_entry("server", &self.server)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DhcpInterfaceBaseModel {
    pub fn builder() -> DhcpInterfaceBaseModelBuilder {
        <DhcpInterfaceBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DhcpInterfaceBaseModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    name: Option<String>,
    relay: Patch<DhcpRelay>,
    server: Patch<DhcpServer>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl DhcpInterfaceBaseModelBuilder {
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
    pub fn relay(mut self, value: Patch<DhcpRelay>) -> Self {
        self.relay = value;
        self
    }
    pub fn server(mut self, value: Patch<DhcpServer>) -> Self {
        self.server = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DhcpInterfaceBaseModel> {
        Ok(DhcpInterfaceBaseModel {
            device: self.device,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            relay: self.relay,
            server: self.server,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DhcpInterfaceBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DhcpInterfaceBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DhcpInterfaceBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DhcpInterfaceBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.dhcp_interface.DhcpInterfaceCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DhcpInterfaceCreateModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "relay", default)]
    pub relay: Patch<DhcpRelay>,
    #[serde(rename = "server", default)]
    pub server: Patch<DhcpServer>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DhcpInterfaceCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["device", "folder", "name", "relay", "server", "snippet"];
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
        if !self.relay.is_unset() {
            map.serialize_entry("relay", &self.relay)?;
        }
        if !self.server.is_unset() {
            map.serialize_entry("server", &self.server)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DhcpInterfaceCreateModel {
    pub fn builder() -> DhcpInterfaceCreateModelBuilder {
        <DhcpInterfaceCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DhcpInterfaceCreateModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    name: Option<String>,
    relay: Patch<DhcpRelay>,
    server: Patch<DhcpServer>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl DhcpInterfaceCreateModelBuilder {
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
    pub fn relay(mut self, value: Patch<DhcpRelay>) -> Self {
        self.relay = value;
        self
    }
    pub fn server(mut self, value: Patch<DhcpServer>) -> Self {
        self.server = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DhcpInterfaceCreateModel> {
        Ok(DhcpInterfaceCreateModel {
            device: self.device,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            relay: self.relay,
            server: self.server,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DhcpInterfaceCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DhcpInterfaceCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DhcpInterfaceCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DhcpInterfaceCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.dhcp_interface.DhcpInterfaceResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DhcpInterfaceResponseModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "relay", default)]
    pub relay: Patch<DhcpRelay>,
    #[serde(rename = "server", default)]
    pub server: Patch<DhcpServer>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DhcpInterfaceResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "device", "folder", "id", "name", "relay", "server", "snippet",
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
        if !self.relay.is_unset() {
            map.serialize_entry("relay", &self.relay)?;
        }
        if !self.server.is_unset() {
            map.serialize_entry("server", &self.server)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DhcpInterfaceResponseModel {
    pub fn builder() -> DhcpInterfaceResponseModelBuilder {
        <DhcpInterfaceResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DhcpInterfaceResponseModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    relay: Patch<DhcpRelay>,
    server: Patch<DhcpServer>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl DhcpInterfaceResponseModelBuilder {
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
    pub fn relay(mut self, value: Patch<DhcpRelay>) -> Self {
        self.relay = value;
        self
    }
    pub fn server(mut self, value: Patch<DhcpServer>) -> Self {
        self.server = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DhcpInterfaceResponseModel> {
        Ok(DhcpInterfaceResponseModel {
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            relay: self.relay,
            server: self.server,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DhcpInterfaceResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DhcpInterfaceResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DhcpInterfaceResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DhcpInterfaceResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.dhcp_interface.DhcpInterfaceUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DhcpInterfaceUpdateModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "relay", default)]
    pub relay: Patch<DhcpRelay>,
    #[serde(rename = "server", default)]
    pub server: Patch<DhcpServer>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DhcpInterfaceUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "device", "folder", "id", "name", "relay", "server", "snippet",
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
        if !self.relay.is_unset() {
            map.serialize_entry("relay", &self.relay)?;
        }
        if !self.server.is_unset() {
            map.serialize_entry("server", &self.server)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DhcpInterfaceUpdateModel {
    pub fn builder() -> DhcpInterfaceUpdateModelBuilder {
        <DhcpInterfaceUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DhcpInterfaceUpdateModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    relay: Patch<DhcpRelay>,
    server: Patch<DhcpServer>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl DhcpInterfaceUpdateModelBuilder {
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
    pub fn relay(mut self, value: Patch<DhcpRelay>) -> Self {
        self.relay = value;
        self
    }
    pub fn server(mut self, value: Patch<DhcpServer>) -> Self {
        self.server = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DhcpInterfaceUpdateModel> {
        Ok(DhcpInterfaceUpdateModel {
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            relay: self.relay,
            server: self.server,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DhcpInterfaceUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DhcpInterfaceUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DhcpInterfaceUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DhcpInterfaceUpdateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.dhcp_interface.DhcpLease`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DhcpLease {
    #[serde(rename = "timeout", default)]
    pub timeout: Patch<i64>,
    #[serde(rename = "unlimited", default)]
    pub unlimited: Patch<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DhcpLease {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["timeout", "unlimited"];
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
        if !self.timeout.is_unset() {
            map.serialize_entry("timeout", &self.timeout)?;
        }
        if !self.unlimited.is_unset() {
            map.serialize_entry("unlimited", &self.unlimited)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DhcpLease {
    pub fn builder() -> DhcpLeaseBuilder {
        <DhcpLeaseBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DhcpLeaseBuilder {
    timeout: Patch<i64>,
    unlimited: Patch<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl DhcpLeaseBuilder {
    pub fn timeout(mut self, value: Patch<i64>) -> Self {
        self.timeout = value;
        self
    }
    pub fn unlimited(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.unlimited = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DhcpLease> {
        Ok(DhcpLease {
            timeout: self.timeout,
            unlimited: self.unlimited,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DhcpLeaseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DhcpLeaseBuilder([REDACTED])")
    }
}
impl fmt::Debug for DhcpLease {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DhcpLease([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.dhcp_interface.DhcpRelay`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DhcpRelay {
    #[serde(rename = "ip")]
    pub ip: DhcpRelayIp,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DhcpRelay {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ip"];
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
        map.serialize_entry("ip", &self.ip)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DhcpRelay {
    pub fn builder() -> DhcpRelayBuilder {
        <DhcpRelayBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DhcpRelayBuilder {
    ip: Option<DhcpRelayIp>,
    extensions: Extensions<JsonValue>,
}
impl DhcpRelayBuilder {
    pub fn ip(mut self, value: DhcpRelayIp) -> Self {
        self.ip = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DhcpRelay> {
        Ok(DhcpRelay {
            ip: self
                .ip
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DhcpRelayBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DhcpRelayBuilder([REDACTED])")
    }
}
impl fmt::Debug for DhcpRelay {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DhcpRelay([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.dhcp_interface.DhcpRelayIp`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DhcpRelayIp {
    #[serde(rename = "enabled", default)]
    pub enabled: Optional<bool>,
    #[serde(rename = "server")]
    pub server: Vec<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DhcpRelayIp {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["enabled", "server"];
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
        if !self.enabled.is_unset() {
            map.serialize_entry("enabled", &self.enabled)?;
        }
        map.serialize_entry("server", &self.server)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DhcpRelayIp {
    pub fn builder() -> DhcpRelayIpBuilder {
        <DhcpRelayIpBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DhcpRelayIpBuilder {
    enabled: Optional<bool>,
    server: Option<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl DhcpRelayIpBuilder {
    pub fn enabled(mut self, value: Optional<bool>) -> Self {
        self.enabled = value;
        self
    }
    pub fn server(mut self, value: Vec<String>) -> Self {
        self.server = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DhcpRelayIp> {
        Ok(DhcpRelayIp {
            enabled: self.enabled,
            server: self
                .server
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DhcpRelayIpBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DhcpRelayIpBuilder([REDACTED])")
    }
}
impl fmt::Debug for DhcpRelayIp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DhcpRelayIp([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.dhcp_interface.DhcpReserved`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DhcpReserved {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "mac")]
    pub mac: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DhcpReserved {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["description", "mac", "name"];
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
        map.serialize_entry("mac", &self.mac)?;
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DhcpReserved {
    pub fn builder() -> DhcpReservedBuilder {
        <DhcpReservedBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DhcpReservedBuilder {
    description: Patch<String>,
    mac: Option<String>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl DhcpReservedBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn mac(mut self, value: String) -> Self {
        self.mac = Some(value);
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
    pub fn build(self) -> crate::Result<DhcpReserved> {
        Ok(DhcpReserved {
            description: self.description,
            mac: self
                .mac
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DhcpReservedBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DhcpReservedBuilder([REDACTED])")
    }
}
impl fmt::Debug for DhcpReserved {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DhcpReserved([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.dhcp_interface.DhcpServer`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DhcpServer {
    #[serde(rename = "ip_pool", default)]
    pub ip_pool: Patch<Vec<String>>,
    #[serde(rename = "mode", default)]
    pub mode: Patch<DhcpServerMode>,
    #[serde(rename = "option", default)]
    pub option: Patch<DhcpServerOption>,
    #[serde(rename = "probe_ip", default)]
    pub probe_ip: Patch<bool>,
    #[serde(rename = "reserved", default)]
    pub reserved: Patch<Vec<DhcpReserved>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DhcpServer {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ip_pool", "mode", "option", "probe_ip", "reserved"];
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
        if !self.mode.is_unset() {
            map.serialize_entry("mode", &self.mode)?;
        }
        if !self.option.is_unset() {
            map.serialize_entry("option", &self.option)?;
        }
        if !self.probe_ip.is_unset() {
            map.serialize_entry("probe_ip", &self.probe_ip)?;
        }
        if !self.reserved.is_unset() {
            map.serialize_entry("reserved", &self.reserved)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DhcpServer {
    pub fn builder() -> DhcpServerBuilder {
        <DhcpServerBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DhcpServerBuilder {
    ip_pool: Patch<Vec<String>>,
    mode: Patch<DhcpServerMode>,
    option: Patch<DhcpServerOption>,
    probe_ip: Patch<bool>,
    reserved: Patch<Vec<DhcpReserved>>,
    extensions: Extensions<JsonValue>,
}
impl DhcpServerBuilder {
    pub fn ip_pool(mut self, value: Patch<Vec<String>>) -> Self {
        self.ip_pool = value;
        self
    }
    pub fn mode(mut self, value: Patch<DhcpServerMode>) -> Self {
        self.mode = value;
        self
    }
    pub fn option(mut self, value: Patch<DhcpServerOption>) -> Self {
        self.option = value;
        self
    }
    pub fn probe_ip(mut self, value: Patch<bool>) -> Self {
        self.probe_ip = value;
        self
    }
    pub fn reserved(mut self, value: Patch<Vec<DhcpReserved>>) -> Self {
        self.reserved = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DhcpServer> {
        Ok(DhcpServer {
            ip_pool: self.ip_pool,
            mode: self.mode,
            option: self.option,
            probe_ip: self.probe_ip,
            reserved: self.reserved,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DhcpServerBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DhcpServerBuilder([REDACTED])")
    }
}
impl fmt::Debug for DhcpServer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DhcpServer([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.dhcp_interface.DhcpServerOption`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DhcpServerOption {
    #[serde(rename = "dns", default)]
    pub dns: Patch<DhcpDualServer>,
    #[serde(rename = "dns_suffix", default)]
    pub dns_suffix: Patch<String>,
    #[serde(rename = "gateway", default)]
    pub gateway: Patch<String>,
    #[serde(rename = "inheritance", default)]
    pub inheritance: Patch<DhcpInheritance>,
    #[serde(rename = "lease", default)]
    pub lease: Patch<DhcpLease>,
    #[serde(rename = "nis", default)]
    pub nis: Patch<DhcpDualServer>,
    #[serde(rename = "ntp", default)]
    pub ntp: Patch<DhcpDualServer>,
    #[serde(rename = "pop3_server", default)]
    pub pop3_server: Patch<String>,
    #[serde(rename = "smtp_server", default)]
    pub smtp_server: Patch<String>,
    #[serde(rename = "subnet_mask", default)]
    pub subnet_mask: Patch<String>,
    #[serde(rename = "wins", default)]
    pub wins: Patch<DhcpDualServer>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DhcpServerOption {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "dns",
            "dns_suffix",
            "gateway",
            "inheritance",
            "lease",
            "nis",
            "ntp",
            "pop3_server",
            "smtp_server",
            "subnet_mask",
            "wins",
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
        if !self.dns.is_unset() {
            map.serialize_entry("dns", &self.dns)?;
        }
        if !self.dns_suffix.is_unset() {
            map.serialize_entry("dns_suffix", &self.dns_suffix)?;
        }
        if !self.gateway.is_unset() {
            map.serialize_entry("gateway", &self.gateway)?;
        }
        if !self.inheritance.is_unset() {
            map.serialize_entry("inheritance", &self.inheritance)?;
        }
        if !self.lease.is_unset() {
            map.serialize_entry("lease", &self.lease)?;
        }
        if !self.nis.is_unset() {
            map.serialize_entry("nis", &self.nis)?;
        }
        if !self.ntp.is_unset() {
            map.serialize_entry("ntp", &self.ntp)?;
        }
        if !self.pop3_server.is_unset() {
            map.serialize_entry("pop3_server", &self.pop3_server)?;
        }
        if !self.smtp_server.is_unset() {
            map.serialize_entry("smtp_server", &self.smtp_server)?;
        }
        if !self.subnet_mask.is_unset() {
            map.serialize_entry("subnet_mask", &self.subnet_mask)?;
        }
        if !self.wins.is_unset() {
            map.serialize_entry("wins", &self.wins)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DhcpServerOption {
    pub fn builder() -> DhcpServerOptionBuilder {
        <DhcpServerOptionBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DhcpServerOptionBuilder {
    dns: Patch<DhcpDualServer>,
    dns_suffix: Patch<String>,
    gateway: Patch<String>,
    inheritance: Patch<DhcpInheritance>,
    lease: Patch<DhcpLease>,
    nis: Patch<DhcpDualServer>,
    ntp: Patch<DhcpDualServer>,
    pop3_server: Patch<String>,
    smtp_server: Patch<String>,
    subnet_mask: Patch<String>,
    wins: Patch<DhcpDualServer>,
    extensions: Extensions<JsonValue>,
}
impl DhcpServerOptionBuilder {
    pub fn dns(mut self, value: Patch<DhcpDualServer>) -> Self {
        self.dns = value;
        self
    }
    pub fn dns_suffix(mut self, value: Patch<String>) -> Self {
        self.dns_suffix = value;
        self
    }
    pub fn gateway(mut self, value: Patch<String>) -> Self {
        self.gateway = value;
        self
    }
    pub fn inheritance(mut self, value: Patch<DhcpInheritance>) -> Self {
        self.inheritance = value;
        self
    }
    pub fn lease(mut self, value: Patch<DhcpLease>) -> Self {
        self.lease = value;
        self
    }
    pub fn nis(mut self, value: Patch<DhcpDualServer>) -> Self {
        self.nis = value;
        self
    }
    pub fn ntp(mut self, value: Patch<DhcpDualServer>) -> Self {
        self.ntp = value;
        self
    }
    pub fn pop3_server(mut self, value: Patch<String>) -> Self {
        self.pop3_server = value;
        self
    }
    pub fn smtp_server(mut self, value: Patch<String>) -> Self {
        self.smtp_server = value;
        self
    }
    pub fn subnet_mask(mut self, value: Patch<String>) -> Self {
        self.subnet_mask = value;
        self
    }
    pub fn wins(mut self, value: Patch<DhcpDualServer>) -> Self {
        self.wins = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DhcpServerOption> {
        Ok(DhcpServerOption {
            dns: self.dns,
            dns_suffix: self.dns_suffix,
            gateway: self.gateway,
            inheritance: self.inheritance,
            lease: self.lease,
            nis: self.nis,
            ntp: self.ntp,
            pop3_server: self.pop3_server,
            smtp_server: self.smtp_server,
            subnet_mask: self.subnet_mask,
            wins: self.wins,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DhcpServerOptionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DhcpServerOptionBuilder([REDACTED])")
    }
}
impl fmt::Debug for DhcpServerOption {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DhcpServerOption([REDACTED])")
    }
}
