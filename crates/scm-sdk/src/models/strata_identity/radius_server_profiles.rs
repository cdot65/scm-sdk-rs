//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.identity.radius_server_profiles`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.identity.radius_server_profiles.RadiusProtocol`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RadiusProtocol {
    #[serde(rename = "CHAP", default)]
    pub chap: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "EAP_TTLS_with_PAP", default)]
    pub eap_ttls_with_pap: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "PAP", default)]
    pub pap: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "PEAP_MSCHAPv2", default)]
    pub peap_mschapv2: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "PEAP_with_GTC", default)]
    pub peap_with_gtc: Patch<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RadiusProtocol {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "CHAP",
            "EAP_TTLS_with_PAP",
            "PAP",
            "PEAP_MSCHAPv2",
            "PEAP_with_GTC",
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
        if !self.chap.is_unset() {
            map.serialize_entry("CHAP", &self.chap)?;
        }
        if !self.eap_ttls_with_pap.is_unset() {
            map.serialize_entry("EAP_TTLS_with_PAP", &self.eap_ttls_with_pap)?;
        }
        if !self.pap.is_unset() {
            map.serialize_entry("PAP", &self.pap)?;
        }
        if !self.peap_mschapv2.is_unset() {
            map.serialize_entry("PEAP_MSCHAPv2", &self.peap_mschapv2)?;
        }
        if !self.peap_with_gtc.is_unset() {
            map.serialize_entry("PEAP_with_GTC", &self.peap_with_gtc)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RadiusProtocol {
    pub fn builder() -> RadiusProtocolBuilder {
        <RadiusProtocolBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RadiusProtocolBuilder {
    chap: Patch<TypedMap<JsonValue>>,
    eap_ttls_with_pap: Patch<TypedMap<JsonValue>>,
    pap: Patch<TypedMap<JsonValue>>,
    peap_mschapv2: Patch<TypedMap<JsonValue>>,
    peap_with_gtc: Patch<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl RadiusProtocolBuilder {
    pub fn chap(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.chap = value;
        self
    }
    pub fn eap_ttls_with_pap(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.eap_ttls_with_pap = value;
        self
    }
    pub fn pap(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.pap = value;
        self
    }
    pub fn peap_mschapv2(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.peap_mschapv2 = value;
        self
    }
    pub fn peap_with_gtc(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.peap_with_gtc = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RadiusProtocol> {
        Ok(RadiusProtocol {
            chap: self.chap,
            eap_ttls_with_pap: self.eap_ttls_with_pap,
            pap: self.pap,
            peap_mschapv2: self.peap_mschapv2,
            peap_with_gtc: self.peap_with_gtc,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RadiusProtocolBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RadiusProtocolBuilder([REDACTED])")
    }
}
impl fmt::Debug for RadiusProtocol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RadiusProtocol([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.identity.radius_server_profiles.RadiusServer`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RadiusServer {
    #[serde(rename = "ip_address", default)]
    pub ip_address: Patch<String>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "port", default)]
    pub port: Patch<i64>,
    #[serde(rename = "secret", default)]
    pub secret: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RadiusServer {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["ip_address", "name", "port", "secret"];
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
impl RadiusServer {
    pub fn builder() -> RadiusServerBuilder {
        <RadiusServerBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RadiusServerBuilder {
    ip_address: Patch<String>,
    name: Patch<String>,
    port: Patch<i64>,
    secret: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl RadiusServerBuilder {
    pub fn ip_address(mut self, value: Patch<String>) -> Self {
        self.ip_address = value;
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
    pub fn build(self) -> crate::Result<RadiusServer> {
        Ok(RadiusServer {
            ip_address: self.ip_address,
            name: self.name,
            port: self.port,
            secret: self.secret,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RadiusServerBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RadiusServerBuilder([REDACTED])")
    }
}
impl fmt::Debug for RadiusServer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RadiusServer([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.identity.radius_server_profiles.RadiusServerProfileBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RadiusServerProfileBaseModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "protocol", default)]
    pub protocol: Patch<RadiusProtocol>,
    #[serde(rename = "retries", default)]
    pub retries: Patch<i64>,
    #[serde(rename = "server", default)]
    pub server: Patch<Vec<RadiusServer>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "timeout", default)]
    pub timeout: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RadiusServerProfileBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "device", "folder", "name", "protocol", "retries", "server", "snippet", "timeout",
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
        if !self.retries.is_unset() {
            map.serialize_entry("retries", &self.retries)?;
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RadiusServerProfileBaseModel {
    pub fn builder() -> RadiusServerProfileBaseModelBuilder {
        <RadiusServerProfileBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RadiusServerProfileBaseModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    name: Option<String>,
    protocol: Patch<RadiusProtocol>,
    retries: Patch<i64>,
    server: Patch<Vec<RadiusServer>>,
    snippet: Patch<String>,
    timeout: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl RadiusServerProfileBaseModelBuilder {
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
    pub fn protocol(mut self, value: Patch<RadiusProtocol>) -> Self {
        self.protocol = value;
        self
    }
    pub fn retries(mut self, value: Patch<i64>) -> Self {
        self.retries = value;
        self
    }
    pub fn server(mut self, value: Patch<Vec<RadiusServer>>) -> Self {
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
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RadiusServerProfileBaseModel> {
        Ok(RadiusServerProfileBaseModel {
            device: self.device,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            protocol: self.protocol,
            retries: self.retries,
            server: self.server,
            snippet: self.snippet,
            timeout: self.timeout,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RadiusServerProfileBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RadiusServerProfileBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for RadiusServerProfileBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RadiusServerProfileBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.identity.radius_server_profiles.RadiusServerProfileCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RadiusServerProfileCreateModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "protocol", default)]
    pub protocol: Patch<RadiusProtocol>,
    #[serde(rename = "retries", default)]
    pub retries: Patch<i64>,
    #[serde(rename = "server", default)]
    pub server: Patch<Vec<RadiusServer>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "timeout", default)]
    pub timeout: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RadiusServerProfileCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "device", "folder", "name", "protocol", "retries", "server", "snippet", "timeout",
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
        if !self.retries.is_unset() {
            map.serialize_entry("retries", &self.retries)?;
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RadiusServerProfileCreateModel {
    pub fn builder() -> RadiusServerProfileCreateModelBuilder {
        <RadiusServerProfileCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RadiusServerProfileCreateModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    name: Option<String>,
    protocol: Patch<RadiusProtocol>,
    retries: Patch<i64>,
    server: Patch<Vec<RadiusServer>>,
    snippet: Patch<String>,
    timeout: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl RadiusServerProfileCreateModelBuilder {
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
    pub fn protocol(mut self, value: Patch<RadiusProtocol>) -> Self {
        self.protocol = value;
        self
    }
    pub fn retries(mut self, value: Patch<i64>) -> Self {
        self.retries = value;
        self
    }
    pub fn server(mut self, value: Patch<Vec<RadiusServer>>) -> Self {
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
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RadiusServerProfileCreateModel> {
        Ok(RadiusServerProfileCreateModel {
            device: self.device,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            protocol: self.protocol,
            retries: self.retries,
            server: self.server,
            snippet: self.snippet,
            timeout: self.timeout,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RadiusServerProfileCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RadiusServerProfileCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for RadiusServerProfileCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RadiusServerProfileCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.identity.radius_server_profiles.RadiusServerProfileResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RadiusServerProfileResponseModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "protocol", default)]
    pub protocol: Patch<RadiusProtocol>,
    #[serde(rename = "retries", default)]
    pub retries: Patch<i64>,
    #[serde(rename = "server", default)]
    pub server: Patch<Vec<RadiusServer>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "timeout", default)]
    pub timeout: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RadiusServerProfileResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "device", "folder", "id", "name", "protocol", "retries", "server", "snippet", "timeout",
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
        if !self.retries.is_unset() {
            map.serialize_entry("retries", &self.retries)?;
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RadiusServerProfileResponseModel {
    pub fn builder() -> RadiusServerProfileResponseModelBuilder {
        <RadiusServerProfileResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RadiusServerProfileResponseModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    protocol: Patch<RadiusProtocol>,
    retries: Patch<i64>,
    server: Patch<Vec<RadiusServer>>,
    snippet: Patch<String>,
    timeout: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl RadiusServerProfileResponseModelBuilder {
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
    pub fn protocol(mut self, value: Patch<RadiusProtocol>) -> Self {
        self.protocol = value;
        self
    }
    pub fn retries(mut self, value: Patch<i64>) -> Self {
        self.retries = value;
        self
    }
    pub fn server(mut self, value: Patch<Vec<RadiusServer>>) -> Self {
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
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RadiusServerProfileResponseModel> {
        Ok(RadiusServerProfileResponseModel {
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            protocol: self.protocol,
            retries: self.retries,
            server: self.server,
            snippet: self.snippet,
            timeout: self.timeout,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RadiusServerProfileResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RadiusServerProfileResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for RadiusServerProfileResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RadiusServerProfileResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.identity.radius_server_profiles.RadiusServerProfileUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RadiusServerProfileUpdateModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "protocol", default)]
    pub protocol: Patch<RadiusProtocol>,
    #[serde(rename = "retries", default)]
    pub retries: Patch<i64>,
    #[serde(rename = "server", default)]
    pub server: Patch<Vec<RadiusServer>>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "timeout", default)]
    pub timeout: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RadiusServerProfileUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "device", "folder", "id", "name", "protocol", "retries", "server", "snippet", "timeout",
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
        if !self.retries.is_unset() {
            map.serialize_entry("retries", &self.retries)?;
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RadiusServerProfileUpdateModel {
    pub fn builder() -> RadiusServerProfileUpdateModelBuilder {
        <RadiusServerProfileUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RadiusServerProfileUpdateModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    protocol: Patch<RadiusProtocol>,
    retries: Patch<i64>,
    server: Patch<Vec<RadiusServer>>,
    snippet: Patch<String>,
    timeout: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl RadiusServerProfileUpdateModelBuilder {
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
    pub fn protocol(mut self, value: Patch<RadiusProtocol>) -> Self {
        self.protocol = value;
        self
    }
    pub fn retries(mut self, value: Patch<i64>) -> Self {
        self.retries = value;
        self
    }
    pub fn server(mut self, value: Patch<Vec<RadiusServer>>) -> Self {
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
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RadiusServerProfileUpdateModel> {
        Ok(RadiusServerProfileUpdateModel {
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            protocol: self.protocol,
            retries: self.retries,
            server: self.server,
            snippet: self.snippet,
            timeout: self.timeout,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RadiusServerProfileUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RadiusServerProfileUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for RadiusServerProfileUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RadiusServerProfileUpdateModel([REDACTED])")
    }
}
