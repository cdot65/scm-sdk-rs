//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.mobile_agent.forwarding_profile_user_locations`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profile_user_locations.ForwardingProfileUserLocationBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ForwardingProfileUserLocationBaseModel {
    #[serde(rename = "choice")]
    pub choice: UserLocationChoice,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ForwardingProfileUserLocationBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["choice", "description", "name"];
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
        map.serialize_entry("choice", &self.choice)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ForwardingProfileUserLocationBaseModel {
    pub fn builder() -> ForwardingProfileUserLocationBaseModelBuilder {
        <ForwardingProfileUserLocationBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ForwardingProfileUserLocationBaseModelBuilder {
    choice: Option<UserLocationChoice>,
    description: Patch<String>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ForwardingProfileUserLocationBaseModelBuilder {
    pub fn choice(mut self, value: UserLocationChoice) -> Self {
        self.choice = Some(value);
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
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
    pub fn build(self) -> crate::Result<ForwardingProfileUserLocationBaseModel> {
        Ok(ForwardingProfileUserLocationBaseModel {
            choice: self
                .choice
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ForwardingProfileUserLocationBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileUserLocationBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ForwardingProfileUserLocationBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileUserLocationBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profile_user_locations.ForwardingProfileUserLocationCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ForwardingProfileUserLocationCreateModel {
    #[serde(rename = "choice")]
    pub choice: UserLocationChoice,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ForwardingProfileUserLocationCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["choice", "description", "name"];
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
        map.serialize_entry("choice", &self.choice)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ForwardingProfileUserLocationCreateModel {
    pub fn builder() -> ForwardingProfileUserLocationCreateModelBuilder {
        <ForwardingProfileUserLocationCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ForwardingProfileUserLocationCreateModelBuilder {
    choice: Option<UserLocationChoice>,
    description: Patch<String>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ForwardingProfileUserLocationCreateModelBuilder {
    pub fn choice(mut self, value: UserLocationChoice) -> Self {
        self.choice = Some(value);
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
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
    pub fn build(self) -> crate::Result<ForwardingProfileUserLocationCreateModel> {
        Ok(ForwardingProfileUserLocationCreateModel {
            choice: self
                .choice
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ForwardingProfileUserLocationCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileUserLocationCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ForwardingProfileUserLocationCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileUserLocationCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profile_user_locations.ForwardingProfileUserLocationResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ForwardingProfileUserLocationResponseModel {
    #[serde(rename = "choice")]
    pub choice: UserLocationChoice,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ForwardingProfileUserLocationResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["choice", "description", "id", "name"];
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
        map.serialize_entry("choice", &self.choice)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ForwardingProfileUserLocationResponseModel {
    pub fn builder() -> ForwardingProfileUserLocationResponseModelBuilder {
        <ForwardingProfileUserLocationResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ForwardingProfileUserLocationResponseModelBuilder {
    choice: Option<UserLocationChoice>,
    description: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ForwardingProfileUserLocationResponseModelBuilder {
    pub fn choice(mut self, value: UserLocationChoice) -> Self {
        self.choice = Some(value);
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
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
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ForwardingProfileUserLocationResponseModel> {
        Ok(ForwardingProfileUserLocationResponseModel {
            choice: self
                .choice
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ForwardingProfileUserLocationResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileUserLocationResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ForwardingProfileUserLocationResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileUserLocationResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profile_user_locations.ForwardingProfileUserLocationUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ForwardingProfileUserLocationUpdateModel {
    #[serde(rename = "choice")]
    pub choice: UserLocationChoice,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ForwardingProfileUserLocationUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["choice", "description", "id", "name"];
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
        map.serialize_entry("choice", &self.choice)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ForwardingProfileUserLocationUpdateModel {
    pub fn builder() -> ForwardingProfileUserLocationUpdateModelBuilder {
        <ForwardingProfileUserLocationUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ForwardingProfileUserLocationUpdateModelBuilder {
    choice: Option<UserLocationChoice>,
    description: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ForwardingProfileUserLocationUpdateModelBuilder {
    pub fn choice(mut self, value: UserLocationChoice) -> Self {
        self.choice = Some(value);
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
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
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ForwardingProfileUserLocationUpdateModel> {
        Ok(ForwardingProfileUserLocationUpdateModel {
            choice: self
                .choice
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ForwardingProfileUserLocationUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileUserLocationUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ForwardingProfileUserLocationUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileUserLocationUpdateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profile_user_locations.UserLocationChoice`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct UserLocationChoice {
    #[serde(rename = "internal_host_detection", default)]
    pub internal_host_detection: Patch<UserLocationInternalHostDetection>,
    #[serde(rename = "ip_addresses", default)]
    pub ip_addresses: Patch<Vec<UserLocationIpEntry>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for UserLocationChoice {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["internal_host_detection", "ip_addresses"];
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
        if !self.internal_host_detection.is_unset() {
            map.serialize_entry("internal_host_detection", &self.internal_host_detection)?;
        }
        if !self.ip_addresses.is_unset() {
            map.serialize_entry("ip_addresses", &self.ip_addresses)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl UserLocationChoice {
    pub fn builder() -> UserLocationChoiceBuilder {
        <UserLocationChoiceBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct UserLocationChoiceBuilder {
    internal_host_detection: Patch<UserLocationInternalHostDetection>,
    ip_addresses: Patch<Vec<UserLocationIpEntry>>,
    extensions: Extensions<JsonValue>,
}
impl UserLocationChoiceBuilder {
    pub fn internal_host_detection(
        mut self,
        value: Patch<UserLocationInternalHostDetection>,
    ) -> Self {
        self.internal_host_detection = value;
        self
    }
    pub fn ip_addresses(mut self, value: Patch<Vec<UserLocationIpEntry>>) -> Self {
        self.ip_addresses = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<UserLocationChoice> {
        Ok(UserLocationChoice {
            internal_host_detection: self.internal_host_detection,
            ip_addresses: self.ip_addresses,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for UserLocationChoiceBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UserLocationChoiceBuilder([REDACTED])")
    }
}
impl fmt::Debug for UserLocationChoice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UserLocationChoice([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profile_user_locations.UserLocationInternalHostDetection`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct UserLocationInternalHostDetection {
    #[serde(rename = "fqdn", default)]
    pub fqdn: Patch<String>,
    #[serde(rename = "ip_address", default)]
    pub ip_address: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for UserLocationInternalHostDetection {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["fqdn", "ip_address"];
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
        if !self.fqdn.is_unset() {
            map.serialize_entry("fqdn", &self.fqdn)?;
        }
        if !self.ip_address.is_unset() {
            map.serialize_entry("ip_address", &self.ip_address)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl UserLocationInternalHostDetection {
    pub fn builder() -> UserLocationInternalHostDetectionBuilder {
        <UserLocationInternalHostDetectionBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct UserLocationInternalHostDetectionBuilder {
    fqdn: Patch<String>,
    ip_address: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl UserLocationInternalHostDetectionBuilder {
    pub fn fqdn(mut self, value: Patch<String>) -> Self {
        self.fqdn = value;
        self
    }
    pub fn ip_address(mut self, value: Patch<String>) -> Self {
        self.ip_address = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<UserLocationInternalHostDetection> {
        Ok(UserLocationInternalHostDetection {
            fqdn: self.fqdn,
            ip_address: self.ip_address,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for UserLocationInternalHostDetectionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UserLocationInternalHostDetectionBuilder([REDACTED])")
    }
}
impl fmt::Debug for UserLocationInternalHostDetection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UserLocationInternalHostDetection([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profile_user_locations.UserLocationIpEntry`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct UserLocationIpEntry {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for UserLocationIpEntry {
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
impl UserLocationIpEntry {
    pub fn builder() -> UserLocationIpEntryBuilder {
        <UserLocationIpEntryBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct UserLocationIpEntryBuilder {
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl UserLocationIpEntryBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<UserLocationIpEntry> {
        Ok(UserLocationIpEntry {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for UserLocationIpEntryBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UserLocationIpEntryBuilder([REDACTED])")
    }
}
impl fmt::Debug for UserLocationIpEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("UserLocationIpEntry([REDACTED])")
    }
}
