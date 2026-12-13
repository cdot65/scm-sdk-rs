//! Generated native models. Regenerate with tools/generate_models.py.
#![allow(clippy::large_enum_variant)]
#![allow(unused_imports)]
use super::support::*;
use super::*;
use crate::data::{FiniteNumber, JsonObject, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract for frozen schema `s008757`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IamScope {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "description")]
    pub description: String,
    #[serde(rename = "resources")]
    pub resources: Vec<IamScopeResource>,
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(rename = "id")]
    pub id: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IamScope {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "description", "resources", "tsg_id", "id"];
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
        map.serialize_entry("description", &self.description)?;
        map.serialize_entry("resources", &self.resources)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("id", &self.id)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IamScope {
    pub fn builder() -> IamScopeBuilder {
        IamScopeBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008757";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct IamScopeBuilder {
    name: Option<String>,
    description: Option<String>,
    resources: Option<Vec<IamScopeResource>>,
    tsg_id: Option<String>,
    id: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl IamScopeBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn resources(mut self, value: Vec<IamScopeResource>) -> Self {
        self.resources = Some(value);
        self
    }
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IamScope> {
        Ok(IamScope {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            resources: self
                .resources
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<IamScope> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        IamScope::parse(value, mode)
    }
}
impl fmt::Debug for IamScopeBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IamScopeBuilder([REDACTED])")
    }
}
impl fmt::Debug for IamScope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IamScope([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008750`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IamScopeResource {
    #[serde(rename = "resource_type")]
    pub resource_type: String,
    #[serde(rename = "resource_id")]
    pub resource_id: String,
    #[serde(rename = "metadata", default)]
    pub metadata: Optional<Vec<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IamScopeResource {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["resource_type", "resource_id", "metadata"];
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
        map.serialize_entry("resource_type", &self.resource_type)?;
        map.serialize_entry("resource_id", &self.resource_id)?;
        if !self.metadata.is_unset() {
            map.serialize_entry("metadata", &self.metadata)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IamScopeResource {
    pub fn builder() -> IamScopeResourceBuilder {
        IamScopeResourceBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008750";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct IamScopeResourceBuilder {
    resource_type: Option<String>,
    resource_id: Option<String>,
    metadata: Optional<Vec<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl IamScopeResourceBuilder {
    pub fn resource_type(mut self, value: String) -> Self {
        self.resource_type = Some(value);
        self
    }
    pub fn resource_id(mut self, value: String) -> Self {
        self.resource_id = Some(value);
        self
    }
    pub fn metadata(mut self, value: Optional<Vec<JsonValue>>) -> Self {
        self.metadata = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IamScopeResource> {
        Ok(IamScopeResource {
            resource_type: self
                .resource_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            resource_id: self
                .resource_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            metadata: self.metadata,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<IamScopeResource> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        IamScopeResource::parse(value, mode)
    }
}
impl fmt::Debug for IamScopeResourceBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IamScopeResourceBuilder([REDACTED])")
    }
}
impl fmt::Debug for IamScopeResource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IamScopeResource([REDACTED])")
    }
}
