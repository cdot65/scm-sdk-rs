//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.objects.service`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.service.Override`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct Override {
    #[serde(rename = "halfclose_timeout", default)]
    pub halfclose_timeout: Patch<i64>,
    #[serde(rename = "timeout", default)]
    pub timeout: Patch<i64>,
    #[serde(rename = "timewait_timeout", default)]
    pub timewait_timeout: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for Override {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["halfclose_timeout", "timeout", "timewait_timeout"];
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
        if !self.halfclose_timeout.is_unset() {
            map.serialize_entry("halfclose_timeout", &self.halfclose_timeout)?;
        }
        if !self.timeout.is_unset() {
            map.serialize_entry("timeout", &self.timeout)?;
        }
        if !self.timewait_timeout.is_unset() {
            map.serialize_entry("timewait_timeout", &self.timewait_timeout)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl Override {
    pub fn builder() -> OverrideBuilder {
        <OverrideBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct OverrideBuilder {
    halfclose_timeout: Patch<i64>,
    timeout: Patch<i64>,
    timewait_timeout: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl OverrideBuilder {
    pub fn halfclose_timeout(mut self, value: Patch<i64>) -> Self {
        self.halfclose_timeout = value;
        self
    }
    pub fn timeout(mut self, value: Patch<i64>) -> Self {
        self.timeout = value;
        self
    }
    pub fn timewait_timeout(mut self, value: Patch<i64>) -> Self {
        self.timewait_timeout = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<Override> {
        Ok(Override {
            halfclose_timeout: self.halfclose_timeout,
            timeout: self.timeout,
            timewait_timeout: self.timewait_timeout,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for OverrideBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OverrideBuilder([REDACTED])")
    }
}
impl fmt::Debug for Override {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Override([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.service.Protocol`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct Protocol {
    #[serde(rename = "tcp", default)]
    pub tcp: Patch<TCPProtocol>,
    #[serde(rename = "udp", default)]
    pub udp: Patch<UDPProtocol>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for Protocol {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["tcp", "udp"];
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
impl Protocol {
    pub fn builder() -> ProtocolBuilder {
        <ProtocolBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ProtocolBuilder {
    tcp: Patch<TCPProtocol>,
    udp: Patch<UDPProtocol>,
    extensions: Extensions<JsonValue>,
}
impl ProtocolBuilder {
    pub fn tcp(mut self, value: Patch<TCPProtocol>) -> Self {
        self.tcp = value;
        self
    }
    pub fn udp(mut self, value: Patch<UDPProtocol>) -> Self {
        self.udp = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<Protocol> {
        Ok(Protocol {
            tcp: self.tcp,
            udp: self.udp,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ProtocolBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ProtocolBuilder([REDACTED])")
    }
}
impl fmt::Debug for Protocol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Protocol([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.service.ServiceBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ServiceBaseModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "protocol")]
    pub protocol: Protocol,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "tag", default)]
    pub tag: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ServiceBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device",
            "folder",
            "name",
            "protocol",
            "snippet",
            "tag",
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
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("protocol", &self.protocol)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.tag.is_unset() {
            map.serialize_entry("tag", &self.tag)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ServiceBaseModel {
    pub fn builder() -> ServiceBaseModelBuilder {
        <ServiceBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ServiceBaseModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    name: Option<String>,
    protocol: Option<Protocol>,
    snippet: Patch<String>,
    tag: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl ServiceBaseModelBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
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
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn protocol(mut self, value: Protocol) -> Self {
        self.protocol = Some(value);
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn tag(mut self, value: Patch<Vec<String>>) -> Self {
        self.tag = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ServiceBaseModel> {
        Ok(ServiceBaseModel {
            description: self.description,
            device: self.device,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            protocol: self
                .protocol
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            tag: self.tag,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ServiceBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ServiceBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ServiceBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ServiceBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.service.ServiceCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ServiceCreateModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "protocol")]
    pub protocol: Protocol,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "tag", default)]
    pub tag: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ServiceCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device",
            "folder",
            "name",
            "protocol",
            "snippet",
            "tag",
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
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("protocol", &self.protocol)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.tag.is_unset() {
            map.serialize_entry("tag", &self.tag)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ServiceCreateModel {
    pub fn builder() -> ServiceCreateModelBuilder {
        <ServiceCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ServiceCreateModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    name: Option<String>,
    protocol: Option<Protocol>,
    snippet: Patch<String>,
    tag: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl ServiceCreateModelBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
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
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn protocol(mut self, value: Protocol) -> Self {
        self.protocol = Some(value);
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn tag(mut self, value: Patch<Vec<String>>) -> Self {
        self.tag = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ServiceCreateModel> {
        Ok(ServiceCreateModel {
            description: self.description,
            device: self.device,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            protocol: self
                .protocol
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            tag: self.tag,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ServiceCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ServiceCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ServiceCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ServiceCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.service.ServiceResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ServiceResponseModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "protocol")]
    pub protocol: Protocol,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "tag", default)]
    pub tag: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ServiceResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device",
            "folder",
            "id",
            "name",
            "protocol",
            "snippet",
            "tag",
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
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("protocol", &self.protocol)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.tag.is_unset() {
            map.serialize_entry("tag", &self.tag)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ServiceResponseModel {
    pub fn builder() -> ServiceResponseModelBuilder {
        <ServiceResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ServiceResponseModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Patch<String>,
    name: Option<String>,
    protocol: Option<Protocol>,
    snippet: Patch<String>,
    tag: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl ServiceResponseModelBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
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
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn protocol(mut self, value: Protocol) -> Self {
        self.protocol = Some(value);
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn tag(mut self, value: Patch<Vec<String>>) -> Self {
        self.tag = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ServiceResponseModel> {
        Ok(ServiceResponseModel {
            description: self.description,
            device: self.device,
            folder: self.folder,
            id: self.id,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            protocol: self
                .protocol
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            tag: self.tag,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ServiceResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ServiceResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ServiceResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ServiceResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.service.ServiceUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ServiceUpdateModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: Nullable<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "protocol")]
    pub protocol: Protocol,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "tag", default)]
    pub tag: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ServiceUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "description",
            "device",
            "folder",
            "id",
            "name",
            "protocol",
            "snippet",
            "tag",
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
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("protocol", &self.protocol)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        if !self.tag.is_unset() {
            map.serialize_entry("tag", &self.tag)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ServiceUpdateModel {
    pub fn builder() -> ServiceUpdateModelBuilder {
        <ServiceUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ServiceUpdateModelBuilder {
    description: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<Nullable<String>>,
    name: Option<String>,
    protocol: Option<Protocol>,
    snippet: Patch<String>,
    tag: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl ServiceUpdateModelBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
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
    pub fn id(mut self, value: Nullable<String>) -> Self {
        self.id = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn protocol(mut self, value: Protocol) -> Self {
        self.protocol = Some(value);
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn tag(mut self, value: Patch<Vec<String>>) -> Self {
        self.tag = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ServiceUpdateModel> {
        Ok(ServiceUpdateModel {
            description: self.description,
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            protocol: self
                .protocol
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            tag: self.tag,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ServiceUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ServiceUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ServiceUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ServiceUpdateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.service.TCPProtocol`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TCPProtocol {
    #[serde(rename = "override", default)]
    pub r#override: Patch<Override>,
    #[serde(rename = "port")]
    pub port: String,
    #[serde(rename = "source_port", default)]
    pub source_port: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TCPProtocol {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["override", "port", "source_port"];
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
        if !self.r#override.is_unset() {
            map.serialize_entry("override", &self.r#override)?;
        }
        map.serialize_entry("port", &self.port)?;
        if !self.source_port.is_unset() {
            map.serialize_entry("source_port", &self.source_port)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TCPProtocol {
    pub fn builder() -> TCPProtocolBuilder {
        <TCPProtocolBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct TCPProtocolBuilder {
    r#override: Patch<Override>,
    port: Option<String>,
    source_port: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl TCPProtocolBuilder {
    pub fn r#override(mut self, value: Patch<Override>) -> Self {
        self.r#override = value;
        self
    }
    pub fn port(mut self, value: String) -> Self {
        self.port = Some(value);
        self
    }
    pub fn source_port(mut self, value: Patch<String>) -> Self {
        self.source_port = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TCPProtocol> {
        Ok(TCPProtocol {
            r#override: self.r#override,
            port: self
                .port
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            source_port: self.source_port,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for TCPProtocolBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TCPProtocolBuilder([REDACTED])")
    }
}
impl fmt::Debug for TCPProtocol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TCPProtocol([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.objects.service.UDPProtocol`).
///
/// Corrected to what the service or the vendor's specification has. See
/// `contracts/pan-scm-sdk-corrections.json`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct UDPProtocol {
    #[serde(rename = "override", default)]
    pub r#override: Patch<Override>,
    #[serde(rename = "port")]
    pub port: String,
    #[serde(rename = "source_port", default)]
    pub source_port: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for UDPProtocol {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["override", "port", "source_port"];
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
        if !self.r#override.is_unset() {
            map.serialize_entry("override", &self.r#override)?;
        }
        map.serialize_entry("port", &self.port)?;
        if !self.source_port.is_unset() {
            map.serialize_entry("source_port", &self.source_port)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl UDPProtocol {
    pub fn builder() -> UDPProtocolBuilder {
        <UDPProtocolBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct UDPProtocolBuilder {
    r#override: Patch<Override>,
    port: Option<String>,
    source_port: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl UDPProtocolBuilder {
    pub fn r#override(mut self, value: Patch<Override>) -> Self {
        self.r#override = value;
        self
    }
    pub fn port(mut self, value: String) -> Self {
        self.port = Some(value);
        self
    }
    pub fn source_port(mut self, value: Patch<String>) -> Self {
        self.source_port = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<UDPProtocol> {
        Ok(UDPProtocol {
            r#override: self.r#override,
            port: self
                .port
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            source_port: self.source_port,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for UDPProtocolBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UDPProtocolBuilder([REDACTED])")
    }
}
impl fmt::Debug for UDPProtocol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UDPProtocol([REDACTED])")
    }
}
