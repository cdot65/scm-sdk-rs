//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.mobile_agent.forwarding_profile_destinations`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profile_destinations.DestinationFqdnEntry`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DestinationFqdnEntry {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "port", default)]
    pub port: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DestinationFqdnEntry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "port"];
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
        if !self.port.is_unset() {
            map.serialize_entry("port", &self.port)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DestinationFqdnEntry {
    pub fn builder() -> DestinationFqdnEntryBuilder {
        <DestinationFqdnEntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DestinationFqdnEntryBuilder {
    name: Option<String>,
    port: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl DestinationFqdnEntryBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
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
    pub fn build(self) -> crate::Result<DestinationFqdnEntry> {
        Ok(DestinationFqdnEntry {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            port: self.port,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DestinationFqdnEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DestinationFqdnEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for DestinationFqdnEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DestinationFqdnEntry([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profile_destinations.DestinationIpEntry`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DestinationIpEntry {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "port", default)]
    pub port: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DestinationIpEntry {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "port"];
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
        if !self.port.is_unset() {
            map.serialize_entry("port", &self.port)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DestinationIpEntry {
    pub fn builder() -> DestinationIpEntryBuilder {
        <DestinationIpEntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct DestinationIpEntryBuilder {
    name: Option<String>,
    port: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl DestinationIpEntryBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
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
    pub fn build(self) -> crate::Result<DestinationIpEntry> {
        Ok(DestinationIpEntry {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            port: self.port,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for DestinationIpEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DestinationIpEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for DestinationIpEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DestinationIpEntry([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profile_destinations.ForwardingProfileDestinationBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ForwardingProfileDestinationBaseModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "fqdn", default)]
    pub fqdn: Patch<Vec<DestinationFqdnEntry>>,
    #[serde(rename = "ip_addresses", default)]
    pub ip_addresses: Patch<Vec<DestinationIpEntry>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ForwardingProfileDestinationBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["description", "fqdn", "ip_addresses", "name"];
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
        if !self.fqdn.is_unset() {
            map.serialize_entry("fqdn", &self.fqdn)?;
        }
        if !self.ip_addresses.is_unset() {
            map.serialize_entry("ip_addresses", &self.ip_addresses)?;
        }
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ForwardingProfileDestinationBaseModel {
    pub fn builder() -> ForwardingProfileDestinationBaseModelBuilder {
        <ForwardingProfileDestinationBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ForwardingProfileDestinationBaseModelBuilder {
    description: Patch<String>,
    fqdn: Patch<Vec<DestinationFqdnEntry>>,
    ip_addresses: Patch<Vec<DestinationIpEntry>>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ForwardingProfileDestinationBaseModelBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn fqdn(mut self, value: Patch<Vec<DestinationFqdnEntry>>) -> Self {
        self.fqdn = value;
        self
    }
    pub fn ip_addresses(mut self, value: Patch<Vec<DestinationIpEntry>>) -> Self {
        self.ip_addresses = value;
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
    pub fn build(self) -> crate::Result<ForwardingProfileDestinationBaseModel> {
        Ok(ForwardingProfileDestinationBaseModel {
            description: self.description,
            fqdn: self.fqdn,
            ip_addresses: self.ip_addresses,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ForwardingProfileDestinationBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileDestinationBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ForwardingProfileDestinationBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileDestinationBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profile_destinations.ForwardingProfileDestinationCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ForwardingProfileDestinationCreateModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "fqdn", default)]
    pub fqdn: Patch<Vec<DestinationFqdnEntry>>,
    #[serde(rename = "ip_addresses", default)]
    pub ip_addresses: Patch<Vec<DestinationIpEntry>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ForwardingProfileDestinationCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["description", "fqdn", "ip_addresses", "name"];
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
        if !self.fqdn.is_unset() {
            map.serialize_entry("fqdn", &self.fqdn)?;
        }
        if !self.ip_addresses.is_unset() {
            map.serialize_entry("ip_addresses", &self.ip_addresses)?;
        }
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ForwardingProfileDestinationCreateModel {
    pub fn builder() -> ForwardingProfileDestinationCreateModelBuilder {
        <ForwardingProfileDestinationCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ForwardingProfileDestinationCreateModelBuilder {
    description: Patch<String>,
    fqdn: Patch<Vec<DestinationFqdnEntry>>,
    ip_addresses: Patch<Vec<DestinationIpEntry>>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ForwardingProfileDestinationCreateModelBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn fqdn(mut self, value: Patch<Vec<DestinationFqdnEntry>>) -> Self {
        self.fqdn = value;
        self
    }
    pub fn ip_addresses(mut self, value: Patch<Vec<DestinationIpEntry>>) -> Self {
        self.ip_addresses = value;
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
    pub fn build(self) -> crate::Result<ForwardingProfileDestinationCreateModel> {
        Ok(ForwardingProfileDestinationCreateModel {
            description: self.description,
            fqdn: self.fqdn,
            ip_addresses: self.ip_addresses,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ForwardingProfileDestinationCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileDestinationCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ForwardingProfileDestinationCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileDestinationCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profile_destinations.ForwardingProfileDestinationResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ForwardingProfileDestinationResponseModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "fqdn", default)]
    pub fqdn: Patch<Vec<DestinationFqdnEntry>>,
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "ip_addresses", default)]
    pub ip_addresses: Patch<Vec<DestinationIpEntry>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ForwardingProfileDestinationResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["description", "fqdn", "id", "ip_addresses", "name"];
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
        if !self.fqdn.is_unset() {
            map.serialize_entry("fqdn", &self.fqdn)?;
        }
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.ip_addresses.is_unset() {
            map.serialize_entry("ip_addresses", &self.ip_addresses)?;
        }
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ForwardingProfileDestinationResponseModel {
    pub fn builder() -> ForwardingProfileDestinationResponseModelBuilder {
        <ForwardingProfileDestinationResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ForwardingProfileDestinationResponseModelBuilder {
    description: Patch<String>,
    fqdn: Patch<Vec<DestinationFqdnEntry>>,
    id: Patch<String>,
    ip_addresses: Patch<Vec<DestinationIpEntry>>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ForwardingProfileDestinationResponseModelBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn fqdn(mut self, value: Patch<Vec<DestinationFqdnEntry>>) -> Self {
        self.fqdn = value;
        self
    }
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
        self
    }
    pub fn ip_addresses(mut self, value: Patch<Vec<DestinationIpEntry>>) -> Self {
        self.ip_addresses = value;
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
    pub fn build(self) -> crate::Result<ForwardingProfileDestinationResponseModel> {
        Ok(ForwardingProfileDestinationResponseModel {
            description: self.description,
            fqdn: self.fqdn,
            id: self.id,
            ip_addresses: self.ip_addresses,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ForwardingProfileDestinationResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileDestinationResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ForwardingProfileDestinationResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileDestinationResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profile_destinations.ForwardingProfileDestinationUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ForwardingProfileDestinationUpdateModel {
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "fqdn", default)]
    pub fqdn: Patch<Vec<DestinationFqdnEntry>>,
    #[serde(rename = "id", default)]
    pub id: Patch<String>,
    #[serde(rename = "ip_addresses", default)]
    pub ip_addresses: Patch<Vec<DestinationIpEntry>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ForwardingProfileDestinationUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["description", "fqdn", "id", "ip_addresses", "name"];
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
        if !self.fqdn.is_unset() {
            map.serialize_entry("fqdn", &self.fqdn)?;
        }
        if !self.id.is_unset() {
            map.serialize_entry("id", &self.id)?;
        }
        if !self.ip_addresses.is_unset() {
            map.serialize_entry("ip_addresses", &self.ip_addresses)?;
        }
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ForwardingProfileDestinationUpdateModel {
    pub fn builder() -> ForwardingProfileDestinationUpdateModelBuilder {
        <ForwardingProfileDestinationUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ForwardingProfileDestinationUpdateModelBuilder {
    description: Patch<String>,
    fqdn: Patch<Vec<DestinationFqdnEntry>>,
    id: Patch<String>,
    ip_addresses: Patch<Vec<DestinationIpEntry>>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ForwardingProfileDestinationUpdateModelBuilder {
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn fqdn(mut self, value: Patch<Vec<DestinationFqdnEntry>>) -> Self {
        self.fqdn = value;
        self
    }
    pub fn id(mut self, value: Patch<String>) -> Self {
        self.id = value;
        self
    }
    pub fn ip_addresses(mut self, value: Patch<Vec<DestinationIpEntry>>) -> Self {
        self.ip_addresses = value;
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
    pub fn build(self) -> crate::Result<ForwardingProfileDestinationUpdateModel> {
        Ok(ForwardingProfileDestinationUpdateModel {
            description: self.description,
            fqdn: self.fqdn,
            id: self.id,
            ip_addresses: self.ip_addresses,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ForwardingProfileDestinationUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileDestinationUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ForwardingProfileDestinationUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileDestinationUpdateModel([REDACTED])")
    }
}
