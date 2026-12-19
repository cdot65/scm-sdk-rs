//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.security.decryption_profiles`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.security.decryption_profiles.SSLVersion`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SSLVersion {
    Sslv3,
    Tls10,
    Tls11,
    Tls12,
    Tls13,
    Max,
    Unknown(String),
}
impl SSLVersion {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Sslv3 => "sslv3",
            Self::Tls10 => "tls1-0",
            Self::Tls11 => "tls1-1",
            Self::Tls12 => "tls1-2",
            Self::Tls13 => "tls1-3",
            Self::Max => "max",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for SSLVersion {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for SSLVersion {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "sslv3" => Self::Sslv3,
            "tls1-0" => Self::Tls10,
            "tls1-1" => Self::Tls11,
            "tls1-2" => Self::Tls12,
            "tls1-3" => Self::Tls13,
            "max" => Self::Max,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for SSLVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SSLVersion([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.decryption_profiles.DecryptionProfileBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DecryptionProfileBaseModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "ssl_forward_proxy", default)]
    pub ssl_forward_proxy: Patch<SSLForwardProxy>,
    #[serde(rename = "ssl_inbound_proxy", default)]
    pub ssl_inbound_proxy: Patch<SSLInboundProxy>,
    #[serde(rename = "ssl_no_proxy", default)]
    pub ssl_no_proxy: Patch<SSLNoProxy>,
    #[serde(rename = "ssl_protocol_settings", default)]
    pub ssl_protocol_settings: Patch<SSLProtocolSettings>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DecryptionProfileBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "device",
            "folder",
            "name",
            "snippet",
            "ssl_forward_proxy",
            "ssl_inbound_proxy",
            "ssl_no_proxy",
            "ssl_protocol_settings",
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
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.ssl_forward_proxy.is_unset() {
            map.serialize_entry("ssl_forward_proxy", &self.ssl_forward_proxy)?;
        }
        if !self.ssl_inbound_proxy.is_unset() {
            map.serialize_entry("ssl_inbound_proxy", &self.ssl_inbound_proxy)?;
        }
        if !self.ssl_no_proxy.is_unset() {
            map.serialize_entry("ssl_no_proxy", &self.ssl_no_proxy)?;
        }
        if !self.ssl_protocol_settings.is_unset() {
            map.serialize_entry("ssl_protocol_settings", &self.ssl_protocol_settings)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DecryptionProfileBaseModel {
    pub fn builder() -> DecryptionProfileBaseModelBuilder {
        <DecryptionProfileBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DecryptionProfileBaseModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    name: Option<String>,
    snippet: Patch<String>,
    ssl_forward_proxy: Patch<SSLForwardProxy>,
    ssl_inbound_proxy: Patch<SSLInboundProxy>,
    ssl_no_proxy: Patch<SSLNoProxy>,
    ssl_protocol_settings: Patch<SSLProtocolSettings>,
    extensions: Extensions<JsonValue>,
}
impl DecryptionProfileBaseModelBuilder {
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
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn ssl_forward_proxy(mut self, value: Patch<SSLForwardProxy>) -> Self {
        self.ssl_forward_proxy = value;
        self
    }
    pub fn ssl_inbound_proxy(mut self, value: Patch<SSLInboundProxy>) -> Self {
        self.ssl_inbound_proxy = value;
        self
    }
    pub fn ssl_no_proxy(mut self, value: Patch<SSLNoProxy>) -> Self {
        self.ssl_no_proxy = value;
        self
    }
    pub fn ssl_protocol_settings(mut self, value: Patch<SSLProtocolSettings>) -> Self {
        self.ssl_protocol_settings = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DecryptionProfileBaseModel> {
        Ok(DecryptionProfileBaseModel {
            device: self.device,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            ssl_forward_proxy: self.ssl_forward_proxy,
            ssl_inbound_proxy: self.ssl_inbound_proxy,
            ssl_no_proxy: self.ssl_no_proxy,
            ssl_protocol_settings: self.ssl_protocol_settings,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DecryptionProfileBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecryptionProfileBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DecryptionProfileBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecryptionProfileBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.decryption_profiles.DecryptionProfileCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DecryptionProfileCreateModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "ssl_forward_proxy", default)]
    pub ssl_forward_proxy: Patch<SSLForwardProxy>,
    #[serde(rename = "ssl_inbound_proxy", default)]
    pub ssl_inbound_proxy: Patch<SSLInboundProxy>,
    #[serde(rename = "ssl_no_proxy", default)]
    pub ssl_no_proxy: Patch<SSLNoProxy>,
    #[serde(rename = "ssl_protocol_settings", default)]
    pub ssl_protocol_settings: Patch<SSLProtocolSettings>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DecryptionProfileCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "device",
            "folder",
            "name",
            "snippet",
            "ssl_forward_proxy",
            "ssl_inbound_proxy",
            "ssl_no_proxy",
            "ssl_protocol_settings",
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
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.ssl_forward_proxy.is_unset() {
            map.serialize_entry("ssl_forward_proxy", &self.ssl_forward_proxy)?;
        }
        if !self.ssl_inbound_proxy.is_unset() {
            map.serialize_entry("ssl_inbound_proxy", &self.ssl_inbound_proxy)?;
        }
        if !self.ssl_no_proxy.is_unset() {
            map.serialize_entry("ssl_no_proxy", &self.ssl_no_proxy)?;
        }
        if !self.ssl_protocol_settings.is_unset() {
            map.serialize_entry("ssl_protocol_settings", &self.ssl_protocol_settings)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DecryptionProfileCreateModel {
    pub fn builder() -> DecryptionProfileCreateModelBuilder {
        <DecryptionProfileCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DecryptionProfileCreateModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    name: Option<String>,
    snippet: Patch<String>,
    ssl_forward_proxy: Patch<SSLForwardProxy>,
    ssl_inbound_proxy: Patch<SSLInboundProxy>,
    ssl_no_proxy: Patch<SSLNoProxy>,
    ssl_protocol_settings: Patch<SSLProtocolSettings>,
    extensions: Extensions<JsonValue>,
}
impl DecryptionProfileCreateModelBuilder {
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
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn ssl_forward_proxy(mut self, value: Patch<SSLForwardProxy>) -> Self {
        self.ssl_forward_proxy = value;
        self
    }
    pub fn ssl_inbound_proxy(mut self, value: Patch<SSLInboundProxy>) -> Self {
        self.ssl_inbound_proxy = value;
        self
    }
    pub fn ssl_no_proxy(mut self, value: Patch<SSLNoProxy>) -> Self {
        self.ssl_no_proxy = value;
        self
    }
    pub fn ssl_protocol_settings(mut self, value: Patch<SSLProtocolSettings>) -> Self {
        self.ssl_protocol_settings = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DecryptionProfileCreateModel> {
        Ok(DecryptionProfileCreateModel {
            device: self.device,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            ssl_forward_proxy: self.ssl_forward_proxy,
            ssl_inbound_proxy: self.ssl_inbound_proxy,
            ssl_no_proxy: self.ssl_no_proxy,
            ssl_protocol_settings: self.ssl_protocol_settings,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DecryptionProfileCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecryptionProfileCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DecryptionProfileCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecryptionProfileCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.decryption_profiles.DecryptionProfileResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DecryptionProfileResponseModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "ssl_forward_proxy", default)]
    pub ssl_forward_proxy: Patch<SSLForwardProxy>,
    #[serde(rename = "ssl_inbound_proxy", default)]
    pub ssl_inbound_proxy: Patch<SSLInboundProxy>,
    #[serde(rename = "ssl_no_proxy", default)]
    pub ssl_no_proxy: Patch<SSLNoProxy>,
    #[serde(rename = "ssl_protocol_settings", default)]
    pub ssl_protocol_settings: Patch<SSLProtocolSettings>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DecryptionProfileResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "device",
            "folder",
            "id",
            "name",
            "snippet",
            "ssl_forward_proxy",
            "ssl_inbound_proxy",
            "ssl_no_proxy",
            "ssl_protocol_settings",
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
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.ssl_forward_proxy.is_unset() {
            map.serialize_entry("ssl_forward_proxy", &self.ssl_forward_proxy)?;
        }
        if !self.ssl_inbound_proxy.is_unset() {
            map.serialize_entry("ssl_inbound_proxy", &self.ssl_inbound_proxy)?;
        }
        if !self.ssl_no_proxy.is_unset() {
            map.serialize_entry("ssl_no_proxy", &self.ssl_no_proxy)?;
        }
        if !self.ssl_protocol_settings.is_unset() {
            map.serialize_entry("ssl_protocol_settings", &self.ssl_protocol_settings)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DecryptionProfileResponseModel {
    pub fn builder() -> DecryptionProfileResponseModelBuilder {
        <DecryptionProfileResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DecryptionProfileResponseModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    snippet: Patch<String>,
    ssl_forward_proxy: Patch<SSLForwardProxy>,
    ssl_inbound_proxy: Patch<SSLInboundProxy>,
    ssl_no_proxy: Patch<SSLNoProxy>,
    ssl_protocol_settings: Patch<SSLProtocolSettings>,
    extensions: Extensions<JsonValue>,
}
impl DecryptionProfileResponseModelBuilder {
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
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn ssl_forward_proxy(mut self, value: Patch<SSLForwardProxy>) -> Self {
        self.ssl_forward_proxy = value;
        self
    }
    pub fn ssl_inbound_proxy(mut self, value: Patch<SSLInboundProxy>) -> Self {
        self.ssl_inbound_proxy = value;
        self
    }
    pub fn ssl_no_proxy(mut self, value: Patch<SSLNoProxy>) -> Self {
        self.ssl_no_proxy = value;
        self
    }
    pub fn ssl_protocol_settings(mut self, value: Patch<SSLProtocolSettings>) -> Self {
        self.ssl_protocol_settings = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DecryptionProfileResponseModel> {
        Ok(DecryptionProfileResponseModel {
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            ssl_forward_proxy: self.ssl_forward_proxy,
            ssl_inbound_proxy: self.ssl_inbound_proxy,
            ssl_no_proxy: self.ssl_no_proxy,
            ssl_protocol_settings: self.ssl_protocol_settings,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DecryptionProfileResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecryptionProfileResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DecryptionProfileResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecryptionProfileResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.decryption_profiles.DecryptionProfileUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DecryptionProfileUpdateModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "ssl_forward_proxy", default)]
    pub ssl_forward_proxy: Patch<SSLForwardProxy>,
    #[serde(rename = "ssl_inbound_proxy", default)]
    pub ssl_inbound_proxy: Patch<SSLInboundProxy>,
    #[serde(rename = "ssl_no_proxy", default)]
    pub ssl_no_proxy: Patch<SSLNoProxy>,
    #[serde(rename = "ssl_protocol_settings", default)]
    pub ssl_protocol_settings: Patch<SSLProtocolSettings>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DecryptionProfileUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "device",
            "folder",
            "id",
            "name",
            "snippet",
            "ssl_forward_proxy",
            "ssl_inbound_proxy",
            "ssl_no_proxy",
            "ssl_protocol_settings",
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
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.ssl_forward_proxy.is_unset() {
            map.serialize_entry("ssl_forward_proxy", &self.ssl_forward_proxy)?;
        }
        if !self.ssl_inbound_proxy.is_unset() {
            map.serialize_entry("ssl_inbound_proxy", &self.ssl_inbound_proxy)?;
        }
        if !self.ssl_no_proxy.is_unset() {
            map.serialize_entry("ssl_no_proxy", &self.ssl_no_proxy)?;
        }
        if !self.ssl_protocol_settings.is_unset() {
            map.serialize_entry("ssl_protocol_settings", &self.ssl_protocol_settings)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DecryptionProfileUpdateModel {
    pub fn builder() -> DecryptionProfileUpdateModelBuilder {
        <DecryptionProfileUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DecryptionProfileUpdateModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    snippet: Patch<String>,
    ssl_forward_proxy: Patch<SSLForwardProxy>,
    ssl_inbound_proxy: Patch<SSLInboundProxy>,
    ssl_no_proxy: Patch<SSLNoProxy>,
    ssl_protocol_settings: Patch<SSLProtocolSettings>,
    extensions: Extensions<JsonValue>,
}
impl DecryptionProfileUpdateModelBuilder {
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
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn ssl_forward_proxy(mut self, value: Patch<SSLForwardProxy>) -> Self {
        self.ssl_forward_proxy = value;
        self
    }
    pub fn ssl_inbound_proxy(mut self, value: Patch<SSLInboundProxy>) -> Self {
        self.ssl_inbound_proxy = value;
        self
    }
    pub fn ssl_no_proxy(mut self, value: Patch<SSLNoProxy>) -> Self {
        self.ssl_no_proxy = value;
        self
    }
    pub fn ssl_protocol_settings(mut self, value: Patch<SSLProtocolSettings>) -> Self {
        self.ssl_protocol_settings = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DecryptionProfileUpdateModel> {
        Ok(DecryptionProfileUpdateModel {
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            ssl_forward_proxy: self.ssl_forward_proxy,
            ssl_inbound_proxy: self.ssl_inbound_proxy,
            ssl_no_proxy: self.ssl_no_proxy,
            ssl_protocol_settings: self.ssl_protocol_settings,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DecryptionProfileUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecryptionProfileUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for DecryptionProfileUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DecryptionProfileUpdateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.decryption_profiles.SSLForwardProxy`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SSLForwardProxy {
    #[serde(rename = "auto_include_altname", default)]
    pub auto_include_altname: Optional<bool>,
    #[serde(rename = "block_client_cert", default)]
    pub block_client_cert: Optional<bool>,
    #[serde(rename = "block_expired_certificate", default)]
    pub block_expired_certificate: Optional<bool>,
    #[serde(rename = "block_timeout_cert", default)]
    pub block_timeout_cert: Optional<bool>,
    #[serde(rename = "block_tls13_downgrade_no_resource", default)]
    pub block_tls13_downgrade_no_resource: Optional<bool>,
    #[serde(rename = "block_unknown_cert", default)]
    pub block_unknown_cert: Optional<bool>,
    #[serde(rename = "block_unsupported_cipher", default)]
    pub block_unsupported_cipher: Optional<bool>,
    #[serde(rename = "block_unsupported_version", default)]
    pub block_unsupported_version: Optional<bool>,
    #[serde(rename = "block_untrusted_issuer", default)]
    pub block_untrusted_issuer: Optional<bool>,
    #[serde(rename = "restrict_cert_exts", default)]
    pub restrict_cert_exts: Optional<bool>,
    #[serde(rename = "strip_alpn", default)]
    pub strip_alpn: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SSLForwardProxy {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "auto_include_altname",
            "block_client_cert",
            "block_expired_certificate",
            "block_timeout_cert",
            "block_tls13_downgrade_no_resource",
            "block_unknown_cert",
            "block_unsupported_cipher",
            "block_unsupported_version",
            "block_untrusted_issuer",
            "restrict_cert_exts",
            "strip_alpn",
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
        if !self.auto_include_altname.is_unset() {
            map.serialize_entry("auto_include_altname", &self.auto_include_altname)?;
        }
        if !self.block_client_cert.is_unset() {
            map.serialize_entry("block_client_cert", &self.block_client_cert)?;
        }
        if !self.block_expired_certificate.is_unset() {
            map.serialize_entry("block_expired_certificate", &self.block_expired_certificate)?;
        }
        if !self.block_timeout_cert.is_unset() {
            map.serialize_entry("block_timeout_cert", &self.block_timeout_cert)?;
        }
        if !self.block_tls13_downgrade_no_resource.is_unset() {
            map.serialize_entry(
                "block_tls13_downgrade_no_resource",
                &self.block_tls13_downgrade_no_resource,
            )?;
        }
        if !self.block_unknown_cert.is_unset() {
            map.serialize_entry("block_unknown_cert", &self.block_unknown_cert)?;
        }
        if !self.block_unsupported_cipher.is_unset() {
            map.serialize_entry("block_unsupported_cipher", &self.block_unsupported_cipher)?;
        }
        if !self.block_unsupported_version.is_unset() {
            map.serialize_entry("block_unsupported_version", &self.block_unsupported_version)?;
        }
        if !self.block_untrusted_issuer.is_unset() {
            map.serialize_entry("block_untrusted_issuer", &self.block_untrusted_issuer)?;
        }
        if !self.restrict_cert_exts.is_unset() {
            map.serialize_entry("restrict_cert_exts", &self.restrict_cert_exts)?;
        }
        if !self.strip_alpn.is_unset() {
            map.serialize_entry("strip_alpn", &self.strip_alpn)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SSLForwardProxy {
    pub fn builder() -> SSLForwardProxyBuilder {
        <SSLForwardProxyBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SSLForwardProxyBuilder {
    auto_include_altname: Optional<bool>,
    block_client_cert: Optional<bool>,
    block_expired_certificate: Optional<bool>,
    block_timeout_cert: Optional<bool>,
    block_tls13_downgrade_no_resource: Optional<bool>,
    block_unknown_cert: Optional<bool>,
    block_unsupported_cipher: Optional<bool>,
    block_unsupported_version: Optional<bool>,
    block_untrusted_issuer: Optional<bool>,
    restrict_cert_exts: Optional<bool>,
    strip_alpn: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl SSLForwardProxyBuilder {
    pub fn auto_include_altname(mut self, value: Optional<bool>) -> Self {
        self.auto_include_altname = value;
        self
    }
    pub fn block_client_cert(mut self, value: Optional<bool>) -> Self {
        self.block_client_cert = value;
        self
    }
    pub fn block_expired_certificate(mut self, value: Optional<bool>) -> Self {
        self.block_expired_certificate = value;
        self
    }
    pub fn block_timeout_cert(mut self, value: Optional<bool>) -> Self {
        self.block_timeout_cert = value;
        self
    }
    pub fn block_tls13_downgrade_no_resource(mut self, value: Optional<bool>) -> Self {
        self.block_tls13_downgrade_no_resource = value;
        self
    }
    pub fn block_unknown_cert(mut self, value: Optional<bool>) -> Self {
        self.block_unknown_cert = value;
        self
    }
    pub fn block_unsupported_cipher(mut self, value: Optional<bool>) -> Self {
        self.block_unsupported_cipher = value;
        self
    }
    pub fn block_unsupported_version(mut self, value: Optional<bool>) -> Self {
        self.block_unsupported_version = value;
        self
    }
    pub fn block_untrusted_issuer(mut self, value: Optional<bool>) -> Self {
        self.block_untrusted_issuer = value;
        self
    }
    pub fn restrict_cert_exts(mut self, value: Optional<bool>) -> Self {
        self.restrict_cert_exts = value;
        self
    }
    pub fn strip_alpn(mut self, value: Optional<bool>) -> Self {
        self.strip_alpn = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SSLForwardProxy> {
        Ok(SSLForwardProxy {
            auto_include_altname: self.auto_include_altname,
            block_client_cert: self.block_client_cert,
            block_expired_certificate: self.block_expired_certificate,
            block_timeout_cert: self.block_timeout_cert,
            block_tls13_downgrade_no_resource: self.block_tls13_downgrade_no_resource,
            block_unknown_cert: self.block_unknown_cert,
            block_unsupported_cipher: self.block_unsupported_cipher,
            block_unsupported_version: self.block_unsupported_version,
            block_untrusted_issuer: self.block_untrusted_issuer,
            restrict_cert_exts: self.restrict_cert_exts,
            strip_alpn: self.strip_alpn,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SSLForwardProxyBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SSLForwardProxyBuilder([REDACTED])")
    }
}
impl fmt::Debug for SSLForwardProxy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SSLForwardProxy([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.decryption_profiles.SSLInboundProxy`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SSLInboundProxy {
    #[serde(rename = "block_if_hsm_unavailable", default)]
    pub block_if_hsm_unavailable: Optional<bool>,
    #[serde(rename = "block_if_no_resource", default)]
    pub block_if_no_resource: Optional<bool>,
    #[serde(rename = "block_unsupported_cipher", default)]
    pub block_unsupported_cipher: Optional<bool>,
    #[serde(rename = "block_unsupported_version", default)]
    pub block_unsupported_version: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SSLInboundProxy {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "block_if_hsm_unavailable",
            "block_if_no_resource",
            "block_unsupported_cipher",
            "block_unsupported_version",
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
        if !self.block_if_hsm_unavailable.is_unset() {
            map.serialize_entry("block_if_hsm_unavailable", &self.block_if_hsm_unavailable)?;
        }
        if !self.block_if_no_resource.is_unset() {
            map.serialize_entry("block_if_no_resource", &self.block_if_no_resource)?;
        }
        if !self.block_unsupported_cipher.is_unset() {
            map.serialize_entry("block_unsupported_cipher", &self.block_unsupported_cipher)?;
        }
        if !self.block_unsupported_version.is_unset() {
            map.serialize_entry("block_unsupported_version", &self.block_unsupported_version)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SSLInboundProxy {
    pub fn builder() -> SSLInboundProxyBuilder {
        <SSLInboundProxyBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SSLInboundProxyBuilder {
    block_if_hsm_unavailable: Optional<bool>,
    block_if_no_resource: Optional<bool>,
    block_unsupported_cipher: Optional<bool>,
    block_unsupported_version: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl SSLInboundProxyBuilder {
    pub fn block_if_hsm_unavailable(mut self, value: Optional<bool>) -> Self {
        self.block_if_hsm_unavailable = value;
        self
    }
    pub fn block_if_no_resource(mut self, value: Optional<bool>) -> Self {
        self.block_if_no_resource = value;
        self
    }
    pub fn block_unsupported_cipher(mut self, value: Optional<bool>) -> Self {
        self.block_unsupported_cipher = value;
        self
    }
    pub fn block_unsupported_version(mut self, value: Optional<bool>) -> Self {
        self.block_unsupported_version = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SSLInboundProxy> {
        Ok(SSLInboundProxy {
            block_if_hsm_unavailable: self.block_if_hsm_unavailable,
            block_if_no_resource: self.block_if_no_resource,
            block_unsupported_cipher: self.block_unsupported_cipher,
            block_unsupported_version: self.block_unsupported_version,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SSLInboundProxyBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SSLInboundProxyBuilder([REDACTED])")
    }
}
impl fmt::Debug for SSLInboundProxy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SSLInboundProxy([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.decryption_profiles.SSLNoProxy`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SSLNoProxy {
    #[serde(rename = "block_expired_certificate", default)]
    pub block_expired_certificate: Optional<bool>,
    #[serde(rename = "block_untrusted_issuer", default)]
    pub block_untrusted_issuer: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SSLNoProxy {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["block_expired_certificate", "block_untrusted_issuer"];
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
        if !self.block_expired_certificate.is_unset() {
            map.serialize_entry("block_expired_certificate", &self.block_expired_certificate)?;
        }
        if !self.block_untrusted_issuer.is_unset() {
            map.serialize_entry("block_untrusted_issuer", &self.block_untrusted_issuer)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SSLNoProxy {
    pub fn builder() -> SSLNoProxyBuilder {
        <SSLNoProxyBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SSLNoProxyBuilder {
    block_expired_certificate: Optional<bool>,
    block_untrusted_issuer: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl SSLNoProxyBuilder {
    pub fn block_expired_certificate(mut self, value: Optional<bool>) -> Self {
        self.block_expired_certificate = value;
        self
    }
    pub fn block_untrusted_issuer(mut self, value: Optional<bool>) -> Self {
        self.block_untrusted_issuer = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SSLNoProxy> {
        Ok(SSLNoProxy {
            block_expired_certificate: self.block_expired_certificate,
            block_untrusted_issuer: self.block_untrusted_issuer,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SSLNoProxyBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SSLNoProxyBuilder([REDACTED])")
    }
}
impl fmt::Debug for SSLNoProxy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SSLNoProxy([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.security.decryption_profiles.SSLProtocolSettings`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SSLProtocolSettings {
    #[serde(rename = "auth_algo_md5", default)]
    pub auth_algo_md5: Optional<bool>,
    #[serde(rename = "auth_algo_sha1", default)]
    pub auth_algo_sha1: Optional<bool>,
    #[serde(rename = "auth_algo_sha256", default)]
    pub auth_algo_sha256: Optional<bool>,
    #[serde(rename = "auth_algo_sha384", default)]
    pub auth_algo_sha384: Optional<bool>,
    #[serde(rename = "enc_algo_3des", default)]
    pub enc_algo_3des: Optional<bool>,
    #[serde(rename = "enc_algo_aes_128_cbc", default)]
    pub enc_algo_aes_128_cbc: Optional<bool>,
    #[serde(rename = "enc_algo_aes_128_gcm", default)]
    pub enc_algo_aes_128_gcm: Optional<bool>,
    #[serde(rename = "enc_algo_aes_256_cbc", default)]
    pub enc_algo_aes_256_cbc: Optional<bool>,
    #[serde(rename = "enc_algo_aes_256_gcm", default)]
    pub enc_algo_aes_256_gcm: Optional<bool>,
    #[serde(rename = "enc_algo_chacha20_poly1305", default)]
    pub enc_algo_chacha20_poly1305: Optional<bool>,
    #[serde(rename = "enc_algo_rc4", default)]
    pub enc_algo_rc4: Optional<bool>,
    #[serde(rename = "keyxchg_algo_dhe", default)]
    pub keyxchg_algo_dhe: Optional<bool>,
    #[serde(rename = "keyxchg_algo_ecdhe", default)]
    pub keyxchg_algo_ecdhe: Optional<bool>,
    #[serde(rename = "keyxchg_algo_rsa", default)]
    pub keyxchg_algo_rsa: Optional<bool>,
    #[serde(rename = "max_version", default)]
    pub max_version: Optional<SSLVersion>,
    #[serde(rename = "min_version", default)]
    pub min_version: Optional<SSLVersion>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SSLProtocolSettings {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "auth_algo_md5",
            "auth_algo_sha1",
            "auth_algo_sha256",
            "auth_algo_sha384",
            "enc_algo_3des",
            "enc_algo_aes_128_cbc",
            "enc_algo_aes_128_gcm",
            "enc_algo_aes_256_cbc",
            "enc_algo_aes_256_gcm",
            "enc_algo_chacha20_poly1305",
            "enc_algo_rc4",
            "keyxchg_algo_dhe",
            "keyxchg_algo_ecdhe",
            "keyxchg_algo_rsa",
            "max_version",
            "min_version",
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
        if !self.auth_algo_md5.is_unset() {
            map.serialize_entry("auth_algo_md5", &self.auth_algo_md5)?;
        }
        if !self.auth_algo_sha1.is_unset() {
            map.serialize_entry("auth_algo_sha1", &self.auth_algo_sha1)?;
        }
        if !self.auth_algo_sha256.is_unset() {
            map.serialize_entry("auth_algo_sha256", &self.auth_algo_sha256)?;
        }
        if !self.auth_algo_sha384.is_unset() {
            map.serialize_entry("auth_algo_sha384", &self.auth_algo_sha384)?;
        }
        if !self.enc_algo_3des.is_unset() {
            map.serialize_entry("enc_algo_3des", &self.enc_algo_3des)?;
        }
        if !self.enc_algo_aes_128_cbc.is_unset() {
            map.serialize_entry("enc_algo_aes_128_cbc", &self.enc_algo_aes_128_cbc)?;
        }
        if !self.enc_algo_aes_128_gcm.is_unset() {
            map.serialize_entry("enc_algo_aes_128_gcm", &self.enc_algo_aes_128_gcm)?;
        }
        if !self.enc_algo_aes_256_cbc.is_unset() {
            map.serialize_entry("enc_algo_aes_256_cbc", &self.enc_algo_aes_256_cbc)?;
        }
        if !self.enc_algo_aes_256_gcm.is_unset() {
            map.serialize_entry("enc_algo_aes_256_gcm", &self.enc_algo_aes_256_gcm)?;
        }
        if !self.enc_algo_chacha20_poly1305.is_unset() {
            map.serialize_entry(
                "enc_algo_chacha20_poly1305",
                &self.enc_algo_chacha20_poly1305,
            )?;
        }
        if !self.enc_algo_rc4.is_unset() {
            map.serialize_entry("enc_algo_rc4", &self.enc_algo_rc4)?;
        }
        if !self.keyxchg_algo_dhe.is_unset() {
            map.serialize_entry("keyxchg_algo_dhe", &self.keyxchg_algo_dhe)?;
        }
        if !self.keyxchg_algo_ecdhe.is_unset() {
            map.serialize_entry("keyxchg_algo_ecdhe", &self.keyxchg_algo_ecdhe)?;
        }
        if !self.keyxchg_algo_rsa.is_unset() {
            map.serialize_entry("keyxchg_algo_rsa", &self.keyxchg_algo_rsa)?;
        }
        if !self.max_version.is_unset() {
            map.serialize_entry("max_version", &self.max_version)?;
        }
        if !self.min_version.is_unset() {
            map.serialize_entry("min_version", &self.min_version)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SSLProtocolSettings {
    pub fn builder() -> SSLProtocolSettingsBuilder {
        <SSLProtocolSettingsBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SSLProtocolSettingsBuilder {
    auth_algo_md5: Optional<bool>,
    auth_algo_sha1: Optional<bool>,
    auth_algo_sha256: Optional<bool>,
    auth_algo_sha384: Optional<bool>,
    enc_algo_3des: Optional<bool>,
    enc_algo_aes_128_cbc: Optional<bool>,
    enc_algo_aes_128_gcm: Optional<bool>,
    enc_algo_aes_256_cbc: Optional<bool>,
    enc_algo_aes_256_gcm: Optional<bool>,
    enc_algo_chacha20_poly1305: Optional<bool>,
    enc_algo_rc4: Optional<bool>,
    keyxchg_algo_dhe: Optional<bool>,
    keyxchg_algo_ecdhe: Optional<bool>,
    keyxchg_algo_rsa: Optional<bool>,
    max_version: Optional<SSLVersion>,
    min_version: Optional<SSLVersion>,
    extensions: Extensions<JsonValue>,
}
impl SSLProtocolSettingsBuilder {
    pub fn auth_algo_md5(mut self, value: Optional<bool>) -> Self {
        self.auth_algo_md5 = value;
        self
    }
    pub fn auth_algo_sha1(mut self, value: Optional<bool>) -> Self {
        self.auth_algo_sha1 = value;
        self
    }
    pub fn auth_algo_sha256(mut self, value: Optional<bool>) -> Self {
        self.auth_algo_sha256 = value;
        self
    }
    pub fn auth_algo_sha384(mut self, value: Optional<bool>) -> Self {
        self.auth_algo_sha384 = value;
        self
    }
    pub fn enc_algo_3des(mut self, value: Optional<bool>) -> Self {
        self.enc_algo_3des = value;
        self
    }
    pub fn enc_algo_aes_128_cbc(mut self, value: Optional<bool>) -> Self {
        self.enc_algo_aes_128_cbc = value;
        self
    }
    pub fn enc_algo_aes_128_gcm(mut self, value: Optional<bool>) -> Self {
        self.enc_algo_aes_128_gcm = value;
        self
    }
    pub fn enc_algo_aes_256_cbc(mut self, value: Optional<bool>) -> Self {
        self.enc_algo_aes_256_cbc = value;
        self
    }
    pub fn enc_algo_aes_256_gcm(mut self, value: Optional<bool>) -> Self {
        self.enc_algo_aes_256_gcm = value;
        self
    }
    pub fn enc_algo_chacha20_poly1305(mut self, value: Optional<bool>) -> Self {
        self.enc_algo_chacha20_poly1305 = value;
        self
    }
    pub fn enc_algo_rc4(mut self, value: Optional<bool>) -> Self {
        self.enc_algo_rc4 = value;
        self
    }
    pub fn keyxchg_algo_dhe(mut self, value: Optional<bool>) -> Self {
        self.keyxchg_algo_dhe = value;
        self
    }
    pub fn keyxchg_algo_ecdhe(mut self, value: Optional<bool>) -> Self {
        self.keyxchg_algo_ecdhe = value;
        self
    }
    pub fn keyxchg_algo_rsa(mut self, value: Optional<bool>) -> Self {
        self.keyxchg_algo_rsa = value;
        self
    }
    pub fn max_version(mut self, value: Optional<SSLVersion>) -> Self {
        self.max_version = value;
        self
    }
    pub fn min_version(mut self, value: Optional<SSLVersion>) -> Self {
        self.min_version = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SSLProtocolSettings> {
        Ok(SSLProtocolSettings {
            auth_algo_md5: self.auth_algo_md5,
            auth_algo_sha1: self.auth_algo_sha1,
            auth_algo_sha256: self.auth_algo_sha256,
            auth_algo_sha384: self.auth_algo_sha384,
            enc_algo_3des: self.enc_algo_3des,
            enc_algo_aes_128_cbc: self.enc_algo_aes_128_cbc,
            enc_algo_aes_128_gcm: self.enc_algo_aes_128_gcm,
            enc_algo_aes_256_cbc: self.enc_algo_aes_256_cbc,
            enc_algo_aes_256_gcm: self.enc_algo_aes_256_gcm,
            enc_algo_chacha20_poly1305: self.enc_algo_chacha20_poly1305,
            enc_algo_rc4: self.enc_algo_rc4,
            keyxchg_algo_dhe: self.keyxchg_algo_dhe,
            keyxchg_algo_ecdhe: self.keyxchg_algo_ecdhe,
            keyxchg_algo_rsa: self.keyxchg_algo_rsa,
            max_version: self.max_version,
            min_version: self.min_version,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SSLProtocolSettingsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SSLProtocolSettingsBuilder([REDACTED])")
    }
}
impl fmt::Debug for SSLProtocolSettings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SSLProtocolSettings([REDACTED])")
    }
}
