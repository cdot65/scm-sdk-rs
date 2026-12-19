//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.mobile_agent.forwarding_profile_regional_and_custom_proxies`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profile_regional_and_custom_proxies.RegionalProxyConnectivityName`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RegionalProxyConnectivityName {
    Tunnel,
    Proxy,
    Adns,
    Masque,
    Unknown(String),
}
impl RegionalProxyConnectivityName {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Tunnel => "tunnel",
            Self::Proxy => "proxy",
            Self::Adns => "adns",
            Self::Masque => "masque",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for RegionalProxyConnectivityName {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for RegionalProxyConnectivityName {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "tunnel" => Self::Tunnel,
            "proxy" => Self::Proxy,
            "adns" => Self::Adns,
            "masque" => Self::Masque,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for RegionalProxyConnectivityName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RegionalProxyConnectivityName([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profile_regional_and_custom_proxies.RegionalProxyFallbackOption`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RegionalProxyFallbackOption {
    FailOpen,
    FailSafe,
    Unknown(String),
}
impl RegionalProxyFallbackOption {
    pub fn as_str(&self) -> &str {
        match self {
            Self::FailOpen => "fail-open",
            Self::FailSafe => "fail-safe",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for RegionalProxyFallbackOption {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for RegionalProxyFallbackOption {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "fail-open" => Self::FailOpen,
            "fail-safe" => Self::FailSafe,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for RegionalProxyFallbackOption {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RegionalProxyFallbackOption([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profile_regional_and_custom_proxies.RegionalProxyLocationPreference`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RegionalProxyLocationPreference {
    BestAvailablePaLocation,
    SpecificPaLocation,
    Unknown(String),
}
impl RegionalProxyLocationPreference {
    pub fn as_str(&self) -> &str {
        match self {
            Self::BestAvailablePaLocation => "best-available-pa-location",
            Self::SpecificPaLocation => "specific-pa-location",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for RegionalProxyLocationPreference {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for RegionalProxyLocationPreference {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "best-available-pa-location" => Self::BestAvailablePaLocation,
            "specific-pa-location" => Self::SpecificPaLocation,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for RegionalProxyLocationPreference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RegionalProxyLocationPreference([REDACTED])")
    }
}

/// Native typed enum derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profile_regional_and_custom_proxies.RegionalProxyType`).
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RegionalProxyType {
    GpAndPac,
    ZtnaAgent,
    Unknown(String),
}
impl RegionalProxyType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::GpAndPac => "gp-and-pac",
            Self::ZtnaAgent => "ztna-agent",
            Self::Unknown(value) => value.as_str(),
        }
    }
}
impl Serialize for RegionalProxyType {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for RegionalProxyType {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Ok(match value.as_str() {
            "gp-and-pac" => Self::GpAndPac,
            "ztna-agent" => Self::ZtnaAgent,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for RegionalProxyType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RegionalProxyType([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profile_regional_and_custom_proxies.ForwardingProfileRegionalAndCustomProxyBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ForwardingProfileRegionalAndCustomProxyBaseModel {
    #[serde(rename = "connectivity_preference", default)]
    pub connectivity_preference: Patch<Vec<RegionalProxyConnectivityPreference>>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "fallback_option", default)]
    pub fallback_option: Patch<RegionalProxyFallbackOption>,
    #[serde(rename = "location_preference", default)]
    pub location_preference: Patch<RegionalProxyLocationPreference>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "prisma_access_locations", default)]
    pub prisma_access_locations: Patch<Vec<RegionalProxyPrismaAccessLocation>>,
    #[serde(rename = "proxy_1", default)]
    pub proxy_1: Patch<RegionalProxyServer>,
    #[serde(rename = "proxy_2", default)]
    pub proxy_2: Patch<RegionalProxyServer>,
    #[serde(rename = "type", default)]
    pub r#type: Optional<RegionalProxyType>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ForwardingProfileRegionalAndCustomProxyBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "connectivity_preference",
            "description",
            "fallback_option",
            "location_preference",
            "name",
            "prisma_access_locations",
            "proxy_1",
            "proxy_2",
            "type",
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
        if !self.connectivity_preference.is_unset() {
            map.serialize_entry("connectivity_preference", &self.connectivity_preference)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.fallback_option.is_unset() {
            map.serialize_entry("fallback_option", &self.fallback_option)?;
        }
        if !self.location_preference.is_unset() {
            map.serialize_entry("location_preference", &self.location_preference)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.prisma_access_locations.is_unset() {
            map.serialize_entry("prisma_access_locations", &self.prisma_access_locations)?;
        }
        if !self.proxy_1.is_unset() {
            map.serialize_entry("proxy_1", &self.proxy_1)?;
        }
        if !self.proxy_2.is_unset() {
            map.serialize_entry("proxy_2", &self.proxy_2)?;
        }
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ForwardingProfileRegionalAndCustomProxyBaseModel {
    pub fn builder() -> ForwardingProfileRegionalAndCustomProxyBaseModelBuilder {
        <ForwardingProfileRegionalAndCustomProxyBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ForwardingProfileRegionalAndCustomProxyBaseModelBuilder {
    connectivity_preference: Patch<Vec<RegionalProxyConnectivityPreference>>,
    description: Patch<String>,
    fallback_option: Patch<RegionalProxyFallbackOption>,
    location_preference: Patch<RegionalProxyLocationPreference>,
    name: Option<String>,
    prisma_access_locations: Patch<Vec<RegionalProxyPrismaAccessLocation>>,
    proxy_1: Patch<RegionalProxyServer>,
    proxy_2: Patch<RegionalProxyServer>,
    r#type: Optional<RegionalProxyType>,
    extensions: Extensions<JsonValue>,
}
impl ForwardingProfileRegionalAndCustomProxyBaseModelBuilder {
    pub fn connectivity_preference(
        mut self,
        value: Patch<Vec<RegionalProxyConnectivityPreference>>,
    ) -> Self {
        self.connectivity_preference = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn fallback_option(mut self, value: Patch<RegionalProxyFallbackOption>) -> Self {
        self.fallback_option = value;
        self
    }
    pub fn location_preference(mut self, value: Patch<RegionalProxyLocationPreference>) -> Self {
        self.location_preference = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn prisma_access_locations(
        mut self,
        value: Patch<Vec<RegionalProxyPrismaAccessLocation>>,
    ) -> Self {
        self.prisma_access_locations = value;
        self
    }
    pub fn proxy_1(mut self, value: Patch<RegionalProxyServer>) -> Self {
        self.proxy_1 = value;
        self
    }
    pub fn proxy_2(mut self, value: Patch<RegionalProxyServer>) -> Self {
        self.proxy_2 = value;
        self
    }
    pub fn r#type(mut self, value: Optional<RegionalProxyType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ForwardingProfileRegionalAndCustomProxyBaseModel> {
        Ok(ForwardingProfileRegionalAndCustomProxyBaseModel {
            connectivity_preference: self.connectivity_preference,
            description: self.description,
            fallback_option: self.fallback_option,
            location_preference: self.location_preference,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            prisma_access_locations: self.prisma_access_locations,
            proxy_1: self.proxy_1,
            proxy_2: self.proxy_2,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ForwardingProfileRegionalAndCustomProxyBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileRegionalAndCustomProxyBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ForwardingProfileRegionalAndCustomProxyBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileRegionalAndCustomProxyBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profile_regional_and_custom_proxies.ForwardingProfileRegionalAndCustomProxyCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ForwardingProfileRegionalAndCustomProxyCreateModel {
    #[serde(rename = "connectivity_preference", default)]
    pub connectivity_preference: Patch<Vec<RegionalProxyConnectivityPreference>>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "fallback_option", default)]
    pub fallback_option: Patch<RegionalProxyFallbackOption>,
    #[serde(rename = "location_preference", default)]
    pub location_preference: Patch<RegionalProxyLocationPreference>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "prisma_access_locations", default)]
    pub prisma_access_locations: Patch<Vec<RegionalProxyPrismaAccessLocation>>,
    #[serde(rename = "proxy_1", default)]
    pub proxy_1: Patch<RegionalProxyServer>,
    #[serde(rename = "proxy_2", default)]
    pub proxy_2: Patch<RegionalProxyServer>,
    #[serde(rename = "type", default)]
    pub r#type: Optional<RegionalProxyType>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ForwardingProfileRegionalAndCustomProxyCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "connectivity_preference",
            "description",
            "fallback_option",
            "location_preference",
            "name",
            "prisma_access_locations",
            "proxy_1",
            "proxy_2",
            "type",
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
        if !self.connectivity_preference.is_unset() {
            map.serialize_entry("connectivity_preference", &self.connectivity_preference)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.fallback_option.is_unset() {
            map.serialize_entry("fallback_option", &self.fallback_option)?;
        }
        if !self.location_preference.is_unset() {
            map.serialize_entry("location_preference", &self.location_preference)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.prisma_access_locations.is_unset() {
            map.serialize_entry("prisma_access_locations", &self.prisma_access_locations)?;
        }
        if !self.proxy_1.is_unset() {
            map.serialize_entry("proxy_1", &self.proxy_1)?;
        }
        if !self.proxy_2.is_unset() {
            map.serialize_entry("proxy_2", &self.proxy_2)?;
        }
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ForwardingProfileRegionalAndCustomProxyCreateModel {
    pub fn builder() -> ForwardingProfileRegionalAndCustomProxyCreateModelBuilder {
        <ForwardingProfileRegionalAndCustomProxyCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ForwardingProfileRegionalAndCustomProxyCreateModelBuilder {
    connectivity_preference: Patch<Vec<RegionalProxyConnectivityPreference>>,
    description: Patch<String>,
    fallback_option: Patch<RegionalProxyFallbackOption>,
    location_preference: Patch<RegionalProxyLocationPreference>,
    name: Option<String>,
    prisma_access_locations: Patch<Vec<RegionalProxyPrismaAccessLocation>>,
    proxy_1: Patch<RegionalProxyServer>,
    proxy_2: Patch<RegionalProxyServer>,
    r#type: Optional<RegionalProxyType>,
    extensions: Extensions<JsonValue>,
}
impl ForwardingProfileRegionalAndCustomProxyCreateModelBuilder {
    pub fn connectivity_preference(
        mut self,
        value: Patch<Vec<RegionalProxyConnectivityPreference>>,
    ) -> Self {
        self.connectivity_preference = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn fallback_option(mut self, value: Patch<RegionalProxyFallbackOption>) -> Self {
        self.fallback_option = value;
        self
    }
    pub fn location_preference(mut self, value: Patch<RegionalProxyLocationPreference>) -> Self {
        self.location_preference = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn prisma_access_locations(
        mut self,
        value: Patch<Vec<RegionalProxyPrismaAccessLocation>>,
    ) -> Self {
        self.prisma_access_locations = value;
        self
    }
    pub fn proxy_1(mut self, value: Patch<RegionalProxyServer>) -> Self {
        self.proxy_1 = value;
        self
    }
    pub fn proxy_2(mut self, value: Patch<RegionalProxyServer>) -> Self {
        self.proxy_2 = value;
        self
    }
    pub fn r#type(mut self, value: Optional<RegionalProxyType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ForwardingProfileRegionalAndCustomProxyCreateModel> {
        Ok(ForwardingProfileRegionalAndCustomProxyCreateModel {
            connectivity_preference: self.connectivity_preference,
            description: self.description,
            fallback_option: self.fallback_option,
            location_preference: self.location_preference,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            prisma_access_locations: self.prisma_access_locations,
            proxy_1: self.proxy_1,
            proxy_2: self.proxy_2,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ForwardingProfileRegionalAndCustomProxyCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileRegionalAndCustomProxyCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ForwardingProfileRegionalAndCustomProxyCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileRegionalAndCustomProxyCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profile_regional_and_custom_proxies.ForwardingProfileRegionalAndCustomProxyResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ForwardingProfileRegionalAndCustomProxyResponseModel {
    #[serde(rename = "connectivity_preference", default)]
    pub connectivity_preference: Patch<Vec<RegionalProxyConnectivityPreference>>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "fallback_option", default)]
    pub fallback_option: Patch<RegionalProxyFallbackOption>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "location_preference", default)]
    pub location_preference: Patch<RegionalProxyLocationPreference>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "prisma_access_locations", default)]
    pub prisma_access_locations: Patch<Vec<RegionalProxyPrismaAccessLocation>>,
    #[serde(rename = "proxy_1", default)]
    pub proxy_1: Patch<RegionalProxyServer>,
    #[serde(rename = "proxy_2", default)]
    pub proxy_2: Patch<RegionalProxyServer>,
    #[serde(rename = "type", default)]
    pub r#type: Optional<RegionalProxyType>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ForwardingProfileRegionalAndCustomProxyResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "connectivity_preference",
            "description",
            "fallback_option",
            "id",
            "location_preference",
            "name",
            "prisma_access_locations",
            "proxy_1",
            "proxy_2",
            "type",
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
        if !self.connectivity_preference.is_unset() {
            map.serialize_entry("connectivity_preference", &self.connectivity_preference)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.fallback_option.is_unset() {
            map.serialize_entry("fallback_option", &self.fallback_option)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.location_preference.is_unset() {
            map.serialize_entry("location_preference", &self.location_preference)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.prisma_access_locations.is_unset() {
            map.serialize_entry("prisma_access_locations", &self.prisma_access_locations)?;
        }
        if !self.proxy_1.is_unset() {
            map.serialize_entry("proxy_1", &self.proxy_1)?;
        }
        if !self.proxy_2.is_unset() {
            map.serialize_entry("proxy_2", &self.proxy_2)?;
        }
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ForwardingProfileRegionalAndCustomProxyResponseModel {
    pub fn builder() -> ForwardingProfileRegionalAndCustomProxyResponseModelBuilder {
        <ForwardingProfileRegionalAndCustomProxyResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ForwardingProfileRegionalAndCustomProxyResponseModelBuilder {
    connectivity_preference: Patch<Vec<RegionalProxyConnectivityPreference>>,
    description: Patch<String>,
    fallback_option: Patch<RegionalProxyFallbackOption>,
    id: Option<String>,
    location_preference: Patch<RegionalProxyLocationPreference>,
    name: Option<String>,
    prisma_access_locations: Patch<Vec<RegionalProxyPrismaAccessLocation>>,
    proxy_1: Patch<RegionalProxyServer>,
    proxy_2: Patch<RegionalProxyServer>,
    r#type: Optional<RegionalProxyType>,
    extensions: Extensions<JsonValue>,
}
impl ForwardingProfileRegionalAndCustomProxyResponseModelBuilder {
    pub fn connectivity_preference(
        mut self,
        value: Patch<Vec<RegionalProxyConnectivityPreference>>,
    ) -> Self {
        self.connectivity_preference = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn fallback_option(mut self, value: Patch<RegionalProxyFallbackOption>) -> Self {
        self.fallback_option = value;
        self
    }
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn location_preference(mut self, value: Patch<RegionalProxyLocationPreference>) -> Self {
        self.location_preference = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn prisma_access_locations(
        mut self,
        value: Patch<Vec<RegionalProxyPrismaAccessLocation>>,
    ) -> Self {
        self.prisma_access_locations = value;
        self
    }
    pub fn proxy_1(mut self, value: Patch<RegionalProxyServer>) -> Self {
        self.proxy_1 = value;
        self
    }
    pub fn proxy_2(mut self, value: Patch<RegionalProxyServer>) -> Self {
        self.proxy_2 = value;
        self
    }
    pub fn r#type(mut self, value: Optional<RegionalProxyType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ForwardingProfileRegionalAndCustomProxyResponseModel> {
        Ok(ForwardingProfileRegionalAndCustomProxyResponseModel {
            connectivity_preference: self.connectivity_preference,
            description: self.description,
            fallback_option: self.fallback_option,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            location_preference: self.location_preference,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            prisma_access_locations: self.prisma_access_locations,
            proxy_1: self.proxy_1,
            proxy_2: self.proxy_2,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ForwardingProfileRegionalAndCustomProxyResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileRegionalAndCustomProxyResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ForwardingProfileRegionalAndCustomProxyResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileRegionalAndCustomProxyResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profile_regional_and_custom_proxies.ForwardingProfileRegionalAndCustomProxyUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ForwardingProfileRegionalAndCustomProxyUpdateModel {
    #[serde(rename = "connectivity_preference", default)]
    pub connectivity_preference: Patch<Vec<RegionalProxyConnectivityPreference>>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "fallback_option", default)]
    pub fallback_option: Patch<RegionalProxyFallbackOption>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "location_preference", default)]
    pub location_preference: Patch<RegionalProxyLocationPreference>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "prisma_access_locations", default)]
    pub prisma_access_locations: Patch<Vec<RegionalProxyPrismaAccessLocation>>,
    #[serde(rename = "proxy_1", default)]
    pub proxy_1: Patch<RegionalProxyServer>,
    #[serde(rename = "proxy_2", default)]
    pub proxy_2: Patch<RegionalProxyServer>,
    #[serde(rename = "type", default)]
    pub r#type: Optional<RegionalProxyType>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ForwardingProfileRegionalAndCustomProxyUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "connectivity_preference",
            "description",
            "fallback_option",
            "id",
            "location_preference",
            "name",
            "prisma_access_locations",
            "proxy_1",
            "proxy_2",
            "type",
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
        if !self.connectivity_preference.is_unset() {
            map.serialize_entry("connectivity_preference", &self.connectivity_preference)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.fallback_option.is_unset() {
            map.serialize_entry("fallback_option", &self.fallback_option)?;
        }
        map.serialize_entry("id", &self.id)?;
        if !self.location_preference.is_unset() {
            map.serialize_entry("location_preference", &self.location_preference)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.prisma_access_locations.is_unset() {
            map.serialize_entry("prisma_access_locations", &self.prisma_access_locations)?;
        }
        if !self.proxy_1.is_unset() {
            map.serialize_entry("proxy_1", &self.proxy_1)?;
        }
        if !self.proxy_2.is_unset() {
            map.serialize_entry("proxy_2", &self.proxy_2)?;
        }
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ForwardingProfileRegionalAndCustomProxyUpdateModel {
    pub fn builder() -> ForwardingProfileRegionalAndCustomProxyUpdateModelBuilder {
        <ForwardingProfileRegionalAndCustomProxyUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ForwardingProfileRegionalAndCustomProxyUpdateModelBuilder {
    connectivity_preference: Patch<Vec<RegionalProxyConnectivityPreference>>,
    description: Patch<String>,
    fallback_option: Patch<RegionalProxyFallbackOption>,
    id: Option<String>,
    location_preference: Patch<RegionalProxyLocationPreference>,
    name: Option<String>,
    prisma_access_locations: Patch<Vec<RegionalProxyPrismaAccessLocation>>,
    proxy_1: Patch<RegionalProxyServer>,
    proxy_2: Patch<RegionalProxyServer>,
    r#type: Optional<RegionalProxyType>,
    extensions: Extensions<JsonValue>,
}
impl ForwardingProfileRegionalAndCustomProxyUpdateModelBuilder {
    pub fn connectivity_preference(
        mut self,
        value: Patch<Vec<RegionalProxyConnectivityPreference>>,
    ) -> Self {
        self.connectivity_preference = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn fallback_option(mut self, value: Patch<RegionalProxyFallbackOption>) -> Self {
        self.fallback_option = value;
        self
    }
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn location_preference(mut self, value: Patch<RegionalProxyLocationPreference>) -> Self {
        self.location_preference = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn prisma_access_locations(
        mut self,
        value: Patch<Vec<RegionalProxyPrismaAccessLocation>>,
    ) -> Self {
        self.prisma_access_locations = value;
        self
    }
    pub fn proxy_1(mut self, value: Patch<RegionalProxyServer>) -> Self {
        self.proxy_1 = value;
        self
    }
    pub fn proxy_2(mut self, value: Patch<RegionalProxyServer>) -> Self {
        self.proxy_2 = value;
        self
    }
    pub fn r#type(mut self, value: Optional<RegionalProxyType>) -> Self {
        self.r#type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ForwardingProfileRegionalAndCustomProxyUpdateModel> {
        Ok(ForwardingProfileRegionalAndCustomProxyUpdateModel {
            connectivity_preference: self.connectivity_preference,
            description: self.description,
            fallback_option: self.fallback_option,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            location_preference: self.location_preference,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            prisma_access_locations: self.prisma_access_locations,
            proxy_1: self.proxy_1,
            proxy_2: self.proxy_2,
            r#type: self.r#type,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ForwardingProfileRegionalAndCustomProxyUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileRegionalAndCustomProxyUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ForwardingProfileRegionalAndCustomProxyUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileRegionalAndCustomProxyUpdateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profile_regional_and_custom_proxies.RegionalProxyConnectivityPreference`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RegionalProxyConnectivityPreference {
    #[serde(rename = "enabled", default)]
    pub enabled: Patch<bool>,
    #[serde(rename = "name")]
    pub name: RegionalProxyConnectivityName,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RegionalProxyConnectivityPreference {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["enabled", "name"];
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
        if !self.enabled.is_unset() {
            map.serialize_entry("enabled", &self.enabled)?;
        }
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RegionalProxyConnectivityPreference {
    pub fn builder() -> RegionalProxyConnectivityPreferenceBuilder {
        <RegionalProxyConnectivityPreferenceBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RegionalProxyConnectivityPreferenceBuilder {
    enabled: Patch<bool>,
    name: Option<RegionalProxyConnectivityName>,
    extensions: Extensions<JsonValue>,
}
impl RegionalProxyConnectivityPreferenceBuilder {
    pub fn enabled(mut self, value: Patch<bool>) -> Self {
        self.enabled = value;
        self
    }
    pub fn name(mut self, value: RegionalProxyConnectivityName) -> Self {
        self.name = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<RegionalProxyConnectivityPreference> {
        Ok(RegionalProxyConnectivityPreference {
            enabled: self.enabled,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RegionalProxyConnectivityPreferenceBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RegionalProxyConnectivityPreferenceBuilder([REDACTED])")
    }
}
impl fmt::Debug for RegionalProxyConnectivityPreference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RegionalProxyConnectivityPreference([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profile_regional_and_custom_proxies.RegionalProxyPrismaAccessLocation`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RegionalProxyPrismaAccessLocation {
    #[serde(rename = "locations", default)]
    pub locations: Patch<Vec<String>>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RegionalProxyPrismaAccessLocation {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["locations", "name"];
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
        if !self.locations.is_unset() {
            map.serialize_entry("locations", &self.locations)?;
        }
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RegionalProxyPrismaAccessLocation {
    pub fn builder() -> RegionalProxyPrismaAccessLocationBuilder {
        <RegionalProxyPrismaAccessLocationBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RegionalProxyPrismaAccessLocationBuilder {
    locations: Patch<Vec<String>>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl RegionalProxyPrismaAccessLocationBuilder {
    pub fn locations(mut self, value: Patch<Vec<String>>) -> Self {
        self.locations = value;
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
    pub fn build(self) -> crate::Result<RegionalProxyPrismaAccessLocation> {
        Ok(RegionalProxyPrismaAccessLocation {
            locations: self.locations,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RegionalProxyPrismaAccessLocationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RegionalProxyPrismaAccessLocationBuilder([REDACTED])")
    }
}
impl fmt::Debug for RegionalProxyPrismaAccessLocation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RegionalProxyPrismaAccessLocation([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profile_regional_and_custom_proxies.RegionalProxyServer`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct RegionalProxyServer {
    #[serde(rename = "fqdn", default)]
    pub fqdn: Patch<String>,
    #[serde(rename = "location", default)]
    pub location: Patch<String>,
    #[serde(rename = "port", default)]
    pub port: Patch<i64>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for RegionalProxyServer {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["fqdn", "location", "port"];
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
        if !self.location.is_unset() {
            map.serialize_entry("location", &self.location)?;
        }
        if !self.port.is_unset() {
            map.serialize_entry("port", &self.port)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl RegionalProxyServer {
    pub fn builder() -> RegionalProxyServerBuilder {
        <RegionalProxyServerBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct RegionalProxyServerBuilder {
    fqdn: Patch<String>,
    location: Patch<String>,
    port: Patch<i64>,
    extensions: Extensions<JsonValue>,
}
impl RegionalProxyServerBuilder {
    pub fn fqdn(mut self, value: Patch<String>) -> Self {
        self.fqdn = value;
        self
    }
    pub fn location(mut self, value: Patch<String>) -> Self {
        self.location = value;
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
    pub fn build(self) -> crate::Result<RegionalProxyServer> {
        Ok(RegionalProxyServer {
            fqdn: self.fqdn,
            location: self.location,
            port: self.port,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for RegionalProxyServerBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RegionalProxyServerBuilder([REDACTED])")
    }
}
impl fmt::Debug for RegionalProxyServer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RegionalProxyServer([REDACTED])")
    }
}
