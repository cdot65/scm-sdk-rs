//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.mobile_agent.global_settings`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.global_settings.GlobalSettingsBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GlobalSettingsBaseModel {
    #[serde(rename = "agent_version", default)]
    pub agent_version: Patch<String>,
    #[serde(rename = "manual_gateway", default)]
    pub manual_gateway: Patch<ManualGateway>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GlobalSettingsBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["agent_version", "manual_gateway"];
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
        if !self.agent_version.is_unset() {
            map.serialize_entry("agent_version", &self.agent_version)?;
        }
        if !self.manual_gateway.is_unset() {
            map.serialize_entry("manual_gateway", &self.manual_gateway)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GlobalSettingsBaseModel {
    pub fn builder() -> GlobalSettingsBaseModelBuilder {
        <GlobalSettingsBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct GlobalSettingsBaseModelBuilder {
    agent_version: Patch<String>,
    manual_gateway: Patch<ManualGateway>,
    extensions: Extensions<JsonValue>,
}
impl GlobalSettingsBaseModelBuilder {
    pub fn agent_version(mut self, value: Patch<String>) -> Self {
        self.agent_version = value;
        self
    }
    pub fn manual_gateway(mut self, value: Patch<ManualGateway>) -> Self {
        self.manual_gateway = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GlobalSettingsBaseModel> {
        Ok(GlobalSettingsBaseModel {
            agent_version: self.agent_version,
            manual_gateway: self.manual_gateway,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for GlobalSettingsBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GlobalSettingsBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for GlobalSettingsBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GlobalSettingsBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.global_settings.GlobalSettingsResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GlobalSettingsResponseModel {
    #[serde(rename = "agent_version", default)]
    pub agent_version: Patch<String>,
    #[serde(rename = "manual_gateway", default)]
    pub manual_gateway: Patch<ManualGateway>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GlobalSettingsResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["agent_version", "manual_gateway"];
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
        if !self.agent_version.is_unset() {
            map.serialize_entry("agent_version", &self.agent_version)?;
        }
        if !self.manual_gateway.is_unset() {
            map.serialize_entry("manual_gateway", &self.manual_gateway)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GlobalSettingsResponseModel {
    pub fn builder() -> GlobalSettingsResponseModelBuilder {
        <GlobalSettingsResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct GlobalSettingsResponseModelBuilder {
    agent_version: Patch<String>,
    manual_gateway: Patch<ManualGateway>,
    extensions: Extensions<JsonValue>,
}
impl GlobalSettingsResponseModelBuilder {
    pub fn agent_version(mut self, value: Patch<String>) -> Self {
        self.agent_version = value;
        self
    }
    pub fn manual_gateway(mut self, value: Patch<ManualGateway>) -> Self {
        self.manual_gateway = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GlobalSettingsResponseModel> {
        Ok(GlobalSettingsResponseModel {
            agent_version: self.agent_version,
            manual_gateway: self.manual_gateway,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for GlobalSettingsResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GlobalSettingsResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for GlobalSettingsResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GlobalSettingsResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.global_settings.GlobalSettingsUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GlobalSettingsUpdateModel {
    #[serde(rename = "agent_version", default)]
    pub agent_version: Patch<String>,
    #[serde(rename = "manual_gateway", default)]
    pub manual_gateway: Patch<ManualGateway>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GlobalSettingsUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["agent_version", "manual_gateway"];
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
        if !self.agent_version.is_unset() {
            map.serialize_entry("agent_version", &self.agent_version)?;
        }
        if !self.manual_gateway.is_unset() {
            map.serialize_entry("manual_gateway", &self.manual_gateway)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GlobalSettingsUpdateModel {
    pub fn builder() -> GlobalSettingsUpdateModelBuilder {
        <GlobalSettingsUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct GlobalSettingsUpdateModelBuilder {
    agent_version: Patch<String>,
    manual_gateway: Patch<ManualGateway>,
    extensions: Extensions<JsonValue>,
}
impl GlobalSettingsUpdateModelBuilder {
    pub fn agent_version(mut self, value: Patch<String>) -> Self {
        self.agent_version = value;
        self
    }
    pub fn manual_gateway(mut self, value: Patch<ManualGateway>) -> Self {
        self.manual_gateway = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GlobalSettingsUpdateModel> {
        Ok(GlobalSettingsUpdateModel {
            agent_version: self.agent_version,
            manual_gateway: self.manual_gateway,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for GlobalSettingsUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GlobalSettingsUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for GlobalSettingsUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GlobalSettingsUpdateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.global_settings.ManualGateway`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ManualGateway {
    #[serde(rename = "region", default)]
    pub region: Patch<Vec<ManualGatewayRegion>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ManualGateway {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["region"];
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
        if !self.region.is_unset() {
            map.serialize_entry("region", &self.region)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ManualGateway {
    pub fn builder() -> ManualGatewayBuilder {
        <ManualGatewayBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ManualGatewayBuilder {
    region: Patch<Vec<ManualGatewayRegion>>,
    extensions: Extensions<JsonValue>,
}
impl ManualGatewayBuilder {
    pub fn region(mut self, value: Patch<Vec<ManualGatewayRegion>>) -> Self {
        self.region = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ManualGateway> {
        Ok(ManualGateway {
            region: self.region,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ManualGatewayBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ManualGatewayBuilder([REDACTED])")
    }
}
impl fmt::Debug for ManualGateway {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ManualGateway([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.global_settings.ManualGatewayRegion`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ManualGatewayRegion {
    #[serde(rename = "locations", default)]
    pub locations: Patch<Vec<String>>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ManualGatewayRegion {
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
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ManualGatewayRegion {
    pub fn builder() -> ManualGatewayRegionBuilder {
        <ManualGatewayRegionBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ManualGatewayRegionBuilder {
    locations: Patch<Vec<String>>,
    name: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl ManualGatewayRegionBuilder {
    pub fn locations(mut self, value: Patch<Vec<String>>) -> Self {
        self.locations = value;
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ManualGatewayRegion> {
        Ok(ManualGatewayRegion {
            locations: self.locations,
            name: self.name,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ManualGatewayRegionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ManualGatewayRegionBuilder([REDACTED])")
    }
}
impl fmt::Debug for ManualGatewayRegion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ManualGatewayRegion([REDACTED])")
    }
}
