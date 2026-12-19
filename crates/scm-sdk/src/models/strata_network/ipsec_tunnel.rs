//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.network.ipsec_tunnel`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ipsec_tunnel.AutoKey`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AutoKey {
    #[serde(rename = "ike_gateway")]
    pub ike_gateway: Vec<IkeGatewayRef>,
    #[serde(rename = "ipsec_crypto_profile")]
    pub ipsec_crypto_profile: String,
    #[serde(rename = "proxy_id", default)]
    pub proxy_id: Patch<Vec<ProxyId>>,
    #[serde(rename = "proxy_id_v6", default)]
    pub proxy_id_v6: Patch<Vec<ProxyId>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AutoKey {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "ike_gateway",
            "ipsec_crypto_profile",
            "proxy_id",
            "proxy_id_v6",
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
        map.serialize_entry("ike_gateway", &self.ike_gateway)?;
        map.serialize_entry("ipsec_crypto_profile", &self.ipsec_crypto_profile)?;
        if !self.proxy_id.is_unset() {
            map.serialize_entry("proxy_id", &self.proxy_id)?;
        }
        if !self.proxy_id_v6.is_unset() {
            map.serialize_entry("proxy_id_v6", &self.proxy_id_v6)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AutoKey {
    pub fn builder() -> AutoKeyBuilder {
        <AutoKeyBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AutoKeyBuilder {
    ike_gateway: Option<Vec<IkeGatewayRef>>,
    ipsec_crypto_profile: Option<String>,
    proxy_id: Patch<Vec<ProxyId>>,
    proxy_id_v6: Patch<Vec<ProxyId>>,
    extensions: Extensions<JsonValue>,
}
impl AutoKeyBuilder {
    pub fn ike_gateway(mut self, value: Vec<IkeGatewayRef>) -> Self {
        self.ike_gateway = Some(value);
        self
    }
    pub fn ipsec_crypto_profile(mut self, value: String) -> Self {
        self.ipsec_crypto_profile = Some(value);
        self
    }
    pub fn proxy_id(mut self, value: Patch<Vec<ProxyId>>) -> Self {
        self.proxy_id = value;
        self
    }
    pub fn proxy_id_v6(mut self, value: Patch<Vec<ProxyId>>) -> Self {
        self.proxy_id_v6 = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AutoKey> {
        Ok(AutoKey {
            ike_gateway: self
                .ike_gateway
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            ipsec_crypto_profile: self
                .ipsec_crypto_profile
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            proxy_id: self.proxy_id,
            proxy_id_v6: self.proxy_id_v6,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AutoKeyBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AutoKeyBuilder([REDACTED])")
    }
}
impl fmt::Debug for AutoKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AutoKey([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ipsec_tunnel.IPsecTunnelBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IPsecTunnelBaseModel {
    #[serde(rename = "anti_replay", default)]
    pub anti_replay: Patch<bool>,
    #[serde(rename = "auto_key")]
    pub auto_key: AutoKey,
    #[serde(rename = "copy_tos", default)]
    pub copy_tos: Patch<bool>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "enable_gre_encapsulation", default)]
    pub enable_gre_encapsulation: Patch<bool>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "tunnel_monitor", default)]
    pub tunnel_monitor: Patch<TunnelMonitor>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IPsecTunnelBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "anti_replay",
            "auto_key",
            "copy_tos",
            "device",
            "enable_gre_encapsulation",
            "folder",
            "name",
            "snippet",
            "tunnel_monitor",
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
        if !self.anti_replay.is_unset() {
            map.serialize_entry("anti_replay", &self.anti_replay)?;
        }
        map.serialize_entry("auto_key", &self.auto_key)?;
        if !self.copy_tos.is_unset() {
            map.serialize_entry("copy_tos", &self.copy_tos)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.enable_gre_encapsulation.is_unset() {
            map.serialize_entry("enable_gre_encapsulation", &self.enable_gre_encapsulation)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.tunnel_monitor.is_unset() {
            map.serialize_entry("tunnel_monitor", &self.tunnel_monitor)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IPsecTunnelBaseModel {
    pub fn builder() -> IPsecTunnelBaseModelBuilder {
        <IPsecTunnelBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct IPsecTunnelBaseModelBuilder {
    anti_replay: Patch<bool>,
    auto_key: Option<AutoKey>,
    copy_tos: Patch<bool>,
    device: Patch<String>,
    enable_gre_encapsulation: Patch<bool>,
    folder: Patch<String>,
    name: Option<String>,
    snippet: Patch<String>,
    tunnel_monitor: Patch<TunnelMonitor>,
    extensions: Extensions<JsonValue>,
}
impl IPsecTunnelBaseModelBuilder {
    pub fn anti_replay(mut self, value: Patch<bool>) -> Self {
        self.anti_replay = value;
        self
    }
    pub fn auto_key(mut self, value: AutoKey) -> Self {
        self.auto_key = Some(value);
        self
    }
    pub fn copy_tos(mut self, value: Patch<bool>) -> Self {
        self.copy_tos = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn enable_gre_encapsulation(mut self, value: Patch<bool>) -> Self {
        self.enable_gre_encapsulation = value;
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
    pub fn tunnel_monitor(mut self, value: Patch<TunnelMonitor>) -> Self {
        self.tunnel_monitor = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IPsecTunnelBaseModel> {
        Ok(IPsecTunnelBaseModel {
            anti_replay: self.anti_replay,
            auto_key: self
                .auto_key
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            copy_tos: self.copy_tos,
            device: self.device,
            enable_gre_encapsulation: self.enable_gre_encapsulation,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            tunnel_monitor: self.tunnel_monitor,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for IPsecTunnelBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IPsecTunnelBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for IPsecTunnelBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IPsecTunnelBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ipsec_tunnel.IPsecTunnelCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IPsecTunnelCreateModel {
    #[serde(rename = "anti_replay", default)]
    pub anti_replay: Patch<bool>,
    #[serde(rename = "auto_key")]
    pub auto_key: AutoKey,
    #[serde(rename = "copy_tos", default)]
    pub copy_tos: Patch<bool>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "enable_gre_encapsulation", default)]
    pub enable_gre_encapsulation: Patch<bool>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "tunnel_monitor", default)]
    pub tunnel_monitor: Patch<TunnelMonitor>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IPsecTunnelCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "anti_replay",
            "auto_key",
            "copy_tos",
            "device",
            "enable_gre_encapsulation",
            "folder",
            "name",
            "snippet",
            "tunnel_monitor",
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
        if !self.anti_replay.is_unset() {
            map.serialize_entry("anti_replay", &self.anti_replay)?;
        }
        map.serialize_entry("auto_key", &self.auto_key)?;
        if !self.copy_tos.is_unset() {
            map.serialize_entry("copy_tos", &self.copy_tos)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.enable_gre_encapsulation.is_unset() {
            map.serialize_entry("enable_gre_encapsulation", &self.enable_gre_encapsulation)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.tunnel_monitor.is_unset() {
            map.serialize_entry("tunnel_monitor", &self.tunnel_monitor)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IPsecTunnelCreateModel {
    pub fn builder() -> IPsecTunnelCreateModelBuilder {
        <IPsecTunnelCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct IPsecTunnelCreateModelBuilder {
    anti_replay: Patch<bool>,
    auto_key: Option<AutoKey>,
    copy_tos: Patch<bool>,
    device: Patch<String>,
    enable_gre_encapsulation: Patch<bool>,
    folder: Patch<String>,
    name: Option<String>,
    snippet: Patch<String>,
    tunnel_monitor: Patch<TunnelMonitor>,
    extensions: Extensions<JsonValue>,
}
impl IPsecTunnelCreateModelBuilder {
    pub fn anti_replay(mut self, value: Patch<bool>) -> Self {
        self.anti_replay = value;
        self
    }
    pub fn auto_key(mut self, value: AutoKey) -> Self {
        self.auto_key = Some(value);
        self
    }
    pub fn copy_tos(mut self, value: Patch<bool>) -> Self {
        self.copy_tos = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn enable_gre_encapsulation(mut self, value: Patch<bool>) -> Self {
        self.enable_gre_encapsulation = value;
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
    pub fn tunnel_monitor(mut self, value: Patch<TunnelMonitor>) -> Self {
        self.tunnel_monitor = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IPsecTunnelCreateModel> {
        Ok(IPsecTunnelCreateModel {
            anti_replay: self.anti_replay,
            auto_key: self
                .auto_key
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            copy_tos: self.copy_tos,
            device: self.device,
            enable_gre_encapsulation: self.enable_gre_encapsulation,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            tunnel_monitor: self.tunnel_monitor,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for IPsecTunnelCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IPsecTunnelCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for IPsecTunnelCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IPsecTunnelCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ipsec_tunnel.IPsecTunnelResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IPsecTunnelResponseModel {
    #[serde(rename = "anti_replay", default)]
    pub anti_replay: Patch<bool>,
    #[serde(rename = "auto_key")]
    pub auto_key: AutoKey,
    #[serde(rename = "copy_tos", default)]
    pub copy_tos: Patch<bool>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "enable_gre_encapsulation", default)]
    pub enable_gre_encapsulation: Patch<bool>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "tunnel_monitor", default)]
    pub tunnel_monitor: Patch<TunnelMonitor>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IPsecTunnelResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "anti_replay",
            "auto_key",
            "copy_tos",
            "device",
            "enable_gre_encapsulation",
            "folder",
            "id",
            "name",
            "snippet",
            "tunnel_monitor",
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
        if !self.anti_replay.is_unset() {
            map.serialize_entry("anti_replay", &self.anti_replay)?;
        }
        map.serialize_entry("auto_key", &self.auto_key)?;
        if !self.copy_tos.is_unset() {
            map.serialize_entry("copy_tos", &self.copy_tos)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.enable_gre_encapsulation.is_unset() {
            map.serialize_entry("enable_gre_encapsulation", &self.enable_gre_encapsulation)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.tunnel_monitor.is_unset() {
            map.serialize_entry("tunnel_monitor", &self.tunnel_monitor)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IPsecTunnelResponseModel {
    pub fn builder() -> IPsecTunnelResponseModelBuilder {
        <IPsecTunnelResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct IPsecTunnelResponseModelBuilder {
    anti_replay: Patch<bool>,
    auto_key: Option<AutoKey>,
    copy_tos: Patch<bool>,
    device: Patch<String>,
    enable_gre_encapsulation: Patch<bool>,
    folder: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    snippet: Patch<String>,
    tunnel_monitor: Patch<TunnelMonitor>,
    extensions: Extensions<JsonValue>,
}
impl IPsecTunnelResponseModelBuilder {
    pub fn anti_replay(mut self, value: Patch<bool>) -> Self {
        self.anti_replay = value;
        self
    }
    pub fn auto_key(mut self, value: AutoKey) -> Self {
        self.auto_key = Some(value);
        self
    }
    pub fn copy_tos(mut self, value: Patch<bool>) -> Self {
        self.copy_tos = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn enable_gre_encapsulation(mut self, value: Patch<bool>) -> Self {
        self.enable_gre_encapsulation = value;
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
    pub fn tunnel_monitor(mut self, value: Patch<TunnelMonitor>) -> Self {
        self.tunnel_monitor = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IPsecTunnelResponseModel> {
        Ok(IPsecTunnelResponseModel {
            anti_replay: self.anti_replay,
            auto_key: self
                .auto_key
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            copy_tos: self.copy_tos,
            device: self.device,
            enable_gre_encapsulation: self.enable_gre_encapsulation,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            tunnel_monitor: self.tunnel_monitor,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for IPsecTunnelResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IPsecTunnelResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for IPsecTunnelResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IPsecTunnelResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ipsec_tunnel.IPsecTunnelUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IPsecTunnelUpdateModel {
    #[serde(rename = "anti_replay", default)]
    pub anti_replay: Patch<bool>,
    #[serde(rename = "auto_key")]
    pub auto_key: AutoKey,
    #[serde(rename = "copy_tos", default)]
    pub copy_tos: Patch<bool>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "enable_gre_encapsulation", default)]
    pub enable_gre_encapsulation: Patch<bool>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "tunnel_monitor", default)]
    pub tunnel_monitor: Patch<TunnelMonitor>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IPsecTunnelUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "anti_replay",
            "auto_key",
            "copy_tos",
            "device",
            "enable_gre_encapsulation",
            "folder",
            "id",
            "name",
            "snippet",
            "tunnel_monitor",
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
        if !self.anti_replay.is_unset() {
            map.serialize_entry("anti_replay", &self.anti_replay)?;
        }
        map.serialize_entry("auto_key", &self.auto_key)?;
        if !self.copy_tos.is_unset() {
            map.serialize_entry("copy_tos", &self.copy_tos)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.enable_gre_encapsulation.is_unset() {
            map.serialize_entry("enable_gre_encapsulation", &self.enable_gre_encapsulation)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.tunnel_monitor.is_unset() {
            map.serialize_entry("tunnel_monitor", &self.tunnel_monitor)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IPsecTunnelUpdateModel {
    pub fn builder() -> IPsecTunnelUpdateModelBuilder {
        <IPsecTunnelUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct IPsecTunnelUpdateModelBuilder {
    anti_replay: Patch<bool>,
    auto_key: Option<AutoKey>,
    copy_tos: Patch<bool>,
    device: Patch<String>,
    enable_gre_encapsulation: Patch<bool>,
    folder: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    snippet: Patch<String>,
    tunnel_monitor: Patch<TunnelMonitor>,
    extensions: Extensions<JsonValue>,
}
impl IPsecTunnelUpdateModelBuilder {
    pub fn anti_replay(mut self, value: Patch<bool>) -> Self {
        self.anti_replay = value;
        self
    }
    pub fn auto_key(mut self, value: AutoKey) -> Self {
        self.auto_key = Some(value);
        self
    }
    pub fn copy_tos(mut self, value: Patch<bool>) -> Self {
        self.copy_tos = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn enable_gre_encapsulation(mut self, value: Patch<bool>) -> Self {
        self.enable_gre_encapsulation = value;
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
    pub fn tunnel_monitor(mut self, value: Patch<TunnelMonitor>) -> Self {
        self.tunnel_monitor = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IPsecTunnelUpdateModel> {
        Ok(IPsecTunnelUpdateModel {
            anti_replay: self.anti_replay,
            auto_key: self
                .auto_key
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            copy_tos: self.copy_tos,
            device: self.device,
            enable_gre_encapsulation: self.enable_gre_encapsulation,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            tunnel_monitor: self.tunnel_monitor,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for IPsecTunnelUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IPsecTunnelUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for IPsecTunnelUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IPsecTunnelUpdateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ipsec_tunnel.IkeGatewayRef`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IkeGatewayRef {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IkeGatewayRef {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name"];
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
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IkeGatewayRef {
    pub fn builder() -> IkeGatewayRefBuilder {
        <IkeGatewayRefBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct IkeGatewayRefBuilder {
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl IkeGatewayRefBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IkeGatewayRef> {
        Ok(IkeGatewayRef {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for IkeGatewayRefBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IkeGatewayRefBuilder([REDACTED])")
    }
}
impl fmt::Debug for IkeGatewayRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IkeGatewayRef([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ipsec_tunnel.PortPair`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PortPair {
    #[serde(rename = "local_port", default)]
    pub local_port: Patch<i64>,
    #[serde(rename = "remote_port", default)]
    pub remote_port: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PortPair {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["local_port", "remote_port"];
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
        if !self.local_port.is_unset() {
            map.serialize_entry("local_port", &self.local_port)?;
        }
        if !self.remote_port.is_unset() {
            map.serialize_entry("remote_port", &self.remote_port)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PortPair {
    pub fn builder() -> PortPairBuilder {
        <PortPairBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct PortPairBuilder {
    local_port: Patch<i64>,
    remote_port: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl PortPairBuilder {
    pub fn local_port(mut self, value: Patch<i64>) -> Self {
        self.local_port = value;
        self
    }
    pub fn remote_port(mut self, value: Patch<i64>) -> Self {
        self.remote_port = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PortPair> {
        Ok(PortPair {
            local_port: self.local_port,
            remote_port: self.remote_port,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for PortPairBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PortPairBuilder([REDACTED])")
    }
}
impl fmt::Debug for PortPair {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PortPair([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ipsec_tunnel.ProxyId`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ProxyId {
    #[serde(rename = "local", default)]
    pub local: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "protocol", default)]
    pub protocol: Patch<ProxyIdProtocol>,
    #[serde(rename = "remote", default)]
    pub remote: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ProxyId {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["local", "name", "protocol", "remote"];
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
        if !self.local.is_unset() {
            map.serialize_entry("local", &self.local)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.protocol.is_unset() {
            map.serialize_entry("protocol", &self.protocol)?;
        }
        if !self.remote.is_unset() {
            map.serialize_entry("remote", &self.remote)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ProxyId {
    pub fn builder() -> ProxyIdBuilder {
        <ProxyIdBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ProxyIdBuilder {
    local: Patch<String>,
    name: Option<String>,
    protocol: Patch<ProxyIdProtocol>,
    remote: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl ProxyIdBuilder {
    pub fn local(mut self, value: Patch<String>) -> Self {
        self.local = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn protocol(mut self, value: Patch<ProxyIdProtocol>) -> Self {
        self.protocol = value;
        self
    }
    pub fn remote(mut self, value: Patch<String>) -> Self {
        self.remote = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ProxyId> {
        Ok(ProxyId {
            local: self.local,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            protocol: self.protocol,
            remote: self.remote,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ProxyIdBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ProxyIdBuilder([REDACTED])")
    }
}
impl fmt::Debug for ProxyId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ProxyId([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ipsec_tunnel.ProxyIdProtocol`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ProxyIdProtocol {
    #[serde(rename = "number", default)]
    pub number: Patch<i64>,
    #[serde(rename = "tcp", default)]
    pub tcp: Patch<PortPair>,
    #[serde(rename = "udp", default)]
    pub udp: Patch<PortPair>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ProxyIdProtocol {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["number", "tcp", "udp"];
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
        if !self.number.is_unset() {
            map.serialize_entry("number", &self.number)?;
        }
        if !self.tcp.is_unset() {
            map.serialize_entry("tcp", &self.tcp)?;
        }
        if !self.udp.is_unset() {
            map.serialize_entry("udp", &self.udp)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ProxyIdProtocol {
    pub fn builder() -> ProxyIdProtocolBuilder {
        <ProxyIdProtocolBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ProxyIdProtocolBuilder {
    number: Patch<i64>,
    tcp: Patch<PortPair>,
    udp: Patch<PortPair>,
    extensions: Extensions<JsonValue>,
}
impl ProxyIdProtocolBuilder {
    pub fn number(mut self, value: Patch<i64>) -> Self {
        self.number = value;
        self
    }
    pub fn tcp(mut self, value: Patch<PortPair>) -> Self {
        self.tcp = value;
        self
    }
    pub fn udp(mut self, value: Patch<PortPair>) -> Self {
        self.udp = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ProxyIdProtocol> {
        Ok(ProxyIdProtocol {
            number: self.number,
            tcp: self.tcp,
            udp: self.udp,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ProxyIdProtocolBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ProxyIdProtocolBuilder([REDACTED])")
    }
}
impl fmt::Debug for ProxyIdProtocol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ProxyIdProtocol([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ipsec_tunnel.TunnelMonitor`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TunnelMonitor {
    #[serde(rename = "destination_ip")]
    pub destination_ip: String,
    #[serde(rename = "enable", default)]
    pub enable: Patch<bool>,
    #[serde(rename = "proxy_id", default)]
    pub proxy_id: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TunnelMonitor {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["destination_ip", "enable", "proxy_id"];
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
        map.serialize_entry("destination_ip", &self.destination_ip)?;
        if !self.enable.is_unset() {
            map.serialize_entry("enable", &self.enable)?;
        }
        if !self.proxy_id.is_unset() {
            map.serialize_entry("proxy_id", &self.proxy_id)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TunnelMonitor {
    pub fn builder() -> TunnelMonitorBuilder {
        <TunnelMonitorBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct TunnelMonitorBuilder {
    destination_ip: Option<String>,
    enable: Patch<bool>,
    proxy_id: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl TunnelMonitorBuilder {
    pub fn destination_ip(mut self, value: String) -> Self {
        self.destination_ip = Some(value);
        self
    }
    pub fn enable(mut self, value: Patch<bool>) -> Self {
        self.enable = value;
        self
    }
    pub fn proxy_id(mut self, value: Patch<String>) -> Self {
        self.proxy_id = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TunnelMonitor> {
        Ok(TunnelMonitor {
            destination_ip: self
                .destination_ip
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            enable: self.enable,
            proxy_id: self.proxy_id,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for TunnelMonitorBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TunnelMonitorBuilder([REDACTED])")
    }
}
impl fmt::Debug for TunnelMonitor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TunnelMonitor([REDACTED])")
    }
}
