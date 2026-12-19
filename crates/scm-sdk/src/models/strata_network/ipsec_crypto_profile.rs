//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.network.ipsec_crypto_profile`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.network.ipsec_crypto_profile.AhAuthentication`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AhAuthentication {
    Md5,
    Sha1,
    Sha256,
    Sha384,
    Sha512,
    Unknown(String),
}
impl AhAuthentication {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Md5 => "md5",
            Self::Sha1 => "sha1",
            Self::Sha256 => "sha256",
            Self::Sha384 => "sha384",
            Self::Sha512 => "sha512",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for AhAuthentication {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for AhAuthentication {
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
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for AhAuthentication {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AhAuthentication([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.network.ipsec_crypto_profile.DhGroup`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DhGroup {
    NoPfs,
    Group1,
    Group2,
    Group5,
    Group14,
    Group19,
    Group20,
    Unknown(String),
}
impl DhGroup {
    pub fn as_str(&self) -> &str {
        match self {
            Self::NoPfs => "no-pfs",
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
impl Serialize for DhGroup {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DhGroup {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "no-pfs" => Self::NoPfs,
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
impl fmt::Debug for DhGroup {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DhGroup([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.network.ipsec_crypto_profile.EspAuthentication`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum EspAuthentication {
    Md5,
    Sha1,
    Sha256,
    Sha384,
    Sha512,
    Unknown(String),
}
impl EspAuthentication {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Md5 => "md5",
            Self::Sha1 => "sha1",
            Self::Sha256 => "sha256",
            Self::Sha384 => "sha384",
            Self::Sha512 => "sha512",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for EspAuthentication {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for EspAuthentication {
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
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for EspAuthentication {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EspAuthentication([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.network.ipsec_crypto_profile.EspEncryption`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum EspEncryption {
    Des,
    V3des,
    Aes128Cbc,
    Aes192Cbc,
    Aes256Cbc,
    Aes128Gcm,
    Aes256Gcm,
    Null,
    Unknown(String),
}
impl EspEncryption {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Des => "des",
            Self::V3des => "3des",
            Self::Aes128Cbc => "aes-128-cbc",
            Self::Aes192Cbc => "aes-192-cbc",
            Self::Aes256Cbc => "aes-256-cbc",
            Self::Aes128Gcm => "aes-128-gcm",
            Self::Aes256Gcm => "aes-256-gcm",
            Self::Null => "null",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for EspEncryption {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for EspEncryption {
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
            "null" => Self::Null,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for EspEncryption {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EspEncryption([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ipsec_crypto_profile.AhConfig`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AhConfig {
    #[serde(rename = "authentication")]
    pub authentication: Vec<AhAuthentication>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AhConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["authentication"];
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
        map.serialize_entry("authentication", &self.authentication)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AhConfig {
    pub fn builder() -> AhConfigBuilder {
        <AhConfigBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AhConfigBuilder {
    authentication: Option<Vec<AhAuthentication>>,
    extensions: Extensions<JsonValue>,
}
impl AhConfigBuilder {
    pub fn authentication(mut self, value: Vec<AhAuthentication>) -> Self {
        self.authentication = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AhConfig> {
        Ok(AhConfig {
            authentication: self
                .authentication
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AhConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AhConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for AhConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AhConfig([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ipsec_crypto_profile.EspConfig`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct EspConfig {
    #[serde(rename = "authentication")]
    pub authentication: Vec<String>,
    #[serde(rename = "encryption")]
    pub encryption: Vec<EspEncryption>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for EspConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["authentication", "encryption"];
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
        map.serialize_entry("authentication", &self.authentication)?;
        map.serialize_entry("encryption", &self.encryption)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl EspConfig {
    pub fn builder() -> EspConfigBuilder {
        <EspConfigBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct EspConfigBuilder {
    authentication: Option<Vec<String>>,
    encryption: Option<Vec<EspEncryption>>,
    extensions: Extensions<JsonValue>,
}
impl EspConfigBuilder {
    pub fn authentication(mut self, value: Vec<String>) -> Self {
        self.authentication = Some(value);
        self
    }
    pub fn encryption(mut self, value: Vec<EspEncryption>) -> Self {
        self.encryption = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<EspConfig> {
        Ok(EspConfig {
            authentication: self
                .authentication
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            encryption: self
                .encryption
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for EspConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EspConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for EspConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EspConfig([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ipsec_crypto_profile.IPsecCryptoProfileBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IPsecCryptoProfileBaseModel {
    #[serde(rename = "ah", default)]
    pub ah: Patch<AhConfig>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "dh_group", default)]
    pub dh_group: Patch<DhGroup>,
    #[serde(rename = "esp", default)]
    pub esp: Patch<EspConfig>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "lifesize", default)]
    pub lifesize: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "lifetime")]
    pub lifetime: TypedMap<JsonValue>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IPsecCryptoProfileBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "ah", "device", "dh_group", "esp", "folder", "lifesize", "lifetime", "name", "snippet",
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
        if !self.ah.is_unset() {
            map.serialize_entry("ah", &self.ah)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.dh_group.is_unset() {
            map.serialize_entry("dh_group", &self.dh_group)?;
        }
        if !self.esp.is_unset() {
            map.serialize_entry("esp", &self.esp)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.lifesize.is_unset() {
            map.serialize_entry("lifesize", &self.lifesize)?;
        }
        map.serialize_entry("lifetime", &self.lifetime)?;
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
impl IPsecCryptoProfileBaseModel {
    pub fn builder() -> IPsecCryptoProfileBaseModelBuilder {
        <IPsecCryptoProfileBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct IPsecCryptoProfileBaseModelBuilder {
    ah: Patch<AhConfig>,
    device: Patch<String>,
    dh_group: Patch<DhGroup>,
    esp: Patch<EspConfig>,
    folder: Patch<String>,
    lifesize: Patch<TypedMap<JsonValue>>,
    lifetime: Option<TypedMap<JsonValue>>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl IPsecCryptoProfileBaseModelBuilder {
    pub fn ah(mut self, value: Patch<AhConfig>) -> Self {
        self.ah = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn dh_group(mut self, value: Patch<DhGroup>) -> Self {
        self.dh_group = value;
        self
    }
    pub fn esp(mut self, value: Patch<EspConfig>) -> Self {
        self.esp = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn lifesize(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.lifesize = value;
        self
    }
    pub fn lifetime(mut self, value: TypedMap<JsonValue>) -> Self {
        self.lifetime = Some(value);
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
    pub fn build(self) -> crate::Result<IPsecCryptoProfileBaseModel> {
        Ok(IPsecCryptoProfileBaseModel {
            ah: self.ah,
            device: self.device,
            dh_group: self.dh_group,
            esp: self.esp,
            folder: self.folder,
            lifesize: self.lifesize,
            lifetime: self
                .lifetime
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for IPsecCryptoProfileBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IPsecCryptoProfileBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for IPsecCryptoProfileBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IPsecCryptoProfileBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ipsec_crypto_profile.IPsecCryptoProfileCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IPsecCryptoProfileCreateModel {
    #[serde(rename = "ah", default)]
    pub ah: Patch<AhConfig>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "dh_group", default)]
    pub dh_group: Patch<DhGroup>,
    #[serde(rename = "esp", default)]
    pub esp: Patch<EspConfig>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "lifesize", default)]
    pub lifesize: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "lifetime")]
    pub lifetime: TypedMap<JsonValue>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IPsecCryptoProfileCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "ah", "device", "dh_group", "esp", "folder", "lifesize", "lifetime", "name", "snippet",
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
        if !self.ah.is_unset() {
            map.serialize_entry("ah", &self.ah)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.dh_group.is_unset() {
            map.serialize_entry("dh_group", &self.dh_group)?;
        }
        if !self.esp.is_unset() {
            map.serialize_entry("esp", &self.esp)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.lifesize.is_unset() {
            map.serialize_entry("lifesize", &self.lifesize)?;
        }
        map.serialize_entry("lifetime", &self.lifetime)?;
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
impl IPsecCryptoProfileCreateModel {
    pub fn builder() -> IPsecCryptoProfileCreateModelBuilder {
        <IPsecCryptoProfileCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct IPsecCryptoProfileCreateModelBuilder {
    ah: Patch<AhConfig>,
    device: Patch<String>,
    dh_group: Patch<DhGroup>,
    esp: Patch<EspConfig>,
    folder: Patch<String>,
    lifesize: Patch<TypedMap<JsonValue>>,
    lifetime: Option<TypedMap<JsonValue>>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl IPsecCryptoProfileCreateModelBuilder {
    pub fn ah(mut self, value: Patch<AhConfig>) -> Self {
        self.ah = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn dh_group(mut self, value: Patch<DhGroup>) -> Self {
        self.dh_group = value;
        self
    }
    pub fn esp(mut self, value: Patch<EspConfig>) -> Self {
        self.esp = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn lifesize(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.lifesize = value;
        self
    }
    pub fn lifetime(mut self, value: TypedMap<JsonValue>) -> Self {
        self.lifetime = Some(value);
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
    pub fn build(self) -> crate::Result<IPsecCryptoProfileCreateModel> {
        Ok(IPsecCryptoProfileCreateModel {
            ah: self.ah,
            device: self.device,
            dh_group: self.dh_group,
            esp: self.esp,
            folder: self.folder,
            lifesize: self.lifesize,
            lifetime: self
                .lifetime
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for IPsecCryptoProfileCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IPsecCryptoProfileCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for IPsecCryptoProfileCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IPsecCryptoProfileCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ipsec_crypto_profile.IPsecCryptoProfileResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IPsecCryptoProfileResponseModel {
    #[serde(rename = "ah", default)]
    pub ah: Patch<AhConfig>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "dh_group", default)]
    pub dh_group: Patch<DhGroup>,
    #[serde(rename = "esp", default)]
    pub esp: Patch<EspConfig>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "lifesize", default)]
    pub lifesize: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "lifetime")]
    pub lifetime: TypedMap<JsonValue>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IPsecCryptoProfileResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "ah", "device", "dh_group", "esp", "folder", "id", "lifesize", "lifetime", "name",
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
        if !self.ah.is_unset() {
            map.serialize_entry("ah", &self.ah)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.dh_group.is_unset() {
            map.serialize_entry("dh_group", &self.dh_group)?;
        }
        if !self.esp.is_unset() {
            map.serialize_entry("esp", &self.esp)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.lifesize.is_unset() {
            map.serialize_entry("lifesize", &self.lifesize)?;
        }
        map.serialize_entry("lifetime", &self.lifetime)?;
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
impl IPsecCryptoProfileResponseModel {
    pub fn builder() -> IPsecCryptoProfileResponseModelBuilder {
        <IPsecCryptoProfileResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct IPsecCryptoProfileResponseModelBuilder {
    ah: Patch<AhConfig>,
    device: Patch<String>,
    dh_group: Patch<DhGroup>,
    esp: Patch<EspConfig>,
    folder: Patch<String>,
    id: Option<String>,
    lifesize: Patch<TypedMap<JsonValue>>,
    lifetime: Option<TypedMap<JsonValue>>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl IPsecCryptoProfileResponseModelBuilder {
    pub fn ah(mut self, value: Patch<AhConfig>) -> Self {
        self.ah = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn dh_group(mut self, value: Patch<DhGroup>) -> Self {
        self.dh_group = value;
        self
    }
    pub fn esp(mut self, value: Patch<EspConfig>) -> Self {
        self.esp = value;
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
    pub fn lifesize(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.lifesize = value;
        self
    }
    pub fn lifetime(mut self, value: TypedMap<JsonValue>) -> Self {
        self.lifetime = Some(value);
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
    pub fn build(self) -> crate::Result<IPsecCryptoProfileResponseModel> {
        Ok(IPsecCryptoProfileResponseModel {
            ah: self.ah,
            device: self.device,
            dh_group: self.dh_group,
            esp: self.esp,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            lifesize: self.lifesize,
            lifetime: self
                .lifetime
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for IPsecCryptoProfileResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IPsecCryptoProfileResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for IPsecCryptoProfileResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IPsecCryptoProfileResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ipsec_crypto_profile.IPsecCryptoProfileUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IPsecCryptoProfileUpdateModel {
    #[serde(rename = "ah", default)]
    pub ah: Patch<AhConfig>,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "dh_group", default)]
    pub dh_group: Patch<DhGroup>,
    #[serde(rename = "esp", default)]
    pub esp: Patch<EspConfig>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "lifesize", default)]
    pub lifesize: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "lifetime")]
    pub lifetime: TypedMap<JsonValue>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IPsecCryptoProfileUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "ah", "device", "dh_group", "esp", "folder", "id", "lifesize", "lifetime", "name",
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
        if !self.ah.is_unset() {
            map.serialize_entry("ah", &self.ah)?;
        }
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        if !self.dh_group.is_unset() {
            map.serialize_entry("dh_group", &self.dh_group)?;
        }
        if !self.esp.is_unset() {
            map.serialize_entry("esp", &self.esp)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.lifesize.is_unset() {
            map.serialize_entry("lifesize", &self.lifesize)?;
        }
        map.serialize_entry("lifetime", &self.lifetime)?;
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
impl IPsecCryptoProfileUpdateModel {
    pub fn builder() -> IPsecCryptoProfileUpdateModelBuilder {
        <IPsecCryptoProfileUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct IPsecCryptoProfileUpdateModelBuilder {
    ah: Patch<AhConfig>,
    device: Patch<String>,
    dh_group: Patch<DhGroup>,
    esp: Patch<EspConfig>,
    folder: Patch<String>,
    id: Option<String>,
    lifesize: Patch<TypedMap<JsonValue>>,
    lifetime: Option<TypedMap<JsonValue>>,
    name: Option<String>,
    snippet: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl IPsecCryptoProfileUpdateModelBuilder {
    pub fn ah(mut self, value: Patch<AhConfig>) -> Self {
        self.ah = value;
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn dh_group(mut self, value: Patch<DhGroup>) -> Self {
        self.dh_group = value;
        self
    }
    pub fn esp(mut self, value: Patch<EspConfig>) -> Self {
        self.esp = value;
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
    pub fn lifesize(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.lifesize = value;
        self
    }
    pub fn lifetime(mut self, value: TypedMap<JsonValue>) -> Self {
        self.lifetime = Some(value);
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
    pub fn build(self) -> crate::Result<IPsecCryptoProfileUpdateModel> {
        Ok(IPsecCryptoProfileUpdateModel {
            ah: self.ah,
            device: self.device,
            dh_group: self.dh_group,
            esp: self.esp,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            lifesize: self.lifesize,
            lifetime: self
                .lifetime
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            snippet: self.snippet,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for IPsecCryptoProfileUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IPsecCryptoProfileUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for IPsecCryptoProfileUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IPsecCryptoProfileUpdateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ipsec_crypto_profile.LifesizeGB`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LifesizeGB {
    #[serde(rename = "gb")]
    pub gb: i64,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LifesizeGB {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["gb"];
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
        map.serialize_entry("gb", &self.gb)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LifesizeGB {
    pub fn builder() -> LifesizeGBBuilder {
        <LifesizeGBBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct LifesizeGBBuilder {
    gb: Option<i64>,
    extensions: Extensions<JsonValue>,
}
impl LifesizeGBBuilder {
    pub fn gb(mut self, value: i64) -> Self {
        self.gb = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LifesizeGB> {
        Ok(LifesizeGB {
            gb: self
                .gb
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for LifesizeGBBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LifesizeGBBuilder([REDACTED])")
    }
}
impl fmt::Debug for LifesizeGB {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LifesizeGB([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ipsec_crypto_profile.LifesizeKB`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LifesizeKB {
    #[serde(rename = "kb")]
    pub kb: i64,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LifesizeKB {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["kb"];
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
        map.serialize_entry("kb", &self.kb)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LifesizeKB {
    pub fn builder() -> LifesizeKBBuilder {
        <LifesizeKBBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct LifesizeKBBuilder {
    kb: Option<i64>,
    extensions: Extensions<JsonValue>,
}
impl LifesizeKBBuilder {
    pub fn kb(mut self, value: i64) -> Self {
        self.kb = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LifesizeKB> {
        Ok(LifesizeKB {
            kb: self
                .kb
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for LifesizeKBBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LifesizeKBBuilder([REDACTED])")
    }
}
impl fmt::Debug for LifesizeKB {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LifesizeKB([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ipsec_crypto_profile.LifesizeMB`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LifesizeMB {
    #[serde(rename = "mb")]
    pub mb: i64,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LifesizeMB {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["mb"];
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
        map.serialize_entry("mb", &self.mb)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LifesizeMB {
    pub fn builder() -> LifesizeMBBuilder {
        <LifesizeMBBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct LifesizeMBBuilder {
    mb: Option<i64>,
    extensions: Extensions<JsonValue>,
}
impl LifesizeMBBuilder {
    pub fn mb(mut self, value: i64) -> Self {
        self.mb = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LifesizeMB> {
        Ok(LifesizeMB {
            mb: self
                .mb
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for LifesizeMBBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LifesizeMBBuilder([REDACTED])")
    }
}
impl fmt::Debug for LifesizeMB {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LifesizeMB([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ipsec_crypto_profile.LifesizeTB`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct LifesizeTB {
    #[serde(rename = "tb")]
    pub tb: i64,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for LifesizeTB {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["tb"];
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
        map.serialize_entry("tb", &self.tb)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LifesizeTB {
    pub fn builder() -> LifesizeTBBuilder {
        <LifesizeTBBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct LifesizeTBBuilder {
    tb: Option<i64>,
    extensions: Extensions<JsonValue>,
}
impl LifesizeTBBuilder {
    pub fn tb(mut self, value: i64) -> Self {
        self.tb = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LifesizeTB> {
        Ok(LifesizeTB {
            tb: self
                .tb
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for LifesizeTBBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LifesizeTBBuilder([REDACTED])")
    }
}
impl fmt::Debug for LifesizeTB {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LifesizeTB([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ipsec_crypto_profile.LifetimeDays`).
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

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ipsec_crypto_profile.LifetimeHours`).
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

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ipsec_crypto_profile.LifetimeMinutes`).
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

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.network.ipsec_crypto_profile.LifetimeSeconds`).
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
