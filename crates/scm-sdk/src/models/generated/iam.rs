//! Generated native models. Regenerate with tools/generate_models.py.
#![allow(clippy::large_enum_variant)]
#![allow(unused_imports)]
use super::support::*;
use super::*;
use crate::data::{FiniteNumber, JsonObject, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract for frozen schema `ts_t000720`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IamScopeCreateInput {
    #[serde(rename = "description", default)]
    pub description: Optional<String>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "resources", default)]
    pub resources: Optional<Vec<IamScopeResourceInput>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IamScopeCreateInput {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["description", "name", "resources"];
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
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.resources.is_unset() {
            map.serialize_entry("resources", &self.resources)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IamScopeCreateInput {
    pub fn builder() -> IamScopeCreateInputBuilder {
        IamScopeCreateInputBuilder::default()
    }
}
#[derive(Default)]
pub struct IamScopeCreateInputBuilder {
    description: Optional<String>,
    name: Option<String>,
    resources: Optional<Vec<IamScopeResourceInput>>,
    extensions: Extensions<JsonValue>,
}
impl IamScopeCreateInputBuilder {
    pub fn description(mut self, value: Optional<String>) -> Self {
        self.description = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn resources(mut self, value: Optional<Vec<IamScopeResourceInput>>) -> Self {
        self.resources = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IamScopeCreateInput> {
        Ok(IamScopeCreateInput {
            description: self.description,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            resources: self.resources,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for IamScopeCreateInputBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IamScopeCreateInputBuilder([REDACTED])")
    }
}
impl fmt::Debug for IamScopeCreateInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IamScopeCreateInput([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008773`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IamScopeCreateRequest {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "description")]
    pub description: String,
    #[serde(rename = "resources")]
    pub resources: Vec<IamScopeResourceInput>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IamScopeCreateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "description", "resources"];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IamScopeCreateRequest {
    pub fn builder() -> IamScopeCreateRequestBuilder {
        IamScopeCreateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008773";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct IamScopeCreateRequestBuilder {
    name: Option<String>,
    description: Option<String>,
    resources: Option<Vec<IamScopeResourceInput>>,
    extensions: Extensions<JsonValue>,
}
impl IamScopeCreateRequestBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn resources(mut self, value: Vec<IamScopeResourceInput>) -> Self {
        self.resources = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IamScopeCreateRequest> {
        Ok(IamScopeCreateRequest {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            resources: self
                .resources
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<IamScopeCreateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        IamScopeCreateRequest::parse(value, mode)
    }
}
impl fmt::Debug for IamScopeCreateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IamScopeCreateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for IamScopeCreateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IamScopeCreateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008764`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IamScopeListResponse {
    #[serde(rename = "count")]
    pub count: FiniteNumber,
    #[serde(rename = "items")]
    pub items: Vec<IamScope>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IamScopeListResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["count", "items"];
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
        map.serialize_entry("count", &self.count)?;
        map.serialize_entry("items", &self.items)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IamScopeListResponse {
    pub fn builder() -> IamScopeListResponseBuilder {
        IamScopeListResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008764";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct IamScopeListResponseBuilder {
    count: Option<FiniteNumber>,
    items: Option<Vec<IamScope>>,
    extensions: Extensions<JsonValue>,
}
impl IamScopeListResponseBuilder {
    pub fn count(mut self, value: FiniteNumber) -> Self {
        self.count = Some(value);
        self
    }
    pub fn items(mut self, value: Vec<IamScope>) -> Self {
        self.items = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IamScopeListResponse> {
        Ok(IamScopeListResponse {
            count: self
                .count
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            items: self
                .items
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<IamScopeListResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        IamScopeListResponse::parse(value, mode)
    }
}
impl fmt::Debug for IamScopeListResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IamScopeListResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for IamScopeListResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IamScopeListResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008768`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IamScopeResourceInput {
    #[serde(rename = "resource_type")]
    pub resource_type: String,
    #[serde(rename = "resource_id")]
    pub resource_id: String,
    #[serde(rename = "metadata", default)]
    pub metadata: Optional<Vec<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IamScopeResourceInput {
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
impl IamScopeResourceInput {
    pub fn builder() -> IamScopeResourceInputBuilder {
        IamScopeResourceInputBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008768";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct IamScopeResourceInputBuilder {
    resource_type: Option<String>,
    resource_id: Option<String>,
    metadata: Optional<Vec<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl IamScopeResourceInputBuilder {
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
    pub fn build(self) -> crate::Result<IamScopeResourceInput> {
        Ok(IamScopeResourceInput {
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
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<IamScopeResourceInput> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        IamScopeResourceInput::parse(value, mode)
    }
}
impl fmt::Debug for IamScopeResourceInputBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IamScopeResourceInputBuilder([REDACTED])")
    }
}
impl fmt::Debug for IamScopeResourceInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IamScopeResourceInput([REDACTED])")
    }
}

/// Native typed contract for frozen schema `ts_t000732`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IamScopeUpdateInput {
    #[serde(rename = "description", default)]
    pub description: Optional<String>,
    #[serde(rename = "resources", default)]
    pub resources: Optional<Vec<IamScopeResourceInput>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IamScopeUpdateInput {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["description", "resources"];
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
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.resources.is_unset() {
            map.serialize_entry("resources", &self.resources)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IamScopeUpdateInput {
    pub fn builder() -> IamScopeUpdateInputBuilder {
        IamScopeUpdateInputBuilder::default()
    }
}
#[derive(Default)]
pub struct IamScopeUpdateInputBuilder {
    description: Optional<String>,
    resources: Optional<Vec<IamScopeResourceInput>>,
    extensions: Extensions<JsonValue>,
}
impl IamScopeUpdateInputBuilder {
    pub fn description(mut self, value: Optional<String>) -> Self {
        self.description = value;
        self
    }
    pub fn resources(mut self, value: Optional<Vec<IamScopeResourceInput>>) -> Self {
        self.resources = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IamScopeUpdateInput> {
        Ok(IamScopeUpdateInput {
            description: self.description,
            resources: self.resources,
            extensions: self.extensions,
        })
    }
}
impl fmt::Debug for IamScopeUpdateInputBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IamScopeUpdateInputBuilder([REDACTED])")
    }
}
impl fmt::Debug for IamScopeUpdateInput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IamScopeUpdateInput([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s008777`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct IamScopeUpdateRequest {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "description")]
    pub description: String,
    #[serde(rename = "resources")]
    pub resources: Vec<IamScopeResourceInput>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for IamScopeUpdateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "description", "resources"];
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
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl IamScopeUpdateRequest {
    pub fn builder() -> IamScopeUpdateRequestBuilder {
        IamScopeUpdateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s008777";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct IamScopeUpdateRequestBuilder {
    name: Option<String>,
    description: Option<String>,
    resources: Option<Vec<IamScopeResourceInput>>,
    extensions: Extensions<JsonValue>,
}
impl IamScopeUpdateRequestBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn resources(mut self, value: Vec<IamScopeResourceInput>) -> Self {
        self.resources = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<IamScopeUpdateRequest> {
        Ok(IamScopeUpdateRequest {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            resources: self
                .resources
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<IamScopeUpdateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        IamScopeUpdateRequest::parse(value, mode)
    }
}
impl fmt::Debug for IamScopeUpdateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IamScopeUpdateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for IamScopeUpdateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IamScopeUpdateRequest([REDACTED])")
    }
}
