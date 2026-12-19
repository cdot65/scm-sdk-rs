//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.mobile_agent.agent_versions`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_versions.AgentVersionModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AgentVersionModel {
    #[serde(rename = "is_recommended", default)]
    pub is_recommended: Patch<bool>,
    #[serde(rename = "release_date", default)]
    pub release_date: Patch<String>,
    #[serde(rename = "version")]
    pub version: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AgentVersionModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["is_recommended", "release_date", "version"];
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
        if !self.is_recommended.is_unset() {
            map.serialize_entry("is_recommended", &self.is_recommended)?;
        }
        if !self.release_date.is_unset() {
            map.serialize_entry("release_date", &self.release_date)?;
        }
        map.serialize_entry("version", &self.version)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AgentVersionModel {
    pub fn builder() -> AgentVersionModelBuilder {
        <AgentVersionModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AgentVersionModelBuilder {
    is_recommended: Patch<bool>,
    release_date: Patch<String>,
    version: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl AgentVersionModelBuilder {
    pub fn is_recommended(mut self, value: Patch<bool>) -> Self {
        self.is_recommended = value;
        self
    }
    pub fn release_date(mut self, value: Patch<String>) -> Self {
        self.release_date = value;
        self
    }
    pub fn version(mut self, value: String) -> Self {
        self.version = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AgentVersionModel> {
        Ok(AgentVersionModel {
            is_recommended: self.is_recommended,
            release_date: self.release_date,
            version: self
                .version
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AgentVersionModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentVersionModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AgentVersionModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentVersionModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.agent_versions.AgentVersionsModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AgentVersionsModel {
    #[serde(rename = "agent_versions")]
    pub agent_versions: Vec<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AgentVersionsModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["agent_versions"];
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
        map.serialize_entry("agent_versions", &self.agent_versions)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AgentVersionsModel {
    pub fn builder() -> AgentVersionsModelBuilder {
        <AgentVersionsModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct AgentVersionsModelBuilder {
    agent_versions: Option<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl AgentVersionsModelBuilder {
    pub fn agent_versions(mut self, value: Vec<String>) -> Self {
        self.agent_versions = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AgentVersionsModel> {
        Ok(AgentVersionsModel {
            agent_versions: self
                .agent_versions
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for AgentVersionsModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentVersionsModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for AgentVersionsModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AgentVersionsModel([REDACTED])")
    }
}
