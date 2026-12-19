//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.network.ike_crypto_profile`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_crypto_profile.DHGroup`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DHGroup {
    Group1,
    Group2,
    Group5,
    Group14,
    Group19,
    Group20,
    Unknown(String),
}
impl DHGroup {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Group1 => "group1",
            Self::Group2 => "group2",
            Self::Group5 => "group5",
            Self::Group14 => "group14",
            Self::Group19 => "group19",
            Self::Group20 => "group20",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for DHGroup {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DHGroup {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "group1" => Self::Group1,
            "group2" => Self::Group2,
            "group5" => Self::Group5,
            "group14" => Self::Group14,
            "group19" => Self::Group19,
            "group20" => Self::Group20,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DHGroup {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DHGroup([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_crypto_profile.EncryptionAlgorithm`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum EncryptionAlgorithm {
    Des,
    V3des,
    Aes128Cbc,
    Aes192Cbc,
    Aes256Cbc,
    Aes128Gcm,
    Aes256Gcm,
    Unknown(String),
}
impl EncryptionAlgorithm {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Des => "des",
            Self::V3des => "3des",
            Self::Aes128Cbc => "aes-128-cbc",
            Self::Aes192Cbc => "aes-192-cbc",
            Self::Aes256Cbc => "aes-256-cbc",
            Self::Aes128Gcm => "aes-128-gcm",
            Self::Aes256Gcm => "aes-256-gcm",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for EncryptionAlgorithm {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for EncryptionAlgorithm {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "des" => Self::Des,
            "3des" => Self::V3des,
            "aes-128-cbc" => Self::Aes128Cbc,
            "aes-192-cbc" => Self::Aes192Cbc,
            "aes-256-cbc" => Self::Aes256Cbc,
            "aes-128-gcm" => Self::Aes128Gcm,
            "aes-256-gcm" => Self::Aes256Gcm,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for EncryptionAlgorithm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EncryptionAlgorithm([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_crypto_profile.HashAlgorithm`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum HashAlgorithm {
    Md5,
    Sha1,
    Sha256,
    Sha384,
    Sha512,
    NonAuth,
    Unknown(String),
}
impl HashAlgorithm {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Md5 => "md5",
            Self::Sha1 => "sha1",
            Self::Sha256 => "sha256",
            Self::Sha384 => "sha384",
            Self::Sha512 => "sha512",
            Self::NonAuth => "non-auth",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for HashAlgorithm {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for HashAlgorithm {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "md5" => Self::Md5,
            "sha1" => Self::Sha1,
            "sha256" => Self::Sha256,
            "sha384" => Self::Sha384,
            "sha512" => Self::Sha512,
            "non-auth" => Self::NonAuth,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for HashAlgorithm {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HashAlgorithm([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_crypto_profile.IKECryptoProfileBaseModel.lifetime`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum IKECryptoProfileBaseModelLifetime {
    LifetimeSeconds(LifetimeSeconds),
    LifetimeMinutes(LifetimeMinutes),
    LifetimeHours(LifetimeHours),
    LifetimeDays(LifetimeDays),
    Unknown(JsonValue),
}
impl fmt::Debug for IKECryptoProfileBaseModelLifetime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IKECryptoProfileBaseModelLifetime([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_crypto_profile.IKECryptoProfileBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IKECryptoProfileBaseModel {
    #[serde(rename = "authentication_multiple", default)]
    pub authentication_multiple: Patch<i64>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "dh_group")]
    pub dh_group: Vec<DHGroup>,
    #[serde(rename = "encryption")]
    pub encryption: Vec<EncryptionAlgorithm>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "hash")]
    pub hash: Vec<HashAlgorithm>,
    #[serde(rename = "lifetime", default)]
    pub lifetime: Patch<IKECryptoProfileBaseModelLifetime>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IKECryptoProfileBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "authentication_multiple",
            "device",
            "dh_group",
            "encryption",
            "folder",
            "hash",
            "lifetime",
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
        if !self.authentication_multiple.is_unset() {
            map.serialize_entry("authentication_multiple", &self.authentication_multiple)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        map.serialize_entry("dh_group", &self.dh_group)?;
        map.serialize_entry("encryption", &self.encryption)?;
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("hash", &self.hash)?;
        if !self.lifetime.is_unset() {
            map.serialize_entry("lifetime", &self.lifetime)?;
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
impl IKECryptoProfileBaseModel {
    pub fn builder() -> IKECryptoProfileBaseModelBuilder {
        <IKECryptoProfileBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct IKECryptoProfileBaseModelBuilder {
    authentication_multiple: Patch<i64>,
    device: Patch<String>,
    dh_group: Option<Vec<DHGroup>>,
    encryption: Option<Vec<EncryptionAlgorithm>>,
    folder: Patch<String>,
    hash: Option<Vec<HashAlgorithm>>,
    lifetime: Patch<IKECryptoProfileBaseModelLifetime>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl IKECryptoProfileBaseModelBuilder {
    pub fn authentication_multiple(mut self, value: Patch<i64>) -> Self {
        self.authentication_multiple = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn dh_group(mut self, value: Vec<DHGroup>) -> Self {
        self.dh_group = Some(value);
        self
    }
    pub fn encryption(mut self, value: Vec<EncryptionAlgorithm>) -> Self {
        self.encryption = Some(value);
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn hash(mut self, value: Vec<HashAlgorithm>) -> Self {
        self.hash = Some(value);
        self
    }
    pub fn lifetime(mut self, value: Patch<IKECryptoProfileBaseModelLifetime>) -> Self {
        self.lifetime = value;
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
    pub fn build(self) -> crate::Result<IKECryptoProfileBaseModel> {
        Ok(IKECryptoProfileBaseModel {
            authentication_multiple: self.authentication_multiple,
            device: self.device,
            dh_group: self
                .dh_group
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            encryption: self
                .encryption
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            folder: self.folder,
            hash: self
                .hash
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            lifetime: self.lifetime,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for IKECryptoProfileBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IKECryptoProfileBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for IKECryptoProfileBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IKECryptoProfileBaseModel([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_crypto_profile.IKECryptoProfileCreateModel.lifetime`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum IKECryptoProfileCreateModelLifetime {
    LifetimeSeconds(LifetimeSeconds),
    LifetimeMinutes(LifetimeMinutes),
    LifetimeHours(LifetimeHours),
    LifetimeDays(LifetimeDays),
    Unknown(JsonValue),
}
impl fmt::Debug for IKECryptoProfileCreateModelLifetime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IKECryptoProfileCreateModelLifetime([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_crypto_profile.IKECryptoProfileCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IKECryptoProfileCreateModel {
    #[serde(rename = "authentication_multiple", default)]
    pub authentication_multiple: Patch<i64>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "dh_group")]
    pub dh_group: Vec<DHGroup>,
    #[serde(rename = "encryption")]
    pub encryption: Vec<EncryptionAlgorithm>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "hash")]
    pub hash: Vec<HashAlgorithm>,
    #[serde(rename = "lifetime", default)]
    pub lifetime: Patch<IKECryptoProfileCreateModelLifetime>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IKECryptoProfileCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "authentication_multiple",
            "device",
            "dh_group",
            "encryption",
            "folder",
            "hash",
            "lifetime",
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
        if !self.authentication_multiple.is_unset() {
            map.serialize_entry("authentication_multiple", &self.authentication_multiple)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        map.serialize_entry("dh_group", &self.dh_group)?;
        map.serialize_entry("encryption", &self.encryption)?;
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("hash", &self.hash)?;
        if !self.lifetime.is_unset() {
            map.serialize_entry("lifetime", &self.lifetime)?;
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
impl IKECryptoProfileCreateModel {
    pub fn builder() -> IKECryptoProfileCreateModelBuilder {
        <IKECryptoProfileCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct IKECryptoProfileCreateModelBuilder {
    authentication_multiple: Patch<i64>,
    device: Patch<String>,
    dh_group: Option<Vec<DHGroup>>,
    encryption: Option<Vec<EncryptionAlgorithm>>,
    folder: Patch<String>,
    hash: Option<Vec<HashAlgorithm>>,
    lifetime: Patch<IKECryptoProfileCreateModelLifetime>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl IKECryptoProfileCreateModelBuilder {
    pub fn authentication_multiple(mut self, value: Patch<i64>) -> Self {
        self.authentication_multiple = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn dh_group(mut self, value: Vec<DHGroup>) -> Self {
        self.dh_group = Some(value);
        self
    }
    pub fn encryption(mut self, value: Vec<EncryptionAlgorithm>) -> Self {
        self.encryption = Some(value);
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn hash(mut self, value: Vec<HashAlgorithm>) -> Self {
        self.hash = Some(value);
        self
    }
    pub fn lifetime(mut self, value: Patch<IKECryptoProfileCreateModelLifetime>) -> Self {
        self.lifetime = value;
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
    pub fn build(self) -> crate::Result<IKECryptoProfileCreateModel> {
        Ok(IKECryptoProfileCreateModel {
            authentication_multiple: self.authentication_multiple,
            device: self.device,
            dh_group: self
                .dh_group
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            encryption: self
                .encryption
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            folder: self.folder,
            hash: self
                .hash
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            lifetime: self.lifetime,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for IKECryptoProfileCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IKECryptoProfileCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for IKECryptoProfileCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IKECryptoProfileCreateModel([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_crypto_profile.IKECryptoProfileResponseModel.lifetime`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum IKECryptoProfileResponseModelLifetime {
    LifetimeSeconds(LifetimeSeconds),
    LifetimeMinutes(LifetimeMinutes),
    LifetimeHours(LifetimeHours),
    LifetimeDays(LifetimeDays),
    Unknown(JsonValue),
}
impl fmt::Debug for IKECryptoProfileResponseModelLifetime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IKECryptoProfileResponseModelLifetime([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_crypto_profile.IKECryptoProfileResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IKECryptoProfileResponseModel {
    #[serde(rename = "authentication_multiple", default)]
    pub authentication_multiple: Patch<i64>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "dh_group")]
    pub dh_group: Vec<DHGroup>,
    #[serde(rename = "encryption")]
    pub encryption: Vec<EncryptionAlgorithm>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "hash")]
    pub hash: Vec<HashAlgorithm>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "lifetime", default)]
    pub lifetime: Patch<IKECryptoProfileResponseModelLifetime>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IKECryptoProfileResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "authentication_multiple",
            "device",
            "dh_group",
            "encryption",
            "folder",
            "hash",
            "id",
            "lifetime",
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
        if !self.authentication_multiple.is_unset() {
            map.serialize_entry("authentication_multiple", &self.authentication_multiple)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        map.serialize_entry("dh_group", &self.dh_group)?;
        map.serialize_entry("encryption", &self.encryption)?;
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("hash", &self.hash)?;
        map.serialize_entry("id", &self.id)?;
        if !self.lifetime.is_unset() {
            map.serialize_entry("lifetime", &self.lifetime)?;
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
impl IKECryptoProfileResponseModel {
    pub fn builder() -> IKECryptoProfileResponseModelBuilder {
        <IKECryptoProfileResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct IKECryptoProfileResponseModelBuilder {
    authentication_multiple: Patch<i64>,
    device: Patch<String>,
    dh_group: Option<Vec<DHGroup>>,
    encryption: Option<Vec<EncryptionAlgorithm>>,
    folder: Patch<String>,
    hash: Option<Vec<HashAlgorithm>>,
    id: Option<String>,
    lifetime: Patch<IKECryptoProfileResponseModelLifetime>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl IKECryptoProfileResponseModelBuilder {
    pub fn authentication_multiple(mut self, value: Patch<i64>) -> Self {
        self.authentication_multiple = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn dh_group(mut self, value: Vec<DHGroup>) -> Self {
        self.dh_group = Some(value);
        self
    }
    pub fn encryption(mut self, value: Vec<EncryptionAlgorithm>) -> Self {
        self.encryption = Some(value);
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn hash(mut self, value: Vec<HashAlgorithm>) -> Self {
        self.hash = Some(value);
        self
    }
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn lifetime(mut self, value: Patch<IKECryptoProfileResponseModelLifetime>) -> Self {
        self.lifetime = value;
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
    pub fn build(self) -> crate::Result<IKECryptoProfileResponseModel> {
        Ok(IKECryptoProfileResponseModel {
            authentication_multiple: self.authentication_multiple,
            device: self.device,
            dh_group: self
                .dh_group
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            encryption: self
                .encryption
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            folder: self.folder,
            hash: self
                .hash
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            lifetime: self.lifetime,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for IKECryptoProfileResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IKECryptoProfileResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for IKECryptoProfileResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IKECryptoProfileResponseModel([REDACTED])")
    }
}

/// Native typed union derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_crypto_profile.IKECryptoProfileUpdateModel.lifetime`).
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum IKECryptoProfileUpdateModelLifetime {
    LifetimeSeconds(LifetimeSeconds),
    LifetimeMinutes(LifetimeMinutes),
    LifetimeHours(LifetimeHours),
    LifetimeDays(LifetimeDays),
    Unknown(JsonValue),
}
impl fmt::Debug for IKECryptoProfileUpdateModelLifetime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IKECryptoProfileUpdateModelLifetime([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_crypto_profile.IKECryptoProfileUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IKECryptoProfileUpdateModel {
    #[serde(rename = "authentication_multiple", default)]
    pub authentication_multiple: Patch<i64>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "dh_group")]
    pub dh_group: Vec<DHGroup>,
    #[serde(rename = "encryption")]
    pub encryption: Vec<EncryptionAlgorithm>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "hash")]
    pub hash: Vec<HashAlgorithm>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "lifetime", default)]
    pub lifetime: Patch<IKECryptoProfileUpdateModelLifetime>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IKECryptoProfileUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "authentication_multiple",
            "device",
            "dh_group",
            "encryption",
            "folder",
            "hash",
            "id",
            "lifetime",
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
        if !self.authentication_multiple.is_unset() {
            map.serialize_entry("authentication_multiple", &self.authentication_multiple)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        map.serialize_entry("dh_group", &self.dh_group)?;
        map.serialize_entry("encryption", &self.encryption)?;
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("hash", &self.hash)?;
        map.serialize_entry("id", &self.id)?;
        if !self.lifetime.is_unset() {
            map.serialize_entry("lifetime", &self.lifetime)?;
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
impl IKECryptoProfileUpdateModel {
    pub fn builder() -> IKECryptoProfileUpdateModelBuilder {
        <IKECryptoProfileUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct IKECryptoProfileUpdateModelBuilder {
    authentication_multiple: Patch<i64>,
    device: Patch<String>,
    dh_group: Option<Vec<DHGroup>>,
    encryption: Option<Vec<EncryptionAlgorithm>>,
    folder: Patch<String>,
    hash: Option<Vec<HashAlgorithm>>,
    id: Option<String>,
    lifetime: Patch<IKECryptoProfileUpdateModelLifetime>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl IKECryptoProfileUpdateModelBuilder {
    pub fn authentication_multiple(mut self, value: Patch<i64>) -> Self {
        self.authentication_multiple = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn dh_group(mut self, value: Vec<DHGroup>) -> Self {
        self.dh_group = Some(value);
        self
    }
    pub fn encryption(mut self, value: Vec<EncryptionAlgorithm>) -> Self {
        self.encryption = Some(value);
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn hash(mut self, value: Vec<HashAlgorithm>) -> Self {
        self.hash = Some(value);
        self
    }
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn lifetime(mut self, value: Patch<IKECryptoProfileUpdateModelLifetime>) -> Self {
        self.lifetime = value;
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
    pub fn build(self) -> crate::Result<IKECryptoProfileUpdateModel> {
        Ok(IKECryptoProfileUpdateModel {
            authentication_multiple: self.authentication_multiple,
            device: self.device,
            dh_group: self
                .dh_group
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            encryption: self
                .encryption
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            folder: self.folder,
            hash: self
                .hash
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            lifetime: self.lifetime,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for IKECryptoProfileUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IKECryptoProfileUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for IKECryptoProfileUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IKECryptoProfileUpdateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_crypto_profile.LifetimeDays`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LifetimeDays {
    #[serde(rename = "days")]
    pub days: i64,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LifetimeDays {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["days"];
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
        map.serialize_entry("days", &self.days)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LifetimeDays {
    pub fn builder() -> LifetimeDaysBuilder {
        <LifetimeDaysBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct LifetimeDaysBuilder {
    days: Option<i64>,
    extensions: Extensions<JsonValue>,
}
impl LifetimeDaysBuilder {
    pub fn days(mut self, value: i64) -> Self {
        self.days = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LifetimeDays> {
        Ok(LifetimeDays {
            days: self
                .days
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for LifetimeDaysBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LifetimeDaysBuilder([REDACTED])")
    }
}
impl fmt::Debug for LifetimeDays {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LifetimeDays([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_crypto_profile.LifetimeHours`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LifetimeHours {
    #[serde(rename = "hours")]
    pub hours: i64,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LifetimeHours {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["hours"];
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
        map.serialize_entry("hours", &self.hours)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LifetimeHours {
    pub fn builder() -> LifetimeHoursBuilder {
        <LifetimeHoursBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct LifetimeHoursBuilder {
    hours: Option<i64>,
    extensions: Extensions<JsonValue>,
}
impl LifetimeHoursBuilder {
    pub fn hours(mut self, value: i64) -> Self {
        self.hours = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LifetimeHours> {
        Ok(LifetimeHours {
            hours: self
                .hours
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for LifetimeHoursBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LifetimeHoursBuilder([REDACTED])")
    }
}
impl fmt::Debug for LifetimeHours {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LifetimeHours([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_crypto_profile.LifetimeMinutes`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LifetimeMinutes {
    #[serde(rename = "minutes")]
    pub minutes: i64,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LifetimeMinutes {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["minutes"];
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
        map.serialize_entry("minutes", &self.minutes)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LifetimeMinutes {
    pub fn builder() -> LifetimeMinutesBuilder {
        <LifetimeMinutesBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct LifetimeMinutesBuilder {
    minutes: Option<i64>,
    extensions: Extensions<JsonValue>,
}
impl LifetimeMinutesBuilder {
    pub fn minutes(mut self, value: i64) -> Self {
        self.minutes = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LifetimeMinutes> {
        Ok(LifetimeMinutes {
            minutes: self
                .minutes
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for LifetimeMinutesBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LifetimeMinutesBuilder([REDACTED])")
    }
}
impl fmt::Debug for LifetimeMinutes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LifetimeMinutes([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ike_crypto_profile.LifetimeSeconds`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LifetimeSeconds {
    #[serde(rename = "seconds")]
    pub seconds: i64,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LifetimeSeconds {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["seconds"];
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
        map.serialize_entry("seconds", &self.seconds)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LifetimeSeconds {
    pub fn builder() -> LifetimeSecondsBuilder {
        <LifetimeSecondsBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct LifetimeSecondsBuilder {
    seconds: Option<i64>,
    extensions: Extensions<JsonValue>,
}
impl LifetimeSecondsBuilder {
    pub fn seconds(mut self, value: i64) -> Self {
        self.seconds = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LifetimeSeconds> {
        Ok(LifetimeSeconds {
            seconds: self
                .seconds
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for LifetimeSecondsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LifetimeSecondsBuilder([REDACTED])")
    }
}
impl fmt::Debug for LifetimeSeconds {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LifetimeSeconds([REDACTED])")
    }
}
