//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.network.tunnel_interface`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.tunnel_interface.StaticIpEntry`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct StaticIpEntry {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for StaticIpEntry {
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
impl StaticIpEntry {
    pub fn builder() -> StaticIpEntryBuilder {
        <StaticIpEntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct StaticIpEntryBuilder {
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl StaticIpEntryBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<StaticIpEntry> {
        Ok(StaticIpEntry {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for StaticIpEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StaticIpEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for StaticIpEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("StaticIpEntry([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.tunnel_interface.TunnelInterfaceBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TunnelInterfaceBaseModel {
    #[serde(rename = "comment", default)]
    pub comment: Patch<String>,
    #[serde(rename = "default_value", default)]
    pub default_value: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "interface_management_profile", default)]
    pub interface_management_profile: Patch<String>,
    #[serde(rename = "ip", default)]
    pub ip: Patch<Vec<StaticIpEntry>>,
    #[serde(rename = "mtu", default)]
    pub mtu: Patch<i64>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TunnelInterfaceBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "comment",
            "default_value",
            "device",
            "folder",
            "interface_management_profile",
            "ip",
            "mtu",
            "name",
            "snippet",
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
        if !self.comment.is_unset() {
            map.serialize_entry("comment", &self.comment)?;
        }
        if !self.default_value.is_unset() {
            map.serialize_entry("default_value", &self.default_value)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.interface_management_profile.is_unset() {
            map.serialize_entry(
                "interface_management_profile",
                &self.interface_management_profile,
            )?;
        }
        if !self.ip.is_unset() {
            map.serialize_entry("ip", &self.ip)?;
        }
        if !self.mtu.is_unset() {
            map.serialize_entry("mtu", &self.mtu)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TunnelInterfaceBaseModel {
    pub fn builder() -> TunnelInterfaceBaseModelBuilder {
        <TunnelInterfaceBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct TunnelInterfaceBaseModelBuilder {
    comment: Patch<String>,
    default_value: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    interface_management_profile: Patch<String>,
    ip: Patch<Vec<StaticIpEntry>>,
    mtu: Patch<i64>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl TunnelInterfaceBaseModelBuilder {
    pub fn comment(mut self, value: Patch<String>) -> Self {
        self.comment = value;
        self
    }
    pub fn default_value(mut self, value: Patch<String>) -> Self {
        self.default_value = value;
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
    pub fn interface_management_profile(mut self, value: Patch<String>) -> Self {
        self.interface_management_profile = value;
        self
    }
    pub fn ip(mut self, value: Patch<Vec<StaticIpEntry>>) -> Self {
        self.ip = value;
        self
    }
    pub fn mtu(mut self, value: Patch<i64>) -> Self {
        self.mtu = value;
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
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TunnelInterfaceBaseModel> {
        Ok(TunnelInterfaceBaseModel {
            comment: self.comment,
            default_value: self.default_value,
            device: self.device,
            folder: self.folder,
            interface_management_profile: self.interface_management_profile,
            ip: self.ip,
            mtu: self.mtu,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for TunnelInterfaceBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TunnelInterfaceBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for TunnelInterfaceBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TunnelInterfaceBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.tunnel_interface.TunnelInterfaceCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TunnelInterfaceCreateModel {
    #[serde(rename = "comment", default)]
    pub comment: Patch<String>,
    #[serde(rename = "default_value", default)]
    pub default_value: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "interface_management_profile", default)]
    pub interface_management_profile: Patch<String>,
    #[serde(rename = "ip", default)]
    pub ip: Patch<Vec<StaticIpEntry>>,
    #[serde(rename = "mtu", default)]
    pub mtu: Patch<i64>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TunnelInterfaceCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "comment",
            "default_value",
            "device",
            "folder",
            "interface_management_profile",
            "ip",
            "mtu",
            "name",
            "snippet",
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
        if !self.comment.is_unset() {
            map.serialize_entry("comment", &self.comment)?;
        }
        if !self.default_value.is_unset() {
            map.serialize_entry("default_value", &self.default_value)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.interface_management_profile.is_unset() {
            map.serialize_entry(
                "interface_management_profile",
                &self.interface_management_profile,
            )?;
        }
        if !self.ip.is_unset() {
            map.serialize_entry("ip", &self.ip)?;
        }
        if !self.mtu.is_unset() {
            map.serialize_entry("mtu", &self.mtu)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TunnelInterfaceCreateModel {
    pub fn builder() -> TunnelInterfaceCreateModelBuilder {
        <TunnelInterfaceCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct TunnelInterfaceCreateModelBuilder {
    comment: Patch<String>,
    default_value: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    interface_management_profile: Patch<String>,
    ip: Patch<Vec<StaticIpEntry>>,
    mtu: Patch<i64>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl TunnelInterfaceCreateModelBuilder {
    pub fn comment(mut self, value: Patch<String>) -> Self {
        self.comment = value;
        self
    }
    pub fn default_value(mut self, value: Patch<String>) -> Self {
        self.default_value = value;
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
    pub fn interface_management_profile(mut self, value: Patch<String>) -> Self {
        self.interface_management_profile = value;
        self
    }
    pub fn ip(mut self, value: Patch<Vec<StaticIpEntry>>) -> Self {
        self.ip = value;
        self
    }
    pub fn mtu(mut self, value: Patch<i64>) -> Self {
        self.mtu = value;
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
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TunnelInterfaceCreateModel> {
        Ok(TunnelInterfaceCreateModel {
            comment: self.comment,
            default_value: self.default_value,
            device: self.device,
            folder: self.folder,
            interface_management_profile: self.interface_management_profile,
            ip: self.ip,
            mtu: self.mtu,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for TunnelInterfaceCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TunnelInterfaceCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for TunnelInterfaceCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TunnelInterfaceCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.tunnel_interface.TunnelInterfaceResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TunnelInterfaceResponseModel {
    #[serde(rename = "comment", default)]
    pub comment: Patch<String>,
    #[serde(rename = "default_value", default)]
    pub default_value: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "interface_management_profile", default)]
    pub interface_management_profile: Patch<String>,
    #[serde(rename = "ip", default)]
    pub ip: Patch<Vec<StaticIpEntry>>,
    #[serde(rename = "mtu", default)]
    pub mtu: Patch<i64>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TunnelInterfaceResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "comment",
            "default_value",
            "device",
            "folder",
            "id",
            "interface_management_profile",
            "ip",
            "mtu",
            "name",
            "snippet",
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
        if !self.comment.is_unset() {
            map.serialize_entry("comment", &self.comment)?;
        }
        if !self.default_value.is_unset() {
            map.serialize_entry("default_value", &self.default_value)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.interface_management_profile.is_unset() {
            map.serialize_entry(
                "interface_management_profile",
                &self.interface_management_profile,
            )?;
        }
        if !self.ip.is_unset() {
            map.serialize_entry("ip", &self.ip)?;
        }
        if !self.mtu.is_unset() {
            map.serialize_entry("mtu", &self.mtu)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TunnelInterfaceResponseModel {
    pub fn builder() -> TunnelInterfaceResponseModelBuilder {
        <TunnelInterfaceResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct TunnelInterfaceResponseModelBuilder {
    comment: Patch<String>,
    default_value: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    interface_management_profile: Patch<String>,
    ip: Patch<Vec<StaticIpEntry>>,
    mtu: Patch<i64>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl TunnelInterfaceResponseModelBuilder {
    pub fn comment(mut self, value: Patch<String>) -> Self {
        self.comment = value;
        self
    }
    pub fn default_value(mut self, value: Patch<String>) -> Self {
        self.default_value = value;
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
    pub fn interface_management_profile(mut self, value: Patch<String>) -> Self {
        self.interface_management_profile = value;
        self
    }
    pub fn ip(mut self, value: Patch<Vec<StaticIpEntry>>) -> Self {
        self.ip = value;
        self
    }
    pub fn mtu(mut self, value: Patch<i64>) -> Self {
        self.mtu = value;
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
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TunnelInterfaceResponseModel> {
        Ok(TunnelInterfaceResponseModel {
            comment: self.comment,
            default_value: self.default_value,
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            interface_management_profile: self.interface_management_profile,
            ip: self.ip,
            mtu: self.mtu,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for TunnelInterfaceResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TunnelInterfaceResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for TunnelInterfaceResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TunnelInterfaceResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.tunnel_interface.TunnelInterfaceUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct TunnelInterfaceUpdateModel {
    #[serde(rename = "comment", default)]
    pub comment: Patch<String>,
    #[serde(rename = "default_value", default)]
    pub default_value: Patch<String>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "interface_management_profile", default)]
    pub interface_management_profile: Patch<String>,
    #[serde(rename = "ip", default)]
    pub ip: Patch<Vec<StaticIpEntry>>,
    #[serde(rename = "mtu", default)]
    pub mtu: Patch<i64>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for TunnelInterfaceUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "comment",
            "default_value",
            "device",
            "folder",
            "id",
            "interface_management_profile",
            "ip",
            "mtu",
            "name",
            "snippet",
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
        if !self.comment.is_unset() {
            map.serialize_entry("comment", &self.comment)?;
        }
        if !self.default_value.is_unset() {
            map.serialize_entry("default_value", &self.default_value)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.interface_management_profile.is_unset() {
            map.serialize_entry(
                "interface_management_profile",
                &self.interface_management_profile,
            )?;
        }
        if !self.ip.is_unset() {
            map.serialize_entry("ip", &self.ip)?;
        }
        if !self.mtu.is_unset() {
            map.serialize_entry("mtu", &self.mtu)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl TunnelInterfaceUpdateModel {
    pub fn builder() -> TunnelInterfaceUpdateModelBuilder {
        <TunnelInterfaceUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct TunnelInterfaceUpdateModelBuilder {
    comment: Patch<String>,
    default_value: Patch<String>,
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    interface_management_profile: Patch<String>,
    ip: Patch<Vec<StaticIpEntry>>,
    mtu: Patch<i64>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl TunnelInterfaceUpdateModelBuilder {
    pub fn comment(mut self, value: Patch<String>) -> Self {
        self.comment = value;
        self
    }
    pub fn default_value(mut self, value: Patch<String>) -> Self {
        self.default_value = value;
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
    pub fn interface_management_profile(mut self, value: Patch<String>) -> Self {
        self.interface_management_profile = value;
        self
    }
    pub fn ip(mut self, value: Patch<Vec<StaticIpEntry>>) -> Self {
        self.ip = value;
        self
    }
    pub fn mtu(mut self, value: Patch<i64>) -> Self {
        self.mtu = value;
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
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<TunnelInterfaceUpdateModel> {
        Ok(TunnelInterfaceUpdateModel {
            comment: self.comment,
            default_value: self.default_value,
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            interface_management_profile: self.interface_management_profile,
            ip: self.ip,
            mtu: self.mtu,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for TunnelInterfaceUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TunnelInterfaceUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for TunnelInterfaceUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TunnelInterfaceUpdateModel([REDACTED])")
    }
}
