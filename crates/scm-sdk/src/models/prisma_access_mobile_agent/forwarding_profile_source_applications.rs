//! Generated from pinned pan-scm-sdk 0.15.1 schema (`scm.models.mobile_agent.forwarding_profile_source_applications`).
//! Regenerate with `python3 tools/generate_scm_models.py`; see package NOTICE.
#![allow(clippy::large_enum_variant, unused_imports)]
use super::super::support::{Extensions, TypedMap};
use crate::data::{FiniteNumber, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profile_source_applications.ForwardingProfileSourceApplicationBaseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ForwardingProfileSourceApplicationBaseModel {
    #[serde(rename = "applications")]
    pub applications: Vec<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ForwardingProfileSourceApplicationBaseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["applications", "description", "name"];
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
        map.serialize_entry("applications", &self.applications)?;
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
impl ForwardingProfileSourceApplicationBaseModel {
    pub fn builder() -> ForwardingProfileSourceApplicationBaseModelBuilder {
        <ForwardingProfileSourceApplicationBaseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ForwardingProfileSourceApplicationBaseModelBuilder {
    applications: Option<Vec<String>>,
    description: Patch<String>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ForwardingProfileSourceApplicationBaseModelBuilder {
    pub fn applications(mut self, value: Vec<String>) -> Self {
        self.applications = Some(value);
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
    pub fn build(self) -> crate::Result<ForwardingProfileSourceApplicationBaseModel> {
        Ok(ForwardingProfileSourceApplicationBaseModel {
            applications: self
                .applications
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ForwardingProfileSourceApplicationBaseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileSourceApplicationBaseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ForwardingProfileSourceApplicationBaseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileSourceApplicationBaseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profile_source_applications.ForwardingProfileSourceApplicationCreateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ForwardingProfileSourceApplicationCreateModel {
    #[serde(rename = "applications")]
    pub applications: Vec<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ForwardingProfileSourceApplicationCreateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["applications", "description", "name"];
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
        map.serialize_entry("applications", &self.applications)?;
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
impl ForwardingProfileSourceApplicationCreateModel {
    pub fn builder() -> ForwardingProfileSourceApplicationCreateModelBuilder {
        <ForwardingProfileSourceApplicationCreateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ForwardingProfileSourceApplicationCreateModelBuilder {
    applications: Option<Vec<String>>,
    description: Patch<String>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ForwardingProfileSourceApplicationCreateModelBuilder {
    pub fn applications(mut self, value: Vec<String>) -> Self {
        self.applications = Some(value);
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
    pub fn build(self) -> crate::Result<ForwardingProfileSourceApplicationCreateModel> {
        Ok(ForwardingProfileSourceApplicationCreateModel {
            applications: self
                .applications
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for ForwardingProfileSourceApplicationCreateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileSourceApplicationCreateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ForwardingProfileSourceApplicationCreateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileSourceApplicationCreateModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profile_source_applications.ForwardingProfileSourceApplicationResponseModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ForwardingProfileSourceApplicationResponseModel {
    #[serde(rename = "applications")]
    pub applications: Vec<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ForwardingProfileSourceApplicationResponseModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["applications", "description", "id", "name"];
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
        map.serialize_entry("applications", &self.applications)?;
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
impl ForwardingProfileSourceApplicationResponseModel {
    pub fn builder() -> ForwardingProfileSourceApplicationResponseModelBuilder {
        <ForwardingProfileSourceApplicationResponseModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ForwardingProfileSourceApplicationResponseModelBuilder {
    applications: Option<Vec<String>>,
    description: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ForwardingProfileSourceApplicationResponseModelBuilder {
    pub fn applications(mut self, value: Vec<String>) -> Self {
        self.applications = Some(value);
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
    pub fn build(self) -> crate::Result<ForwardingProfileSourceApplicationResponseModel> {
        Ok(ForwardingProfileSourceApplicationResponseModel {
            applications: self
                .applications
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
impl fmt::Debug for ForwardingProfileSourceApplicationResponseModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileSourceApplicationResponseModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ForwardingProfileSourceApplicationResponseModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileSourceApplicationResponseModel([REDACTED])")
    }
}

/// Native typed contract derived from pan-scm-sdk 0.15.1 (`scm.models.mobile_agent.forwarding_profile_source_applications.ForwardingProfileSourceApplicationUpdateModel`).
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ForwardingProfileSourceApplicationUpdateModel {
    #[serde(rename = "applications")]
    pub applications: Vec<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ForwardingProfileSourceApplicationUpdateModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["applications", "description", "id", "name"];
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
        map.serialize_entry("applications", &self.applications)?;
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
impl ForwardingProfileSourceApplicationUpdateModel {
    pub fn builder() -> ForwardingProfileSourceApplicationUpdateModelBuilder {
        <ForwardingProfileSourceApplicationUpdateModelBuilder as Default>::default()
    }
}
#[derive(Default)]
pub struct ForwardingProfileSourceApplicationUpdateModelBuilder {
    applications: Option<Vec<String>>,
    description: Patch<String>,
    id: Option<String>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl ForwardingProfileSourceApplicationUpdateModelBuilder {
    pub fn applications(mut self, value: Vec<String>) -> Self {
        self.applications = Some(value);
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
    pub fn build(self) -> crate::Result<ForwardingProfileSourceApplicationUpdateModel> {
        Ok(ForwardingProfileSourceApplicationUpdateModel {
            applications: self
                .applications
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
impl fmt::Debug for ForwardingProfileSourceApplicationUpdateModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileSourceApplicationUpdateModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for ForwardingProfileSourceApplicationUpdateModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ForwardingProfileSourceApplicationUpdateModel([REDACTED])")
    }
}
