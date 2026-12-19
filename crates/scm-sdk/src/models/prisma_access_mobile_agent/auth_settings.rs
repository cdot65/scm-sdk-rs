//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.mobile_agent.auth_settings`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.auth_settings.MovePosition`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum MovePosition {
    Before,
    After,
    Top,
    Bottom,
    Unknown(String),
}
impl MovePosition {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Before => "before",
            Self::After => "after",
            Self::Top => "top",
            Self::Bottom => "bottom",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for MovePosition {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for MovePosition {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "before" => Self::Before,
            "after" => Self::After,
            "top" => Self::Top,
            "bottom" => Self::Bottom,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for MovePosition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MovePosition([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.auth_settings.OperatingSystem`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum OperatingSystem {
    Any,
    Android,
    Browser,
    Chrome,
    IoT,
    Linux,
    Mac,
    Satellite,
    Windows,
    WindowsUwp,
    IOs,
    Unknown(String),
}
impl OperatingSystem {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Any => "Any",
            Self::Android => "Android",
            Self::Browser => "Browser",
            Self::Chrome => "Chrome",
            Self::IoT => "IoT",
            Self::Linux => "Linux",
            Self::Mac => "Mac",
            Self::Satellite => "Satellite",
            Self::Windows => "Windows",
            Self::WindowsUwp => "WindowsUWP",
            Self::IOs => "iOS",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for OperatingSystem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for OperatingSystem {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "Any" => Self::Any,
            "Android" => Self::Android,
            "Browser" => Self::Browser,
            "Chrome" => Self::Chrome,
            "IoT" => Self::IoT,
            "Linux" => Self::Linux,
            "Mac" => Self::Mac,
            "Satellite" => Self::Satellite,
            "Windows" => Self::Windows,
            "WindowsUWP" => Self::WindowsUwp,
            "iOS" => Self::IOs,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for OperatingSystem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OperatingSystem([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.auth_settings.AuthSettingsBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AuthSettingsBaseModel {
    #[serde(rename = "authentication_profile")]
    pub authentication_profile: String,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "os", default)]
    pub os: Optional<OperatingSystem>,
    #[serde(rename = "user_credential_or_client_cert_required", default)]
    pub user_credential_or_client_cert_required: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AuthSettingsBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "authentication_profile",
            "folder",
            "name",
            "os",
            "user_credential_or_client_cert_required",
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
        map.serialize_entry("authentication_profile", &self.authentication_profile)?;
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.os.is_unset() {
            map.serialize_entry("os", &self.os)?;
        }
        if !self.user_credential_or_client_cert_required.is_unset() {
            map.serialize_entry(
                "user_credential_or_client_cert_required",
                &self.user_credential_or_client_cert_required,
            )?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AuthSettingsBaseModel {
    pub fn builder() -> AuthSettingsBaseModelBuilder {
        <AuthSettingsBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AuthSettingsBaseModelBuilder {
    authentication_profile: Option<String>,
    folder: Patch<String>,
    name: Option<String>,
    os: Optional<OperatingSystem>,
    user_credential_or_client_cert_required: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl AuthSettingsBaseModelBuilder {
    pub fn authentication_profile(mut self, value: String) -> Self {
        self.authentication_profile = Some(value);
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
    pub fn os(mut self, value: Optional<OperatingSystem>) -> Self {
        self.os = value;
        self
    }
    pub fn user_credential_or_client_cert_required(mut self, value: Patch<bool>) -> Self {
        self.user_credential_or_client_cert_required = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AuthSettingsBaseModel> {
        Ok(AuthSettingsBaseModel {
            authentication_profile: self
                .authentication_profile
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            os: self.os,
            user_credential_or_client_cert_required: self.user_credential_or_client_cert_required,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AuthSettingsBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthSettingsBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AuthSettingsBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthSettingsBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.auth_settings.AuthSettingsCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AuthSettingsCreateModel {
    #[serde(rename = "authentication_profile")]
    pub authentication_profile: String,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "os", default)]
    pub os: Optional<OperatingSystem>,
    #[serde(rename = "user_credential_or_client_cert_required", default)]
    pub user_credential_or_client_cert_required: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AuthSettingsCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "authentication_profile",
            "folder",
            "name",
            "os",
            "user_credential_or_client_cert_required",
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
        map.serialize_entry("authentication_profile", &self.authentication_profile)?;
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.os.is_unset() {
            map.serialize_entry("os", &self.os)?;
        }
        if !self.user_credential_or_client_cert_required.is_unset() {
            map.serialize_entry(
                "user_credential_or_client_cert_required",
                &self.user_credential_or_client_cert_required,
            )?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AuthSettingsCreateModel {
    pub fn builder() -> AuthSettingsCreateModelBuilder {
        <AuthSettingsCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AuthSettingsCreateModelBuilder {
    authentication_profile: Option<String>,
    folder: Patch<String>,
    name: Option<String>,
    os: Optional<OperatingSystem>,
    user_credential_or_client_cert_required: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl AuthSettingsCreateModelBuilder {
    pub fn authentication_profile(mut self, value: String) -> Self {
        self.authentication_profile = Some(value);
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
    pub fn os(mut self, value: Optional<OperatingSystem>) -> Self {
        self.os = value;
        self
    }
    pub fn user_credential_or_client_cert_required(mut self, value: Patch<bool>) -> Self {
        self.user_credential_or_client_cert_required = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AuthSettingsCreateModel> {
        Ok(AuthSettingsCreateModel {
            authentication_profile: self
                .authentication_profile
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            os: self.os,
            user_credential_or_client_cert_required: self.user_credential_or_client_cert_required,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AuthSettingsCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthSettingsCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AuthSettingsCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthSettingsCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.auth_settings.AuthSettingsMoveModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AuthSettingsMoveModel {
    #[serde(rename = "destination", default)]
    pub destination: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "where")]
    pub r#where: MovePosition,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AuthSettingsMoveModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["destination", "folder", "name", "where"];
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
        if !self.destination.is_unset() {
            map.serialize_entry("destination", &self.destination)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("where", &self.r#where)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AuthSettingsMoveModel {
    pub fn builder() -> AuthSettingsMoveModelBuilder {
        <AuthSettingsMoveModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AuthSettingsMoveModelBuilder {
    destination: Patch<String>,
    folder: Patch<String>,
    name: Option<String>,
    r#where: Option<MovePosition>,
    extensions: Extensions<JsonValue>,
}
impl AuthSettingsMoveModelBuilder {
    pub fn destination(mut self, value: Patch<String>) -> Self {
        self.destination = value;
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
    pub fn r#where(mut self, value: MovePosition) -> Self {
        self.r#where = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AuthSettingsMoveModel> {
        Ok(AuthSettingsMoveModel {
            destination: self.destination,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            r#where: self
                .r#where
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AuthSettingsMoveModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthSettingsMoveModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AuthSettingsMoveModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthSettingsMoveModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.auth_settings.AuthSettingsResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AuthSettingsResponseModel {
    #[serde(rename = "authentication_profile")]
    pub authentication_profile: String,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "os", default)]
    pub os: Optional<OperatingSystem>,
    #[serde(rename = "user_credential_or_client_cert_required", default)]
    pub user_credential_or_client_cert_required: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AuthSettingsResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "authentication_profile",
            "folder",
            "name",
            "os",
            "user_credential_or_client_cert_required",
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
        map.serialize_entry("authentication_profile", &self.authentication_profile)?;
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.os.is_unset() {
            map.serialize_entry("os", &self.os)?;
        }
        if !self.user_credential_or_client_cert_required.is_unset() {
            map.serialize_entry(
                "user_credential_or_client_cert_required",
                &self.user_credential_or_client_cert_required,
            )?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AuthSettingsResponseModel {
    pub fn builder() -> AuthSettingsResponseModelBuilder {
        <AuthSettingsResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AuthSettingsResponseModelBuilder {
    authentication_profile: Option<String>,
    folder: Patch<String>,
    name: Option<String>,
    os: Optional<OperatingSystem>,
    user_credential_or_client_cert_required: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl AuthSettingsResponseModelBuilder {
    pub fn authentication_profile(mut self, value: String) -> Self {
        self.authentication_profile = Some(value);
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
    pub fn os(mut self, value: Optional<OperatingSystem>) -> Self {
        self.os = value;
        self
    }
    pub fn user_credential_or_client_cert_required(mut self, value: Patch<bool>) -> Self {
        self.user_credential_or_client_cert_required = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AuthSettingsResponseModel> {
        Ok(AuthSettingsResponseModel {
            authentication_profile: self
                .authentication_profile
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            folder: self.folder,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            os: self.os,
            user_credential_or_client_cert_required: self.user_credential_or_client_cert_required,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AuthSettingsResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthSettingsResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AuthSettingsResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthSettingsResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.auth_settings.AuthSettingsUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AuthSettingsUpdateModel {
    #[serde(rename = "authentication_profile", default)]
    pub authentication_profile: Patch<String>,
    #[serde(rename = "folder", default)]
    pub folder: Patch<String>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "os", default)]
    pub os: Patch<OperatingSystem>,
    #[serde(rename = "user_credential_or_client_cert_required", default)]
    pub user_credential_or_client_cert_required: Patch<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AuthSettingsUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "authentication_profile",
            "folder",
            "name",
            "os",
            "user_credential_or_client_cert_required",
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
        if !self.authentication_profile.is_unset() {
            map.serialize_entry("authentication_profile", &self.authentication_profile)?;
        }
        if !self.folder.is_unset() {
            map.serialize_entry("folder", &self.folder)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.os.is_unset() {
            map.serialize_entry("os", &self.os)?;
        }
        if !self.user_credential_or_client_cert_required.is_unset() {
            map.serialize_entry(
                "user_credential_or_client_cert_required",
                &self.user_credential_or_client_cert_required,
            )?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AuthSettingsUpdateModel {
    pub fn builder() -> AuthSettingsUpdateModelBuilder {
        <AuthSettingsUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AuthSettingsUpdateModelBuilder {
    authentication_profile: Patch<String>,
    folder: Patch<String>,
    name: Patch<String>,
    os: Patch<OperatingSystem>,
    user_credential_or_client_cert_required: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl AuthSettingsUpdateModelBuilder {
    pub fn authentication_profile(mut self, value: Patch<String>) -> Self {
        self.authentication_profile = value;
        self
    }
    pub fn folder(mut self, value: Patch<String>) -> Self {
        self.folder = value;
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn os(mut self, value: Patch<OperatingSystem>) -> Self {
        self.os = value;
        self
    }
    pub fn user_credential_or_client_cert_required(mut self, value: Patch<bool>) -> Self {
        self.user_credential_or_client_cert_required = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AuthSettingsUpdateModel> {
        Ok(AuthSettingsUpdateModel {
            authentication_profile: self.authentication_profile,
            folder: self.folder,
            name: self.name,
            os: self.os,
            user_credential_or_client_cert_required: self.user_credential_or_client_cert_required,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AuthSettingsUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthSettingsUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AuthSettingsUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthSettingsUpdateModel([REDACTED])")
    }
}
