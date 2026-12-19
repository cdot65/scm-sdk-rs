//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.deployment.internal_dns_servers`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.internal_dns_servers.InternalDnsServersBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct InternalDnsServersBaseModel {
    #[serde(rename = "domain_name")]
    pub domain_name: Vec<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "primary")]
    pub primary: String,
    #[serde(rename = "secondary", default)]
    pub secondary: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for InternalDnsServersBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["domain_name", "name", "primary", "secondary"];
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
        map.serialize_entry("domain_name", &self.domain_name)?;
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
impl InternalDnsServersBaseModel {
    pub fn builder() -> InternalDnsServersBaseModelBuilder {
        <InternalDnsServersBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct InternalDnsServersBaseModelBuilder {
    domain_name: Option<Vec<String>>,
    name: Option<String>,
    primary: Option<String>,
    secondary: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl InternalDnsServersBaseModelBuilder {
    pub fn domain_name(mut self, value: Vec<String>) -> Self {
        self.domain_name = Some(value);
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
    pub fn build(self) -> crate::Result<InternalDnsServersBaseModel> {
        Ok(InternalDnsServersBaseModel {
            domain_name: self
                .domain_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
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
impl fmt::Debug for InternalDnsServersBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InternalDnsServersBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for InternalDnsServersBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InternalDnsServersBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.internal_dns_servers.InternalDnsServersCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct InternalDnsServersCreateModel {
    #[serde(rename = "domain_name")]
    pub domain_name: Vec<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "primary")]
    pub primary: String,
    #[serde(rename = "secondary", default)]
    pub secondary: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for InternalDnsServersCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["domain_name", "name", "primary", "secondary"];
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
        map.serialize_entry("domain_name", &self.domain_name)?;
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
impl InternalDnsServersCreateModel {
    pub fn builder() -> InternalDnsServersCreateModelBuilder {
        <InternalDnsServersCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct InternalDnsServersCreateModelBuilder {
    domain_name: Option<Vec<String>>,
    name: Option<String>,
    primary: Option<String>,
    secondary: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl InternalDnsServersCreateModelBuilder {
    pub fn domain_name(mut self, value: Vec<String>) -> Self {
        self.domain_name = Some(value);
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
    pub fn build(self) -> crate::Result<InternalDnsServersCreateModel> {
        Ok(InternalDnsServersCreateModel {
            domain_name: self
                .domain_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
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
impl fmt::Debug for InternalDnsServersCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InternalDnsServersCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for InternalDnsServersCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InternalDnsServersCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.internal_dns_servers.InternalDnsServersResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct InternalDnsServersResponseModel {
    #[serde(rename = "domain_name")]
    pub domain_name: Vec<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "primary")]
    pub primary: String,
    #[serde(rename = "secondary", default)]
    pub secondary: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for InternalDnsServersResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["domain_name", "id", "name", "primary", "secondary"];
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
        map.serialize_entry("domain_name", &self.domain_name)?;
        map.serialize_entry("id", &self.id)?;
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
impl InternalDnsServersResponseModel {
    pub fn builder() -> InternalDnsServersResponseModelBuilder {
        <InternalDnsServersResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct InternalDnsServersResponseModelBuilder {
    domain_name: Option<Vec<String>>,
    id: Option<String>,
    name: Option<String>,
    primary: Option<String>,
    secondary: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl InternalDnsServersResponseModelBuilder {
    pub fn domain_name(mut self, value: Vec<String>) -> Self {
        self.domain_name = Some(value);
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
    pub fn build(self) -> crate::Result<InternalDnsServersResponseModel> {
        Ok(InternalDnsServersResponseModel {
            domain_name: self
                .domain_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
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
impl fmt::Debug for InternalDnsServersResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InternalDnsServersResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for InternalDnsServersResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InternalDnsServersResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.deployment.internal_dns_servers.InternalDnsServersUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct InternalDnsServersUpdateModel {
    #[serde(rename = "domain_name", default)]
    pub domain_name: Patch<Vec<String>>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "primary", default)]
    pub primary: Patch<String>,
    #[serde(rename = "secondary", default)]
    pub secondary: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for InternalDnsServersUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["domain_name", "id", "name", "primary", "secondary"];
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
        if !self.domain_name.is_unset() {
            map.serialize_entry("domain_name", &self.domain_name)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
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
impl InternalDnsServersUpdateModel {
    pub fn builder() -> InternalDnsServersUpdateModelBuilder {
        <InternalDnsServersUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct InternalDnsServersUpdateModelBuilder {
    domain_name: Patch<Vec<String>>,
    id: Option<String>,
    name: Patch<String>,
    primary: Patch<String>,
    secondary: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl InternalDnsServersUpdateModelBuilder {
    pub fn domain_name(mut self, value: Patch<Vec<String>>) -> Self {
        self.domain_name = value;
        self
    }
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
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
    pub fn build(self) -> crate::Result<InternalDnsServersUpdateModel> {
        Ok(InternalDnsServersUpdateModel {
            domain_name: self.domain_name,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self.name,
            primary: self.primary,
            secondary: self.secondary,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for InternalDnsServersUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InternalDnsServersUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for InternalDnsServersUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InternalDnsServersUpdateModel([REDACTED])")
    }
}
