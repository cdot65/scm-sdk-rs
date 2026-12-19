//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.network.ospf_auth_profile`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ospf_auth_profile.OspfAuthProfileBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OspfAuthProfileBaseModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "md5", default)]
    pub md5: Patch<Vec<OspfAuthProfileMd5Key>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "password", default)]
    pub password: Patch<String>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OspfAuthProfileBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["device", "folder", "md5", "name", "password", "snippet"];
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
        if !self.md5.is_unset() {
            map.serialize_entry("md5", &self.md5)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.password.is_unset() {
            map.serialize_entry("password", &self.password)?;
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
impl OspfAuthProfileBaseModel {
    pub fn builder() -> OspfAuthProfileBaseModelBuilder {
        <OspfAuthProfileBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct OspfAuthProfileBaseModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    md5: Patch<Vec<OspfAuthProfileMd5Key>>,
    name: Option<String>,
    password: Patch<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl OspfAuthProfileBaseModelBuilder {
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn md5(mut self, value: Patch<Vec<OspfAuthProfileMd5Key>>) -> Self {
        self.md5 = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn password(mut self, value: Patch<String>) -> Self {
        self.password = value;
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
    pub fn build(self) -> crate::Result<OspfAuthProfileBaseModel> {
        Ok(OspfAuthProfileBaseModel {
            device: self.device,
            folder: self.folder,
            md5: self.md5,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            password: self.password,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for OspfAuthProfileBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfAuthProfileBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for OspfAuthProfileBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfAuthProfileBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ospf_auth_profile.OspfAuthProfileCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OspfAuthProfileCreateModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "md5", default)]
    pub md5: Patch<Vec<OspfAuthProfileMd5Key>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "password", default)]
    pub password: Patch<String>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OspfAuthProfileCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["device", "folder", "md5", "name", "password", "snippet"];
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
        if !self.md5.is_unset() {
            map.serialize_entry("md5", &self.md5)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.password.is_unset() {
            map.serialize_entry("password", &self.password)?;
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
impl OspfAuthProfileCreateModel {
    pub fn builder() -> OspfAuthProfileCreateModelBuilder {
        <OspfAuthProfileCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct OspfAuthProfileCreateModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    md5: Patch<Vec<OspfAuthProfileMd5Key>>,
    name: Option<String>,
    password: Patch<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl OspfAuthProfileCreateModelBuilder {
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn md5(mut self, value: Patch<Vec<OspfAuthProfileMd5Key>>) -> Self {
        self.md5 = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn password(mut self, value: Patch<String>) -> Self {
        self.password = value;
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
    pub fn build(self) -> crate::Result<OspfAuthProfileCreateModel> {
        Ok(OspfAuthProfileCreateModel {
            device: self.device,
            folder: self.folder,
            md5: self.md5,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            password: self.password,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for OspfAuthProfileCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfAuthProfileCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for OspfAuthProfileCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfAuthProfileCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ospf_auth_profile.OspfAuthProfileMd5Key`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OspfAuthProfileMd5Key {
    #[serde(rename = "key", default)]
    pub key: Patch<String>,
    #[serde(rename = "name", default)]
    pub name: Patch<i64>,
    #[serde(rename = "preferred", default)]
    pub preferred: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OspfAuthProfileMd5Key {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["key", "name", "preferred"];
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
        if !self.key.is_unset() {
            map.serialize_entry("key", &self.key)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.preferred.is_unset() {
            map.serialize_entry("preferred", &self.preferred)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl OspfAuthProfileMd5Key {
    pub fn builder() -> OspfAuthProfileMd5KeyBuilder {
        <OspfAuthProfileMd5KeyBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct OspfAuthProfileMd5KeyBuilder {
    key: Patch<String>,
    name: Patch<i64>,
    preferred: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl OspfAuthProfileMd5KeyBuilder {
    pub fn key(mut self, value: Patch<String>) -> Self {
        self.key = value;
        self
    }
    pub fn name(mut self, value: Patch<i64>) -> Self {
        self.name = value;
        self
    }
    pub fn preferred(mut self, value: Patch<bool>) -> Self {
        self.preferred = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<OspfAuthProfileMd5Key> {
        Ok(OspfAuthProfileMd5Key {
            key: self.key,
            name: self.name,
            preferred: self.preferred,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for OspfAuthProfileMd5KeyBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfAuthProfileMd5KeyBuilder([REDACTED])")
    }
}
impl fmt::Debug for OspfAuthProfileMd5Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfAuthProfileMd5Key([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ospf_auth_profile.OspfAuthProfileMd5KeyResponse`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OspfAuthProfileMd5KeyResponse {
    #[serde(rename = "key", default)]
    pub key: Patch<String>,
    #[serde(rename = "name", default)]
    pub name: Patch<i64>,
    #[serde(rename = "preferred", default)]
    pub preferred: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OspfAuthProfileMd5KeyResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["key", "name", "preferred"];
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
        if !self.key.is_unset() {
            map.serialize_entry("key", &self.key)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.preferred.is_unset() {
            map.serialize_entry("preferred", &self.preferred)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl OspfAuthProfileMd5KeyResponse {
    pub fn builder() -> OspfAuthProfileMd5KeyResponseBuilder {
        <OspfAuthProfileMd5KeyResponseBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct OspfAuthProfileMd5KeyResponseBuilder {
    key: Patch<String>,
    name: Patch<i64>,
    preferred: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl OspfAuthProfileMd5KeyResponseBuilder {
    pub fn key(mut self, value: Patch<String>) -> Self {
        self.key = value;
        self
    }
    pub fn name(mut self, value: Patch<i64>) -> Self {
        self.name = value;
        self
    }
    pub fn preferred(mut self, value: Patch<bool>) -> Self {
        self.preferred = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<OspfAuthProfileMd5KeyResponse> {
        Ok(OspfAuthProfileMd5KeyResponse {
            key: self.key,
            name: self.name,
            preferred: self.preferred,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for OspfAuthProfileMd5KeyResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfAuthProfileMd5KeyResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for OspfAuthProfileMd5KeyResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfAuthProfileMd5KeyResponse([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ospf_auth_profile.OspfAuthProfileResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OspfAuthProfileResponseModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "md5", default)]
    pub md5: Patch<Vec<OspfAuthProfileMd5KeyResponse>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "password", default)]
    pub password: Patch<String>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OspfAuthProfileResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "device", "folder", "id", "md5", "name", "password", "snippet",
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
        if !self.md5.is_unset() {
            map.serialize_entry("md5", &self.md5)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.password.is_unset() {
            map.serialize_entry("password", &self.password)?;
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
impl OspfAuthProfileResponseModel {
    pub fn builder() -> OspfAuthProfileResponseModelBuilder {
        <OspfAuthProfileResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct OspfAuthProfileResponseModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    md5: Patch<Vec<OspfAuthProfileMd5KeyResponse>>,
    name: Option<String>,
    password: Patch<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl OspfAuthProfileResponseModelBuilder {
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
    pub fn md5(mut self, value: Patch<Vec<OspfAuthProfileMd5KeyResponse>>) -> Self {
        self.md5 = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn password(mut self, value: Patch<String>) -> Self {
        self.password = value;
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
    pub fn build(self) -> crate::Result<OspfAuthProfileResponseModel> {
        Ok(OspfAuthProfileResponseModel {
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            md5: self.md5,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            password: self.password,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for OspfAuthProfileResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfAuthProfileResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for OspfAuthProfileResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfAuthProfileResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ospf_auth_profile.OspfAuthProfileUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OspfAuthProfileUpdateModel {
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "md5", default)]
    pub md5: Patch<Vec<OspfAuthProfileMd5Key>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "password", default)]
    pub password: Patch<String>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OspfAuthProfileUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "device", "folder", "id", "md5", "name", "password", "snippet",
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
        if !self.md5.is_unset() {
            map.serialize_entry("md5", &self.md5)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.password.is_unset() {
            map.serialize_entry("password", &self.password)?;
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
impl OspfAuthProfileUpdateModel {
    pub fn builder() -> OspfAuthProfileUpdateModelBuilder {
        <OspfAuthProfileUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct OspfAuthProfileUpdateModelBuilder {
    device: Patch<String>,
    folder: Patch<String>,
    id: Option<String>,
    md5: Patch<Vec<OspfAuthProfileMd5Key>>,
    name: Option<String>,
    password: Patch<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl OspfAuthProfileUpdateModelBuilder {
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
    pub fn md5(mut self, value: Patch<Vec<OspfAuthProfileMd5Key>>) -> Self {
        self.md5 = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn password(mut self, value: Patch<String>) -> Self {
        self.password = value;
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
    pub fn build(self) -> crate::Result<OspfAuthProfileUpdateModel> {
        Ok(OspfAuthProfileUpdateModel {
            device: self.device,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            md5: self.md5,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            password: self.password,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for OspfAuthProfileUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfAuthProfileUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for OspfAuthProfileUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OspfAuthProfileUpdateModel([REDACTED])")
    }
}
