//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.identity.saml_server_profiles`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.identity.saml_server_profiles.SamlSloBindings`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SamlSloBindings {
    Post,
    Redirect,
    Unknown(String),
}
impl SamlSloBindings {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Post => "post",
            Self::Redirect => "redirect",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for SamlSloBindings {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for SamlSloBindings {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "post" => Self::Post,
            "redirect" => Self::Redirect,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for SamlSloBindings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SamlSloBindings([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.identity.saml_server_profiles.SamlSsoBindings`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SamlSsoBindings {
    Post,
    Redirect,
    Unknown(String),
}
impl SamlSsoBindings {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Post => "post",
            Self::Redirect => "redirect",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for SamlSsoBindings {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for SamlSsoBindings {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "post" => Self::Post,
            "redirect" => Self::Redirect,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for SamlSsoBindings {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SamlSsoBindings([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.identity.saml_server_profiles.SamlServerProfileBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SamlServerProfileBaseModel {
    #[serde(rename = "certificate")]
    pub certificate: String,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "entity_id")]
    pub entity_id: String,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "max_clock_skew", default)]
    pub max_clock_skew: Patch<i64>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "slo_bindings", default)]
    pub slo_bindings: Patch<SamlSloBindings>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "sso_bindings")]
    pub sso_bindings: SamlSsoBindings,
    #[serde(rename = "sso_url")]
    pub sso_url: String,
    #[serde(rename = "validate_idp_certificate", default)]
    pub validate_idp_certificate: Patch<bool>,
    #[serde(rename = "want_auth_requests_signed", default)]
    pub want_auth_requests_signed: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SamlServerProfileBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "certificate",
            "device",
            "entity_id",
            "folder",
            "max_clock_skew",
            "name",
            "slo_bindings",
            "snippet",
            "sso_bindings",
            "sso_url",
            "validate_idp_certificate",
            "want_auth_requests_signed",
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
        map.serialize_entry("certificate", &self.certificate)?;
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        map.serialize_entry("entity_id", &self.entity_id)?;
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.max_clock_skew.is_unset() {
            map.serialize_entry("max_clock_skew", &self.max_clock_skew)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.slo_bindings.is_unset() {
            map.serialize_entry("slo_bindings", &self.slo_bindings)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        map.serialize_entry("sso_bindings", &self.sso_bindings)?;
        map.serialize_entry("sso_url", &self.sso_url)?;
        if !self.validate_idp_certificate.is_unset() {
            map.serialize_entry("validate_idp_certificate", &self.validate_idp_certificate)?;
        }
        if !self.want_auth_requests_signed.is_unset() {
            map.serialize_entry("want_auth_requests_signed", &self.want_auth_requests_signed)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SamlServerProfileBaseModel {
    pub fn builder() -> SamlServerProfileBaseModelBuilder {
        <SamlServerProfileBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SamlServerProfileBaseModelBuilder {
    certificate: Option<String>,
    device: Patch<String>,
    entity_id: Option<String>,
    folder: Patch<String>,
    max_clock_skew: Patch<i64>,
    name: Option<String>,
    slo_bindings: Patch<SamlSloBindings>,
    snippet: Patch<String>,
    sso_bindings: Option<SamlSsoBindings>,
    sso_url: Option<String>,
    validate_idp_certificate: Patch<bool>,
    want_auth_requests_signed: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl SamlServerProfileBaseModelBuilder {
    pub fn certificate(mut self, value: String) -> Self {
        self.certificate = Some(value);
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn entity_id(mut self, value: String) -> Self {
        self.entity_id = Some(value);
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn max_clock_skew(mut self, value: Patch<i64>) -> Self {
        self.max_clock_skew = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn slo_bindings(mut self, value: Patch<SamlSloBindings>) -> Self {
        self.slo_bindings = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn sso_bindings(mut self, value: SamlSsoBindings) -> Self {
        self.sso_bindings = Some(value);
        self
    }
    pub fn sso_url(mut self, value: String) -> Self {
        self.sso_url = Some(value);
        self
    }
    pub fn validate_idp_certificate(mut self, value: Patch<bool>) -> Self {
        self.validate_idp_certificate = value;
        self
    }
    pub fn want_auth_requests_signed(mut self, value: Patch<bool>) -> Self {
        self.want_auth_requests_signed = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SamlServerProfileBaseModel> {
        Ok(SamlServerProfileBaseModel {
            certificate: self
                .certificate
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            device: self.device,
            entity_id: self
                .entity_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            folder: self.folder,
            max_clock_skew: self.max_clock_skew,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            slo_bindings: self.slo_bindings,
            snippet: self.snippet,
            sso_bindings: self
                .sso_bindings
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            sso_url: self
                .sso_url
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            validate_idp_certificate: self.validate_idp_certificate,
            want_auth_requests_signed: self.want_auth_requests_signed,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SamlServerProfileBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SamlServerProfileBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for SamlServerProfileBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SamlServerProfileBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.identity.saml_server_profiles.SamlServerProfileCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SamlServerProfileCreateModel {
    #[serde(rename = "certificate")]
    pub certificate: String,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "entity_id")]
    pub entity_id: String,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "max_clock_skew", default)]
    pub max_clock_skew: Patch<i64>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "slo_bindings", default)]
    pub slo_bindings: Patch<SamlSloBindings>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "sso_bindings")]
    pub sso_bindings: SamlSsoBindings,
    #[serde(rename = "sso_url")]
    pub sso_url: String,
    #[serde(rename = "validate_idp_certificate", default)]
    pub validate_idp_certificate: Patch<bool>,
    #[serde(rename = "want_auth_requests_signed", default)]
    pub want_auth_requests_signed: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SamlServerProfileCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "certificate",
            "device",
            "entity_id",
            "folder",
            "max_clock_skew",
            "name",
            "slo_bindings",
            "snippet",
            "sso_bindings",
            "sso_url",
            "validate_idp_certificate",
            "want_auth_requests_signed",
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
        map.serialize_entry("certificate", &self.certificate)?;
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        map.serialize_entry("entity_id", &self.entity_id)?;
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.max_clock_skew.is_unset() {
            map.serialize_entry("max_clock_skew", &self.max_clock_skew)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.slo_bindings.is_unset() {
            map.serialize_entry("slo_bindings", &self.slo_bindings)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        map.serialize_entry("sso_bindings", &self.sso_bindings)?;
        map.serialize_entry("sso_url", &self.sso_url)?;
        if !self.validate_idp_certificate.is_unset() {
            map.serialize_entry("validate_idp_certificate", &self.validate_idp_certificate)?;
        }
        if !self.want_auth_requests_signed.is_unset() {
            map.serialize_entry("want_auth_requests_signed", &self.want_auth_requests_signed)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SamlServerProfileCreateModel {
    pub fn builder() -> SamlServerProfileCreateModelBuilder {
        <SamlServerProfileCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SamlServerProfileCreateModelBuilder {
    certificate: Option<String>,
    device: Patch<String>,
    entity_id: Option<String>,
    folder: Patch<String>,
    max_clock_skew: Patch<i64>,
    name: Option<String>,
    slo_bindings: Patch<SamlSloBindings>,
    snippet: Patch<String>,
    sso_bindings: Option<SamlSsoBindings>,
    sso_url: Option<String>,
    validate_idp_certificate: Patch<bool>,
    want_auth_requests_signed: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl SamlServerProfileCreateModelBuilder {
    pub fn certificate(mut self, value: String) -> Self {
        self.certificate = Some(value);
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn entity_id(mut self, value: String) -> Self {
        self.entity_id = Some(value);
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn max_clock_skew(mut self, value: Patch<i64>) -> Self {
        self.max_clock_skew = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn slo_bindings(mut self, value: Patch<SamlSloBindings>) -> Self {
        self.slo_bindings = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn sso_bindings(mut self, value: SamlSsoBindings) -> Self {
        self.sso_bindings = Some(value);
        self
    }
    pub fn sso_url(mut self, value: String) -> Self {
        self.sso_url = Some(value);
        self
    }
    pub fn validate_idp_certificate(mut self, value: Patch<bool>) -> Self {
        self.validate_idp_certificate = value;
        self
    }
    pub fn want_auth_requests_signed(mut self, value: Patch<bool>) -> Self {
        self.want_auth_requests_signed = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SamlServerProfileCreateModel> {
        Ok(SamlServerProfileCreateModel {
            certificate: self
                .certificate
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            device: self.device,
            entity_id: self
                .entity_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            folder: self.folder,
            max_clock_skew: self.max_clock_skew,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            slo_bindings: self.slo_bindings,
            snippet: self.snippet,
            sso_bindings: self
                .sso_bindings
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            sso_url: self
                .sso_url
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            validate_idp_certificate: self.validate_idp_certificate,
            want_auth_requests_signed: self.want_auth_requests_signed,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SamlServerProfileCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SamlServerProfileCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for SamlServerProfileCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SamlServerProfileCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.identity.saml_server_profiles.SamlServerProfileResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SamlServerProfileResponseModel {
    #[serde(rename = "certificate")]
    pub certificate: String,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "entity_id")]
    pub entity_id: String,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "max_clock_skew", default)]
    pub max_clock_skew: Patch<i64>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "slo_bindings", default)]
    pub slo_bindings: Patch<SamlSloBindings>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "sso_bindings")]
    pub sso_bindings: SamlSsoBindings,
    #[serde(rename = "sso_url")]
    pub sso_url: String,
    #[serde(rename = "validate_idp_certificate", default)]
    pub validate_idp_certificate: Patch<bool>,
    #[serde(rename = "want_auth_requests_signed", default)]
    pub want_auth_requests_signed: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SamlServerProfileResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "certificate",
            "device",
            "entity_id",
            "folder",
            "id",
            "max_clock_skew",
            "name",
            "slo_bindings",
            "snippet",
            "sso_bindings",
            "sso_url",
            "validate_idp_certificate",
            "want_auth_requests_signed",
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
        map.serialize_entry("certificate", &self.certificate)?;
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        map.serialize_entry("entity_id", &self.entity_id)?;
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.max_clock_skew.is_unset() {
            map.serialize_entry("max_clock_skew", &self.max_clock_skew)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.slo_bindings.is_unset() {
            map.serialize_entry("slo_bindings", &self.slo_bindings)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        map.serialize_entry("sso_bindings", &self.sso_bindings)?;
        map.serialize_entry("sso_url", &self.sso_url)?;
        if !self.validate_idp_certificate.is_unset() {
            map.serialize_entry("validate_idp_certificate", &self.validate_idp_certificate)?;
        }
        if !self.want_auth_requests_signed.is_unset() {
            map.serialize_entry("want_auth_requests_signed", &self.want_auth_requests_signed)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SamlServerProfileResponseModel {
    pub fn builder() -> SamlServerProfileResponseModelBuilder {
        <SamlServerProfileResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SamlServerProfileResponseModelBuilder {
    certificate: Option<String>,
    device: Patch<String>,
    entity_id: Option<String>,
    folder: Patch<String>,
    id: Option<String>,
    max_clock_skew: Patch<i64>,
    name: Option<String>,
    slo_bindings: Patch<SamlSloBindings>,
    snippet: Patch<String>,
    sso_bindings: Option<SamlSsoBindings>,
    sso_url: Option<String>,
    validate_idp_certificate: Patch<bool>,
    want_auth_requests_signed: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl SamlServerProfileResponseModelBuilder {
    pub fn certificate(mut self, value: String) -> Self {
        self.certificate = Some(value);
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn entity_id(mut self, value: String) -> Self {
        self.entity_id = Some(value);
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
    pub fn max_clock_skew(mut self, value: Patch<i64>) -> Self {
        self.max_clock_skew = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn slo_bindings(mut self, value: Patch<SamlSloBindings>) -> Self {
        self.slo_bindings = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn sso_bindings(mut self, value: SamlSsoBindings) -> Self {
        self.sso_bindings = Some(value);
        self
    }
    pub fn sso_url(mut self, value: String) -> Self {
        self.sso_url = Some(value);
        self
    }
    pub fn validate_idp_certificate(mut self, value: Patch<bool>) -> Self {
        self.validate_idp_certificate = value;
        self
    }
    pub fn want_auth_requests_signed(mut self, value: Patch<bool>) -> Self {
        self.want_auth_requests_signed = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SamlServerProfileResponseModel> {
        Ok(SamlServerProfileResponseModel {
            certificate: self
                .certificate
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            device: self.device,
            entity_id: self
                .entity_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            max_clock_skew: self.max_clock_skew,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            slo_bindings: self.slo_bindings,
            snippet: self.snippet,
            sso_bindings: self
                .sso_bindings
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            sso_url: self
                .sso_url
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            validate_idp_certificate: self.validate_idp_certificate,
            want_auth_requests_signed: self.want_auth_requests_signed,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SamlServerProfileResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SamlServerProfileResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for SamlServerProfileResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SamlServerProfileResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.identity.saml_server_profiles.SamlServerProfileUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct SamlServerProfileUpdateModel {
    #[serde(rename = "certificate")]
    pub certificate: String,
    #[serde(rename = "device", default)]
    pub device: Patch<String>,
    #[serde(rename = "entity_id")]
    pub entity_id: String,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "max_clock_skew", default)]
    pub max_clock_skew: Patch<i64>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "slo_bindings", default)]
    pub slo_bindings: Patch<SamlSloBindings>,
    #[serde(rename = "snippet", default)]
    pub snippet: Patch<String>,
    #[serde(rename = "sso_bindings")]
    pub sso_bindings: SamlSsoBindings,
    #[serde(rename = "sso_url")]
    pub sso_url: String,
    #[serde(rename = "validate_idp_certificate", default)]
    pub validate_idp_certificate: Patch<bool>,
    #[serde(rename = "want_auth_requests_signed", default)]
    pub want_auth_requests_signed: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for SamlServerProfileUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "certificate",
            "device",
            "entity_id",
            "folder",
            "id",
            "max_clock_skew",
            "name",
            "slo_bindings",
            "snippet",
            "sso_bindings",
            "sso_url",
            "validate_idp_certificate",
            "want_auth_requests_signed",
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
        map.serialize_entry("certificate", &self.certificate)?;
        if !self.device.is_unset() {
            map.serialize_entry("device", &self.device)?;
        }
        map.serialize_entry("entity_id", &self.entity_id)?;
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.max_clock_skew.is_unset() {
            map.serialize_entry("max_clock_skew", &self.max_clock_skew)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.slo_bindings.is_unset() {
            map.serialize_entry("slo_bindings", &self.slo_bindings)?;
        }
        if !self.snippet.is_unset() {
            map.serialize_entry("snippet", &self.snippet)?;
        }
        map.serialize_entry("sso_bindings", &self.sso_bindings)?;
        map.serialize_entry("sso_url", &self.sso_url)?;
        if !self.validate_idp_certificate.is_unset() {
            map.serialize_entry("validate_idp_certificate", &self.validate_idp_certificate)?;
        }
        if !self.want_auth_requests_signed.is_unset() {
            map.serialize_entry("want_auth_requests_signed", &self.want_auth_requests_signed)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl SamlServerProfileUpdateModel {
    pub fn builder() -> SamlServerProfileUpdateModelBuilder {
        <SamlServerProfileUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct SamlServerProfileUpdateModelBuilder {
    certificate: Option<String>,
    device: Patch<String>,
    entity_id: Option<String>,
    folder: Patch<String>,
    id: Option<String>,
    max_clock_skew: Patch<i64>,
    name: Option<String>,
    slo_bindings: Patch<SamlSloBindings>,
    snippet: Patch<String>,
    sso_bindings: Option<SamlSsoBindings>,
    sso_url: Option<String>,
    validate_idp_certificate: Patch<bool>,
    want_auth_requests_signed: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl SamlServerProfileUpdateModelBuilder {
    pub fn certificate(mut self, value: String) -> Self {
        self.certificate = Some(value);
        self
    }
    pub fn device(mut self, value: Patch<String>) -> Self {
        self.device = value;
        self
    }
    pub fn entity_id(mut self, value: String) -> Self {
        self.entity_id = Some(value);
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
    pub fn max_clock_skew(mut self, value: Patch<i64>) -> Self {
        self.max_clock_skew = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn slo_bindings(mut self, value: Patch<SamlSloBindings>) -> Self {
        self.slo_bindings = value;
        self
    }
    pub fn snippet(mut self, value: Patch<String>) -> Self {
        self.snippet = value;
        self
    }
    pub fn sso_bindings(mut self, value: SamlSsoBindings) -> Self {
        self.sso_bindings = Some(value);
        self
    }
    pub fn sso_url(mut self, value: String) -> Self {
        self.sso_url = Some(value);
        self
    }
    pub fn validate_idp_certificate(mut self, value: Patch<bool>) -> Self {
        self.validate_idp_certificate = value;
        self
    }
    pub fn want_auth_requests_signed(mut self, value: Patch<bool>) -> Self {
        self.want_auth_requests_signed = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<SamlServerProfileUpdateModel> {
        Ok(SamlServerProfileUpdateModel {
            certificate: self
                .certificate
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            device: self.device,
            entity_id: self
                .entity_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            folder: self.folder,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            max_clock_skew: self.max_clock_skew,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            slo_bindings: self.slo_bindings,
            snippet: self.snippet,
            sso_bindings: self
                .sso_bindings
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            sso_url: self
                .sso_url
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            validate_idp_certificate: self.validate_idp_certificate,
            want_auth_requests_signed: self.want_auth_requests_signed,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for SamlServerProfileUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SamlServerProfileUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for SamlServerProfileUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SamlServerProfileUpdateModel([REDACTED])")
    }
}
