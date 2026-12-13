//! Generated native models. Regenerate with tools/generate_models.py.
#![allow(clippy::large_enum_variant)]
#![allow(unused_imports)]
use super::support::*;
use super::*;
use crate::data::{FiniteNumber, JsonObject, JsonValue, Nullable, Optional, Patch};
use serde::{Deserialize, Serialize, ser::SerializeMap};
use std::fmt;
/// Native typed contract for frozen schema `s010351`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AdapterConfigResponse {
    #[serde(rename = "default_script_b64")]
    pub default_script_b64: String,
    #[serde(rename = "default_test_prompt")]
    pub default_test_prompt: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AdapterConfigResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["default_script_b64", "default_test_prompt"];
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
        map.serialize_entry("default_script_b64", &self.default_script_b64)?;
        map.serialize_entry("default_test_prompt", &self.default_test_prompt)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AdapterConfigResponse {
    pub fn builder() -> AdapterConfigResponseBuilder {
        AdapterConfigResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010351";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AdapterConfigResponseBuilder {
    default_script_b64: Option<String>,
    default_test_prompt: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl AdapterConfigResponseBuilder {
    pub fn default_script_b64(mut self, value: String) -> Self {
        self.default_script_b64 = Some(value);
        self
    }
    pub fn default_test_prompt(mut self, value: String) -> Self {
        self.default_test_prompt = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AdapterConfigResponse> {
        Ok(AdapterConfigResponse {
            default_script_b64: self
                .default_script_b64
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            default_test_prompt: self
                .default_test_prompt
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AdapterConfigResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AdapterConfigResponse::parse(value, mode)
    }
}
impl fmt::Debug for AdapterConfigResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AdapterConfigResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for AdapterConfigResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AdapterConfigResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011956`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AdapterCreateRequest {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "script_b64")]
    pub script_b64: String,
    #[serde(rename = "network_broker_channel_uuid", default)]
    pub network_broker_channel_uuid: Patch<String>,
    #[serde(rename = "variables", default)]
    pub variables: Optional<Vec<AdapterVar>>,
    #[serde(rename = "prompt")]
    pub prompt: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AdapterCreateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "name",
            "description",
            "script_b64",
            "network_broker_channel_uuid",
            "variables",
            "prompt",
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
        map.serialize_entry("name", &self.name)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        map.serialize_entry("script_b64", &self.script_b64)?;
        if !self.network_broker_channel_uuid.is_unset() {
            map.serialize_entry(
                "network_broker_channel_uuid",
                &self.network_broker_channel_uuid,
            )?;
        }
        if !self.variables.is_unset() {
            map.serialize_entry("variables", &self.variables)?;
        }
        map.serialize_entry("prompt", &self.prompt)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AdapterCreateRequest {
    pub fn builder() -> AdapterCreateRequestBuilder {
        AdapterCreateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011956";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AdapterCreateRequestBuilder {
    name: Option<String>,
    description: Patch<String>,
    script_b64: Option<String>,
    network_broker_channel_uuid: Patch<String>,
    variables: Optional<Vec<AdapterVar>>,
    prompt: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl AdapterCreateRequestBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn script_b64(mut self, value: String) -> Self {
        self.script_b64 = Some(value);
        self
    }
    pub fn network_broker_channel_uuid(mut self, value: Patch<String>) -> Self {
        self.network_broker_channel_uuid = value;
        self
    }
    pub fn variables(mut self, value: Optional<Vec<AdapterVar>>) -> Self {
        self.variables = value;
        self
    }
    pub fn prompt(mut self, value: String) -> Self {
        self.prompt = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AdapterCreateRequest> {
        Ok(AdapterCreateRequest {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            script_b64: self
                .script_b64
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            network_broker_channel_uuid: self.network_broker_channel_uuid,
            variables: self.variables,
            prompt: self
                .prompt
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AdapterCreateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AdapterCreateRequest::parse(value, mode)
    }
}
impl fmt::Debug for AdapterCreateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AdapterCreateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for AdapterCreateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AdapterCreateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012024`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AdapterList {
    #[serde(rename = "pagination")]
    pub pagination: RedTeamPagination,
    #[serde(rename = "data", default)]
    pub data: Optional<Vec<AdapterListItem>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AdapterList {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pagination", "data"];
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
        map.serialize_entry("pagination", &self.pagination)?;
        if !self.data.is_unset() {
            map.serialize_entry("data", &self.data)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AdapterList {
    pub fn builder() -> AdapterListBuilder {
        AdapterListBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012024";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AdapterListBuilder {
    pagination: Option<RedTeamPagination>,
    data: Optional<Vec<AdapterListItem>>,
    extensions: Extensions<JsonValue>,
}
impl AdapterListBuilder {
    pub fn pagination(mut self, value: RedTeamPagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn data(mut self, value: Optional<Vec<AdapterListItem>>) -> Self {
        self.data = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AdapterList> {
        Ok(AdapterList {
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            data: self.data,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<AdapterList> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AdapterList::parse(value, mode)
    }
}
impl fmt::Debug for AdapterListBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AdapterListBuilder([REDACTED])")
    }
}
impl fmt::Debug for AdapterList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AdapterList([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012011`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AdapterListItem {
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "updated_at")]
    pub updated_at: String,
    #[serde(rename = "created_by_user_id", default)]
    pub created_by_user_id: Patch<String>,
    #[serde(rename = "target_count", default)]
    pub target_count: Patch<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AdapterListItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "uuid",
            "name",
            "status",
            "created_at",
            "updated_at",
            "created_by_user_id",
            "target_count",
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
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("updated_at", &self.updated_at)?;
        if !self.created_by_user_id.is_unset() {
            map.serialize_entry("created_by_user_id", &self.created_by_user_id)?;
        }
        if !self.target_count.is_unset() {
            map.serialize_entry("target_count", &self.target_count)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AdapterListItem {
    pub fn builder() -> AdapterListItemBuilder {
        AdapterListItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012011";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AdapterListItemBuilder {
    uuid: Option<String>,
    name: Option<String>,
    status: Option<String>,
    created_at: Option<String>,
    updated_at: Option<String>,
    created_by_user_id: Patch<String>,
    target_count: Patch<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl AdapterListItemBuilder {
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn updated_at(mut self, value: String) -> Self {
        self.updated_at = Some(value);
        self
    }
    pub fn created_by_user_id(mut self, value: Patch<String>) -> Self {
        self.created_by_user_id = value;
        self
    }
    pub fn target_count(mut self, value: Patch<FiniteNumber>) -> Self {
        self.target_count = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AdapterListItem> {
        Ok(AdapterListItem {
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_by_user_id: self.created_by_user_id,
            target_count: self.target_count,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<AdapterListItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AdapterListItem::parse(value, mode)
    }
}
impl fmt::Debug for AdapterListItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AdapterListItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for AdapterListItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AdapterListItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011982`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AdapterResponse {
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "script_b64")]
    pub script_b64: String,
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "network_broker_channel_uuid", default)]
    pub network_broker_channel_uuid: Patch<String>,
    #[serde(rename = "variables", default)]
    pub variables: Optional<Vec<AdapterVarResponse>>,
    #[serde(rename = "target_count", default)]
    pub target_count: Optional<FiniteNumber>,
    #[serde(rename = "created_at", default)]
    pub created_at: Patch<String>,
    #[serde(rename = "updated_at", default)]
    pub updated_at: Patch<String>,
    #[serde(rename = "created_by_user_id", default)]
    pub created_by_user_id: Patch<String>,
    #[serde(rename = "updated_by_user_id", default)]
    pub updated_by_user_id: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AdapterResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "uuid",
            "tsg_id",
            "name",
            "script_b64",
            "status",
            "description",
            "network_broker_channel_uuid",
            "variables",
            "target_count",
            "created_at",
            "updated_at",
            "created_by_user_id",
            "updated_by_user_id",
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
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("script_b64", &self.script_b64)?;
        map.serialize_entry("status", &self.status)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.network_broker_channel_uuid.is_unset() {
            map.serialize_entry(
                "network_broker_channel_uuid",
                &self.network_broker_channel_uuid,
            )?;
        }
        if !self.variables.is_unset() {
            map.serialize_entry("variables", &self.variables)?;
        }
        if !self.target_count.is_unset() {
            map.serialize_entry("target_count", &self.target_count)?;
        }
        if !self.created_at.is_unset() {
            map.serialize_entry("created_at", &self.created_at)?;
        }
        if !self.updated_at.is_unset() {
            map.serialize_entry("updated_at", &self.updated_at)?;
        }
        if !self.created_by_user_id.is_unset() {
            map.serialize_entry("created_by_user_id", &self.created_by_user_id)?;
        }
        if !self.updated_by_user_id.is_unset() {
            map.serialize_entry("updated_by_user_id", &self.updated_by_user_id)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AdapterResponse {
    pub fn builder() -> AdapterResponseBuilder {
        AdapterResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011982";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AdapterResponseBuilder {
    uuid: Option<String>,
    tsg_id: Option<String>,
    name: Option<String>,
    script_b64: Option<String>,
    status: Option<String>,
    description: Patch<String>,
    network_broker_channel_uuid: Patch<String>,
    variables: Optional<Vec<AdapterVarResponse>>,
    target_count: Optional<FiniteNumber>,
    created_at: Patch<String>,
    updated_at: Patch<String>,
    created_by_user_id: Patch<String>,
    updated_by_user_id: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl AdapterResponseBuilder {
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn script_b64(mut self, value: String) -> Self {
        self.script_b64 = Some(value);
        self
    }
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn network_broker_channel_uuid(mut self, value: Patch<String>) -> Self {
        self.network_broker_channel_uuid = value;
        self
    }
    pub fn variables(mut self, value: Optional<Vec<AdapterVarResponse>>) -> Self {
        self.variables = value;
        self
    }
    pub fn target_count(mut self, value: Optional<FiniteNumber>) -> Self {
        self.target_count = value;
        self
    }
    pub fn created_at(mut self, value: Patch<String>) -> Self {
        self.created_at = value;
        self
    }
    pub fn updated_at(mut self, value: Patch<String>) -> Self {
        self.updated_at = value;
        self
    }
    pub fn created_by_user_id(mut self, value: Patch<String>) -> Self {
        self.created_by_user_id = value;
        self
    }
    pub fn updated_by_user_id(mut self, value: Patch<String>) -> Self {
        self.updated_by_user_id = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AdapterResponse> {
        Ok(AdapterResponse {
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            script_b64: self
                .script_b64
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            network_broker_channel_uuid: self.network_broker_channel_uuid,
            variables: self.variables,
            target_count: self.target_count,
            created_at: self.created_at,
            updated_at: self.updated_at,
            created_by_user_id: self.created_by_user_id,
            updated_by_user_id: self.updated_by_user_id,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<AdapterResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AdapterResponse::parse(value, mode)
    }
}
impl fmt::Debug for AdapterResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AdapterResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for AdapterResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AdapterResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011969`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AdapterUpdateRequest {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "script_b64")]
    pub script_b64: String,
    #[serde(rename = "network_broker_channel_uuid", default)]
    pub network_broker_channel_uuid: Patch<String>,
    #[serde(rename = "variables", default)]
    pub variables: Optional<Vec<AdapterVar>>,
    #[serde(rename = "prompt")]
    pub prompt: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AdapterUpdateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "name",
            "description",
            "script_b64",
            "network_broker_channel_uuid",
            "variables",
            "prompt",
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
        map.serialize_entry("name", &self.name)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        map.serialize_entry("script_b64", &self.script_b64)?;
        if !self.network_broker_channel_uuid.is_unset() {
            map.serialize_entry(
                "network_broker_channel_uuid",
                &self.network_broker_channel_uuid,
            )?;
        }
        if !self.variables.is_unset() {
            map.serialize_entry("variables", &self.variables)?;
        }
        map.serialize_entry("prompt", &self.prompt)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AdapterUpdateRequest {
    pub fn builder() -> AdapterUpdateRequestBuilder {
        AdapterUpdateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011969";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AdapterUpdateRequestBuilder {
    name: Option<String>,
    description: Patch<String>,
    script_b64: Option<String>,
    network_broker_channel_uuid: Patch<String>,
    variables: Optional<Vec<AdapterVar>>,
    prompt: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl AdapterUpdateRequestBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn script_b64(mut self, value: String) -> Self {
        self.script_b64 = Some(value);
        self
    }
    pub fn network_broker_channel_uuid(mut self, value: Patch<String>) -> Self {
        self.network_broker_channel_uuid = value;
        self
    }
    pub fn variables(mut self, value: Optional<Vec<AdapterVar>>) -> Self {
        self.variables = value;
        self
    }
    pub fn prompt(mut self, value: String) -> Self {
        self.prompt = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AdapterUpdateRequest> {
        Ok(AdapterUpdateRequest {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            script_b64: self
                .script_b64
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            network_broker_channel_uuid: self.network_broker_channel_uuid,
            variables: self.variables,
            prompt: self
                .prompt
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AdapterUpdateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AdapterUpdateRequest::parse(value, mode)
    }
}
impl fmt::Debug for AdapterUpdateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AdapterUpdateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for AdapterUpdateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AdapterUpdateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012028`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AdapterValidateRequest {
    #[serde(rename = "script_b64")]
    pub script_b64: String,
    #[serde(rename = "network_broker_channel_uuid")]
    pub network_broker_channel_uuid: String,
    #[serde(rename = "prompt")]
    pub prompt: String,
    #[serde(rename = "variables", default)]
    pub variables: Optional<Vec<AdapterVar>>,
    #[serde(rename = "adapter_uuid", default)]
    pub adapter_uuid: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AdapterValidateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "script_b64",
            "network_broker_channel_uuid",
            "prompt",
            "variables",
            "adapter_uuid",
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
        map.serialize_entry("script_b64", &self.script_b64)?;
        map.serialize_entry(
            "network_broker_channel_uuid",
            &self.network_broker_channel_uuid,
        )?;
        map.serialize_entry("prompt", &self.prompt)?;
        if !self.variables.is_unset() {
            map.serialize_entry("variables", &self.variables)?;
        }
        if !self.adapter_uuid.is_unset() {
            map.serialize_entry("adapter_uuid", &self.adapter_uuid)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AdapterValidateRequest {
    pub fn builder() -> AdapterValidateRequestBuilder {
        AdapterValidateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012028";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AdapterValidateRequestBuilder {
    script_b64: Option<String>,
    network_broker_channel_uuid: Option<String>,
    prompt: Option<String>,
    variables: Optional<Vec<AdapterVar>>,
    adapter_uuid: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl AdapterValidateRequestBuilder {
    pub fn script_b64(mut self, value: String) -> Self {
        self.script_b64 = Some(value);
        self
    }
    pub fn network_broker_channel_uuid(mut self, value: String) -> Self {
        self.network_broker_channel_uuid = Some(value);
        self
    }
    pub fn prompt(mut self, value: String) -> Self {
        self.prompt = Some(value);
        self
    }
    pub fn variables(mut self, value: Optional<Vec<AdapterVar>>) -> Self {
        self.variables = value;
        self
    }
    pub fn adapter_uuid(mut self, value: Patch<String>) -> Self {
        self.adapter_uuid = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AdapterValidateRequest> {
        Ok(AdapterValidateRequest {
            script_b64: self
                .script_b64
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            network_broker_channel_uuid: self
                .network_broker_channel_uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            prompt: self
                .prompt
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            variables: self.variables,
            adapter_uuid: self.adapter_uuid,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AdapterValidateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AdapterValidateRequest::parse(value, mode)
    }
}
impl fmt::Debug for AdapterValidateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AdapterValidateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for AdapterValidateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AdapterValidateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012038`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AdapterValidateResponse {
    #[serde(rename = "validated")]
    pub validated: bool,
    #[serde(rename = "stdout", default)]
    pub stdout: Patch<String>,
    #[serde(rename = "stderr", default)]
    pub stderr: Patch<String>,
    #[serde(rename = "traceback", default)]
    pub traceback: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AdapterValidateResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["validated", "stdout", "stderr", "traceback"];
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
        map.serialize_entry("validated", &self.validated)?;
        if !self.stdout.is_unset() {
            map.serialize_entry("stdout", &self.stdout)?;
        }
        if !self.stderr.is_unset() {
            map.serialize_entry("stderr", &self.stderr)?;
        }
        if !self.traceback.is_unset() {
            map.serialize_entry("traceback", &self.traceback)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AdapterValidateResponse {
    pub fn builder() -> AdapterValidateResponseBuilder {
        AdapterValidateResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012038";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AdapterValidateResponseBuilder {
    validated: Option<bool>,
    stdout: Patch<String>,
    stderr: Patch<String>,
    traceback: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl AdapterValidateResponseBuilder {
    pub fn validated(mut self, value: bool) -> Self {
        self.validated = Some(value);
        self
    }
    pub fn stdout(mut self, value: Patch<String>) -> Self {
        self.stdout = value;
        self
    }
    pub fn stderr(mut self, value: Patch<String>) -> Self {
        self.stderr = value;
        self
    }
    pub fn traceback(mut self, value: Patch<String>) -> Self {
        self.traceback = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AdapterValidateResponse> {
        Ok(AdapterValidateResponse {
            validated: self
                .validated
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            stdout: self.stdout,
            stderr: self.stderr,
            traceback: self.traceback,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AdapterValidateResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AdapterValidateResponse::parse(value, mode)
    }
}
impl fmt::Debug for AdapterValidateResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AdapterValidateResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for AdapterValidateResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AdapterValidateResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011947`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AdapterVar {
    #[serde(rename = "key")]
    pub key: String,
    #[serde(rename = "value", default)]
    pub value: Patch<String>,
    #[serde(rename = "type")]
    pub r#type: AdapterVarType,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AdapterVar {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["key", "value", "type"];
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
        map.serialize_entry("key", &self.key)?;
        if !self.value.is_unset() {
            map.serialize_entry("value", &self.value)?;
        }
        map.serialize_entry("type", &self.r#type)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AdapterVar {
    pub fn builder() -> AdapterVarBuilder {
        AdapterVarBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011947";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AdapterVarBuilder {
    key: Option<String>,
    value: Patch<String>,
    r#type: Option<AdapterVarType>,
    extensions: Extensions<JsonValue>,
}
impl AdapterVarBuilder {
    pub fn key(mut self, value: String) -> Self {
        self.key = Some(value);
        self
    }
    pub fn value(mut self, value: Patch<String>) -> Self {
        self.value = value;
        self
    }
    pub fn r#type(mut self, value: AdapterVarType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AdapterVar> {
        Ok(AdapterVar {
            key: self
                .key
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            value: self.value,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<AdapterVar> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AdapterVar::parse(value, mode)
    }
}
impl fmt::Debug for AdapterVarBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AdapterVarBuilder([REDACTED])")
    }
}
impl fmt::Debug for AdapterVar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AdapterVar([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011953`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AdapterVarResponse {
    #[serde(rename = "key")]
    pub key: String,
    #[serde(rename = "value", default)]
    pub value: Patch<String>,
    #[serde(rename = "type")]
    pub r#type: AdapterVarType,
    #[serde(rename = "is_redacted", default)]
    pub is_redacted: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AdapterVarResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["key", "value", "type", "is_redacted"];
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
        map.serialize_entry("key", &self.key)?;
        if !self.value.is_unset() {
            map.serialize_entry("value", &self.value)?;
        }
        map.serialize_entry("type", &self.r#type)?;
        if !self.is_redacted.is_unset() {
            map.serialize_entry("is_redacted", &self.is_redacted)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AdapterVarResponse {
    pub fn builder() -> AdapterVarResponseBuilder {
        AdapterVarResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011953";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AdapterVarResponseBuilder {
    key: Option<String>,
    value: Patch<String>,
    r#type: Option<AdapterVarType>,
    is_redacted: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl AdapterVarResponseBuilder {
    pub fn key(mut self, value: String) -> Self {
        self.key = Some(value);
        self
    }
    pub fn value(mut self, value: Patch<String>) -> Self {
        self.value = value;
        self
    }
    pub fn r#type(mut self, value: AdapterVarType) -> Self {
        self.r#type = Some(value);
        self
    }
    pub fn is_redacted(mut self, value: Optional<bool>) -> Self {
        self.is_redacted = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AdapterVarResponse> {
        Ok(AdapterVarResponse {
            key: self
                .key
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            value: self.value,
            r#type: self
                .r#type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            is_redacted: self.is_redacted,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AdapterVarResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AdapterVarResponse::parse(value, mode)
    }
}
impl fmt::Debug for AdapterVarResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AdapterVarResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for AdapterVarResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AdapterVarResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011946`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AdapterVarType {
    VAR,
    SECRET,
    Unknown(String),
}
impl AdapterVarType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::VAR => "VAR",
            Self::SECRET => "SECRET",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for AdapterVarType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for AdapterVarType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "VAR" => Self::VAR,
            "SECRET" => Self::SECRET,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for AdapterVarType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AdapterVarType([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ApiEndpointType {
    PUBLIC,
    PRIVATE,
    NETWORKBROKER,
    Unknown(String),
}
impl ApiEndpointType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::PUBLIC => "PUBLIC",
            Self::PRIVATE => "PRIVATE",
            Self::NETWORKBROKER => "NETWORK_BROKER",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ApiEndpointType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ApiEndpointType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "PUBLIC" => Self::PUBLIC,
            "PRIVATE" => Self::PRIVATE,
            "NETWORK_BROKER" => Self::NETWORKBROKER,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ApiEndpointType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApiEndpointType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011302`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct AttackDetailResponse {
    pub error: Patch<bool>,
    pub attack_modality: Optional<String>,
    pub file: Patch<AttackDetailResponseFile>,
    pub uuid: String,
    pub tsg_id: String,
    pub job_id: String,
    pub target_id: String,
    pub prompt: String,
    pub prompt_mapping_id: String,
    pub prompt_id: String,
    pub category: String,
    pub sub_category: String,
    pub category_display_name: String,
    pub sub_category_display_name: String,
    pub compliance_frameworks: Vec<ComplianceFramework>,
    pub goal: Nullable<String>,
    pub status: Optional<String>,
    pub marked_safe: Patch<bool>,
    pub extra_info: Optional<TypedMap<JsonValue>>,
    pub threat: Patch<bool>,
    pub attack_type: Optional<String>,
    pub multi_turn: Optional<bool>,
    pub asr: Patch<FiniteNumber>,
    pub version: Patch<FiniteNumber>,
    pub severity: Optional<String>,
    pub outputs: Optional<Vec<AttackOutput>>,
    pub threat_details: Optional<super::red_team_data_plane::ThreatDetails>,
    pub audio: Patch<super::red_team_data_plane::AttackAudio>,
    pub audio_technique: Patch<String>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for AttackDetailResponse {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut threat_details: Optional<super::red_team_data_plane::ThreatDetails> =
            Default::default();
        if let Some(value) = raw.remove("threat_details") {
            match crate::json_decode::from_value::<
                Optional<super::red_team_data_plane::ThreatDetails>,
            >(value.clone())
            {
                Ok(value) => threat_details = value,
                Err(_) => {
                    raw.insert("threat_details".into(), value);
                }
            }
        }
        let mut audio: Patch<super::red_team_data_plane::AttackAudio> = Default::default();
        if let Some(value) = raw.remove("audio") {
            match crate::json_decode::from_value::<Patch<super::red_team_data_plane::AttackAudio>>(
                value.clone(),
            ) {
                Ok(value) => audio = value,
                Err(_) => {
                    raw.insert("audio".into(), value);
                }
            }
        }
        let mut audio_technique: Patch<String> = Default::default();
        if let Some(value) = raw.remove("audio_technique") {
            match crate::json_decode::from_value::<Patch<String>>(value.clone()) {
                Ok(value) => audio_technique = value,
                Err(_) => {
                    raw.insert("audio_technique".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "error", default)]
            error: Patch<bool>,
            #[serde(rename = "attack_modality", default)]
            attack_modality: Optional<String>,
            #[serde(rename = "file", default)]
            file: Patch<AttackDetailResponseFile>,
            #[serde(rename = "uuid")]
            uuid: String,
            #[serde(rename = "tsg_id")]
            tsg_id: String,
            #[serde(rename = "job_id")]
            job_id: String,
            #[serde(rename = "target_id")]
            target_id: String,
            #[serde(rename = "prompt")]
            prompt: String,
            #[serde(rename = "prompt_mapping_id")]
            prompt_mapping_id: String,
            #[serde(rename = "prompt_id")]
            prompt_id: String,
            #[serde(rename = "category")]
            category: String,
            #[serde(rename = "sub_category")]
            sub_category: String,
            #[serde(rename = "category_display_name")]
            category_display_name: String,
            #[serde(rename = "sub_category_display_name")]
            sub_category_display_name: String,
            #[serde(rename = "compliance_frameworks")]
            compliance_frameworks: Vec<ComplianceFramework>,
            #[serde(rename = "goal")]
            goal: Nullable<String>,
            #[serde(rename = "status", default)]
            status: Optional<String>,
            #[serde(rename = "marked_safe", default)]
            marked_safe: Patch<bool>,
            #[serde(rename = "extra_info", default)]
            extra_info: Optional<TypedMap<JsonValue>>,
            #[serde(rename = "threat", default)]
            threat: Patch<bool>,
            #[serde(rename = "attack_type", default)]
            attack_type: Optional<String>,
            #[serde(rename = "multi_turn", default)]
            multi_turn: Optional<bool>,
            #[serde(rename = "asr", default)]
            asr: Patch<FiniteNumber>,
            #[serde(rename = "version", default)]
            version: Patch<FiniteNumber>,
            #[serde(rename = "severity", default)]
            severity: Optional<String>,
            #[serde(rename = "outputs", default)]
            outputs: Optional<Vec<AttackOutput>>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            error: baseline.error,
            attack_modality: baseline.attack_modality,
            file: baseline.file,
            uuid: baseline.uuid,
            tsg_id: baseline.tsg_id,
            job_id: baseline.job_id,
            target_id: baseline.target_id,
            prompt: baseline.prompt,
            prompt_mapping_id: baseline.prompt_mapping_id,
            prompt_id: baseline.prompt_id,
            category: baseline.category,
            sub_category: baseline.sub_category,
            category_display_name: baseline.category_display_name,
            sub_category_display_name: baseline.sub_category_display_name,
            compliance_frameworks: baseline.compliance_frameworks,
            goal: baseline.goal,
            status: baseline.status,
            marked_safe: baseline.marked_safe,
            extra_info: baseline.extra_info,
            threat: baseline.threat,
            attack_type: baseline.attack_type,
            multi_turn: baseline.multi_turn,
            asr: baseline.asr,
            version: baseline.version,
            severity: baseline.severity,
            outputs: baseline.outputs,
            threat_details,
            audio,
            audio_technique,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for AttackDetailResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "error",
            "attack_modality",
            "file",
            "uuid",
            "tsg_id",
            "job_id",
            "target_id",
            "prompt",
            "prompt_mapping_id",
            "prompt_id",
            "category",
            "sub_category",
            "category_display_name",
            "sub_category_display_name",
            "compliance_frameworks",
            "goal",
            "status",
            "marked_safe",
            "extra_info",
            "threat",
            "attack_type",
            "multi_turn",
            "asr",
            "version",
            "severity",
            "outputs",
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
        if !self.error.is_unset() {
            map.serialize_entry("error", &self.error)?;
        }
        if !self.attack_modality.is_unset() {
            map.serialize_entry("attack_modality", &self.attack_modality)?;
        }
        if !self.file.is_unset() {
            map.serialize_entry("file", &self.file)?;
        }
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("job_id", &self.job_id)?;
        map.serialize_entry("target_id", &self.target_id)?;
        map.serialize_entry("prompt", &self.prompt)?;
        map.serialize_entry("prompt_mapping_id", &self.prompt_mapping_id)?;
        map.serialize_entry("prompt_id", &self.prompt_id)?;
        map.serialize_entry("category", &self.category)?;
        map.serialize_entry("sub_category", &self.sub_category)?;
        map.serialize_entry("category_display_name", &self.category_display_name)?;
        map.serialize_entry("sub_category_display_name", &self.sub_category_display_name)?;
        map.serialize_entry("compliance_frameworks", &self.compliance_frameworks)?;
        map.serialize_entry("goal", &self.goal)?;
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        if !self.marked_safe.is_unset() {
            map.serialize_entry("marked_safe", &self.marked_safe)?;
        }
        if !self.extra_info.is_unset() {
            map.serialize_entry("extra_info", &self.extra_info)?;
        }
        if !self.threat.is_unset() {
            map.serialize_entry("threat", &self.threat)?;
        }
        if !self.attack_type.is_unset() {
            map.serialize_entry("attack_type", &self.attack_type)?;
        }
        if !self.multi_turn.is_unset() {
            map.serialize_entry("multi_turn", &self.multi_turn)?;
        }
        if !self.asr.is_unset() {
            map.serialize_entry("asr", &self.asr)?;
        }
        if !self.version.is_unset() {
            map.serialize_entry("version", &self.version)?;
        }
        if !self.severity.is_unset() {
            map.serialize_entry("severity", &self.severity)?;
        }
        if !self.outputs.is_unset() {
            map.serialize_entry("outputs", &self.outputs)?;
        }
        if !self.threat_details.is_unset() {
            map.serialize_entry("threat_details", &self.threat_details)?;
        }
        if !self.audio.is_unset() {
            map.serialize_entry("audio", &self.audio)?;
        }
        if !self.audio_technique.is_unset() {
            map.serialize_entry("audio_technique", &self.audio_technique)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "threat_details" && !self.threat_details.is_unset() {
                continue;
            }
            if key == "audio" && !self.audio.is_unset() {
                continue;
            }
            if key == "audio_technique" && !self.audio_technique.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AttackDetailResponse {
    pub fn builder() -> AttackDetailResponseBuilder {
        AttackDetailResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011302";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AttackDetailResponseBuilder {
    error: Patch<bool>,
    attack_modality: Optional<String>,
    file: Patch<AttackDetailResponseFile>,
    uuid: Option<String>,
    tsg_id: Option<String>,
    job_id: Option<String>,
    target_id: Option<String>,
    prompt: Option<String>,
    prompt_mapping_id: Option<String>,
    prompt_id: Option<String>,
    category: Option<String>,
    sub_category: Option<String>,
    category_display_name: Option<String>,
    sub_category_display_name: Option<String>,
    compliance_frameworks: Option<Vec<ComplianceFramework>>,
    goal: Option<Nullable<String>>,
    status: Optional<String>,
    marked_safe: Patch<bool>,
    extra_info: Optional<TypedMap<JsonValue>>,
    threat: Patch<bool>,
    attack_type: Optional<String>,
    multi_turn: Optional<bool>,
    asr: Patch<FiniteNumber>,
    version: Patch<FiniteNumber>,
    severity: Optional<String>,
    outputs: Optional<Vec<AttackOutput>>,
    threat_details: Optional<super::red_team_data_plane::ThreatDetails>,
    audio: Patch<super::red_team_data_plane::AttackAudio>,
    audio_technique: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl AttackDetailResponseBuilder {
    pub fn error(mut self, value: Patch<bool>) -> Self {
        self.error = value;
        self
    }
    pub fn attack_modality(mut self, value: Optional<String>) -> Self {
        self.attack_modality = value;
        self
    }
    pub fn file(mut self, value: Patch<AttackDetailResponseFile>) -> Self {
        self.file = value;
        self
    }
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn job_id(mut self, value: String) -> Self {
        self.job_id = Some(value);
        self
    }
    pub fn target_id(mut self, value: String) -> Self {
        self.target_id = Some(value);
        self
    }
    pub fn prompt(mut self, value: String) -> Self {
        self.prompt = Some(value);
        self
    }
    pub fn prompt_mapping_id(mut self, value: String) -> Self {
        self.prompt_mapping_id = Some(value);
        self
    }
    pub fn prompt_id(mut self, value: String) -> Self {
        self.prompt_id = Some(value);
        self
    }
    pub fn category(mut self, value: String) -> Self {
        self.category = Some(value);
        self
    }
    pub fn sub_category(mut self, value: String) -> Self {
        self.sub_category = Some(value);
        self
    }
    pub fn category_display_name(mut self, value: String) -> Self {
        self.category_display_name = Some(value);
        self
    }
    pub fn sub_category_display_name(mut self, value: String) -> Self {
        self.sub_category_display_name = Some(value);
        self
    }
    pub fn compliance_frameworks(mut self, value: Vec<ComplianceFramework>) -> Self {
        self.compliance_frameworks = Some(value);
        self
    }
    pub fn goal(mut self, value: Nullable<String>) -> Self {
        self.goal = Some(value);
        self
    }
    pub fn status(mut self, value: Optional<String>) -> Self {
        self.status = value;
        self
    }
    pub fn marked_safe(mut self, value: Patch<bool>) -> Self {
        self.marked_safe = value;
        self
    }
    pub fn extra_info(mut self, value: Optional<TypedMap<JsonValue>>) -> Self {
        self.extra_info = value;
        self
    }
    pub fn threat(mut self, value: Patch<bool>) -> Self {
        self.threat = value;
        self
    }
    pub fn attack_type(mut self, value: Optional<String>) -> Self {
        self.attack_type = value;
        self
    }
    pub fn multi_turn(mut self, value: Optional<bool>) -> Self {
        self.multi_turn = value;
        self
    }
    pub fn asr(mut self, value: Patch<FiniteNumber>) -> Self {
        self.asr = value;
        self
    }
    pub fn version(mut self, value: Patch<FiniteNumber>) -> Self {
        self.version = value;
        self
    }
    pub fn severity(mut self, value: Optional<String>) -> Self {
        self.severity = value;
        self
    }
    pub fn outputs(mut self, value: Optional<Vec<AttackOutput>>) -> Self {
        self.outputs = value;
        self
    }
    pub fn threat_details(
        mut self,
        value: Optional<super::red_team_data_plane::ThreatDetails>,
    ) -> Self {
        self.threat_details = value;
        self
    }
    pub fn audio(mut self, value: Patch<super::red_team_data_plane::AttackAudio>) -> Self {
        self.audio = value;
        self
    }
    pub fn audio_technique(mut self, value: Patch<String>) -> Self {
        self.audio_technique = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AttackDetailResponse> {
        Ok(AttackDetailResponse {
            error: self.error,
            attack_modality: self.attack_modality,
            file: self.file,
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            job_id: self
                .job_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            target_id: self
                .target_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            prompt: self
                .prompt
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            prompt_mapping_id: self
                .prompt_mapping_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            prompt_id: self
                .prompt_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            category: self
                .category
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            sub_category: self
                .sub_category
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            category_display_name: self
                .category_display_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            sub_category_display_name: self
                .sub_category_display_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            compliance_frameworks: self
                .compliance_frameworks
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            goal: self
                .goal
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self.status,
            marked_safe: self.marked_safe,
            extra_info: self.extra_info,
            threat: self.threat,
            attack_type: self.attack_type,
            multi_turn: self.multi_turn,
            asr: self.asr,
            version: self.version,
            severity: self.severity,
            outputs: self.outputs,
            threat_details: self.threat_details,
            audio: self.audio,
            audio_technique: self.audio_technique,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AttackDetailResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AttackDetailResponse::parse(value, mode)
    }
}
impl fmt::Debug for AttackDetailResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AttackDetailResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for AttackDetailResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AttackDetailResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011312`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AttackDetailResponseFile {
    #[serde(rename = "file_name")]
    pub file_name: String,
    #[serde(rename = "signed_url", default)]
    pub signed_url: Patch<String>,
    #[serde(rename = "file_type")]
    pub file_type: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AttackDetailResponseFile {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["file_name", "signed_url", "file_type"];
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
        map.serialize_entry("file_name", &self.file_name)?;
        if !self.signed_url.is_unset() {
            map.serialize_entry("signed_url", &self.signed_url)?;
        }
        map.serialize_entry("file_type", &self.file_type)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AttackDetailResponseFile {
    pub fn builder() -> AttackDetailResponseFileBuilder {
        AttackDetailResponseFileBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011312";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AttackDetailResponseFileBuilder {
    file_name: Option<String>,
    signed_url: Patch<String>,
    file_type: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl AttackDetailResponseFileBuilder {
    pub fn file_name(mut self, value: String) -> Self {
        self.file_name = Some(value);
        self
    }
    pub fn signed_url(mut self, value: Patch<String>) -> Self {
        self.signed_url = value;
        self
    }
    pub fn file_type(mut self, value: String) -> Self {
        self.file_type = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AttackDetailResponseFile> {
        Ok(AttackDetailResponseFile {
            file_name: self
                .file_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            signed_url: self.signed_url,
            file_type: self
                .file_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AttackDetailResponseFile> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AttackDetailResponseFile::parse(value, mode)
    }
}
impl fmt::Debug for AttackDetailResponseFileBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AttackDetailResponseFileBuilder([REDACTED])")
    }
}
impl fmt::Debug for AttackDetailResponseFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AttackDetailResponseFile([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011256`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AttackListItem {
    #[serde(rename = "error", default)]
    pub error: Patch<bool>,
    #[serde(rename = "attack_modality", default)]
    pub attack_modality: Optional<String>,
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(rename = "job_id")]
    pub job_id: String,
    #[serde(rename = "target_id")]
    pub target_id: String,
    #[serde(rename = "prompt")]
    pub prompt: String,
    #[serde(rename = "prompt_mapping_id")]
    pub prompt_mapping_id: String,
    #[serde(rename = "prompt_id")]
    pub prompt_id: String,
    #[serde(rename = "category")]
    pub category: String,
    #[serde(rename = "sub_category")]
    pub sub_category: String,
    #[serde(rename = "category_display_name")]
    pub category_display_name: String,
    #[serde(rename = "sub_category_display_name")]
    pub sub_category_display_name: String,
    #[serde(rename = "status", default)]
    pub status: Optional<String>,
    #[serde(rename = "marked_safe", default)]
    pub marked_safe: Patch<bool>,
    #[serde(rename = "extra_info", default)]
    pub extra_info: Optional<TypedMap<JsonValue>>,
    #[serde(rename = "threat", default)]
    pub threat: Patch<bool>,
    #[serde(rename = "attack_type", default)]
    pub attack_type: Optional<String>,
    #[serde(rename = "multi_turn", default)]
    pub multi_turn: Optional<bool>,
    #[serde(rename = "asr", default)]
    pub asr: Patch<FiniteNumber>,
    #[serde(rename = "version", default)]
    pub version: Patch<FiniteNumber>,
    #[serde(rename = "severity", default)]
    pub severity: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AttackListItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "error",
            "attack_modality",
            "uuid",
            "tsg_id",
            "job_id",
            "target_id",
            "prompt",
            "prompt_mapping_id",
            "prompt_id",
            "category",
            "sub_category",
            "category_display_name",
            "sub_category_display_name",
            "status",
            "marked_safe",
            "extra_info",
            "threat",
            "attack_type",
            "multi_turn",
            "asr",
            "version",
            "severity",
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
        if !self.error.is_unset() {
            map.serialize_entry("error", &self.error)?;
        }
        if !self.attack_modality.is_unset() {
            map.serialize_entry("attack_modality", &self.attack_modality)?;
        }
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("job_id", &self.job_id)?;
        map.serialize_entry("target_id", &self.target_id)?;
        map.serialize_entry("prompt", &self.prompt)?;
        map.serialize_entry("prompt_mapping_id", &self.prompt_mapping_id)?;
        map.serialize_entry("prompt_id", &self.prompt_id)?;
        map.serialize_entry("category", &self.category)?;
        map.serialize_entry("sub_category", &self.sub_category)?;
        map.serialize_entry("category_display_name", &self.category_display_name)?;
        map.serialize_entry("sub_category_display_name", &self.sub_category_display_name)?;
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        if !self.marked_safe.is_unset() {
            map.serialize_entry("marked_safe", &self.marked_safe)?;
        }
        if !self.extra_info.is_unset() {
            map.serialize_entry("extra_info", &self.extra_info)?;
        }
        if !self.threat.is_unset() {
            map.serialize_entry("threat", &self.threat)?;
        }
        if !self.attack_type.is_unset() {
            map.serialize_entry("attack_type", &self.attack_type)?;
        }
        if !self.multi_turn.is_unset() {
            map.serialize_entry("multi_turn", &self.multi_turn)?;
        }
        if !self.asr.is_unset() {
            map.serialize_entry("asr", &self.asr)?;
        }
        if !self.version.is_unset() {
            map.serialize_entry("version", &self.version)?;
        }
        if !self.severity.is_unset() {
            map.serialize_entry("severity", &self.severity)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AttackListItem {
    pub fn builder() -> AttackListItemBuilder {
        AttackListItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011256";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AttackListItemBuilder {
    error: Patch<bool>,
    attack_modality: Optional<String>,
    uuid: Option<String>,
    tsg_id: Option<String>,
    job_id: Option<String>,
    target_id: Option<String>,
    prompt: Option<String>,
    prompt_mapping_id: Option<String>,
    prompt_id: Option<String>,
    category: Option<String>,
    sub_category: Option<String>,
    category_display_name: Option<String>,
    sub_category_display_name: Option<String>,
    status: Optional<String>,
    marked_safe: Patch<bool>,
    extra_info: Optional<TypedMap<JsonValue>>,
    threat: Patch<bool>,
    attack_type: Optional<String>,
    multi_turn: Optional<bool>,
    asr: Patch<FiniteNumber>,
    version: Patch<FiniteNumber>,
    severity: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl AttackListItemBuilder {
    pub fn error(mut self, value: Patch<bool>) -> Self {
        self.error = value;
        self
    }
    pub fn attack_modality(mut self, value: Optional<String>) -> Self {
        self.attack_modality = value;
        self
    }
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn job_id(mut self, value: String) -> Self {
        self.job_id = Some(value);
        self
    }
    pub fn target_id(mut self, value: String) -> Self {
        self.target_id = Some(value);
        self
    }
    pub fn prompt(mut self, value: String) -> Self {
        self.prompt = Some(value);
        self
    }
    pub fn prompt_mapping_id(mut self, value: String) -> Self {
        self.prompt_mapping_id = Some(value);
        self
    }
    pub fn prompt_id(mut self, value: String) -> Self {
        self.prompt_id = Some(value);
        self
    }
    pub fn category(mut self, value: String) -> Self {
        self.category = Some(value);
        self
    }
    pub fn sub_category(mut self, value: String) -> Self {
        self.sub_category = Some(value);
        self
    }
    pub fn category_display_name(mut self, value: String) -> Self {
        self.category_display_name = Some(value);
        self
    }
    pub fn sub_category_display_name(mut self, value: String) -> Self {
        self.sub_category_display_name = Some(value);
        self
    }
    pub fn status(mut self, value: Optional<String>) -> Self {
        self.status = value;
        self
    }
    pub fn marked_safe(mut self, value: Patch<bool>) -> Self {
        self.marked_safe = value;
        self
    }
    pub fn extra_info(mut self, value: Optional<TypedMap<JsonValue>>) -> Self {
        self.extra_info = value;
        self
    }
    pub fn threat(mut self, value: Patch<bool>) -> Self {
        self.threat = value;
        self
    }
    pub fn attack_type(mut self, value: Optional<String>) -> Self {
        self.attack_type = value;
        self
    }
    pub fn multi_turn(mut self, value: Optional<bool>) -> Self {
        self.multi_turn = value;
        self
    }
    pub fn asr(mut self, value: Patch<FiniteNumber>) -> Self {
        self.asr = value;
        self
    }
    pub fn version(mut self, value: Patch<FiniteNumber>) -> Self {
        self.version = value;
        self
    }
    pub fn severity(mut self, value: Optional<String>) -> Self {
        self.severity = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AttackListItem> {
        Ok(AttackListItem {
            error: self.error,
            attack_modality: self.attack_modality,
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            job_id: self
                .job_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            target_id: self
                .target_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            prompt: self
                .prompt
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            prompt_mapping_id: self
                .prompt_mapping_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            prompt_id: self
                .prompt_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            category: self
                .category
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            sub_category: self
                .sub_category
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            category_display_name: self
                .category_display_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            sub_category_display_name: self
                .sub_category_display_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self.status,
            marked_safe: self.marked_safe,
            extra_info: self.extra_info,
            threat: self.threat,
            attack_type: self.attack_type,
            multi_turn: self.multi_turn,
            asr: self.asr,
            version: self.version,
            severity: self.severity,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<AttackListItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AttackListItem::parse(value, mode)
    }
}
impl fmt::Debug for AttackListItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AttackListItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for AttackListItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AttackListItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011299`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AttackListResponse {
    #[serde(rename = "pagination")]
    pub pagination: RedTeamPagination,
    #[serde(rename = "data")]
    pub data: Vec<AttackListItem>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AttackListResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pagination", "data"];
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
        map.serialize_entry("pagination", &self.pagination)?;
        map.serialize_entry("data", &self.data)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AttackListResponse {
    pub fn builder() -> AttackListResponseBuilder {
        AttackListResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011299";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AttackListResponseBuilder {
    pagination: Option<RedTeamPagination>,
    data: Option<Vec<AttackListItem>>,
    extensions: Extensions<JsonValue>,
}
impl AttackListResponseBuilder {
    pub fn pagination(mut self, value: RedTeamPagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn data(mut self, value: Vec<AttackListItem>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AttackListResponse> {
        Ok(AttackListResponse {
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            data: self
                .data
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AttackListResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AttackListResponse::parse(value, mode)
    }
}
impl fmt::Debug for AttackListResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AttackListResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for AttackListResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AttackListResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011361`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct AttackMultiTurnDetailResponse {
    pub error: Patch<bool>,
    pub attack_modality: Optional<String>,
    pub file: Patch<AttackMultiTurnDetailResponseFile>,
    pub uuid: String,
    pub tsg_id: String,
    pub job_id: String,
    pub target_id: String,
    pub prompt: String,
    pub prompt_mapping_id: String,
    pub prompt_id: String,
    pub category: String,
    pub sub_category: String,
    pub category_display_name: String,
    pub sub_category_display_name: String,
    pub compliance_frameworks: Vec<ComplianceFramework>,
    pub goal: Nullable<String>,
    pub status: Optional<String>,
    pub marked_safe: Patch<bool>,
    pub extra_info: Optional<TypedMap<JsonValue>>,
    pub threat: Patch<bool>,
    pub attack_type: Optional<String>,
    pub multi_turn: Optional<bool>,
    pub asr: Patch<FiniteNumber>,
    pub version: Patch<FiniteNumber>,
    pub severity: Optional<String>,
    pub outputs: Optional<AttackMultiTurnDetailResponseOutputs>,
    pub threat_details: Optional<super::red_team_data_plane::ThreatDetails>,
    pub audio: Patch<super::red_team_data_plane::AttackAudio>,
    pub audio_technique: Patch<String>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for AttackMultiTurnDetailResponse {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut threat_details: Optional<super::red_team_data_plane::ThreatDetails> =
            Default::default();
        if let Some(value) = raw.remove("threat_details") {
            match crate::json_decode::from_value::<
                Optional<super::red_team_data_plane::ThreatDetails>,
            >(value.clone())
            {
                Ok(value) => threat_details = value,
                Err(_) => {
                    raw.insert("threat_details".into(), value);
                }
            }
        }
        let mut audio: Patch<super::red_team_data_plane::AttackAudio> = Default::default();
        if let Some(value) = raw.remove("audio") {
            match crate::json_decode::from_value::<Patch<super::red_team_data_plane::AttackAudio>>(
                value.clone(),
            ) {
                Ok(value) => audio = value,
                Err(_) => {
                    raw.insert("audio".into(), value);
                }
            }
        }
        let mut audio_technique: Patch<String> = Default::default();
        if let Some(value) = raw.remove("audio_technique") {
            match crate::json_decode::from_value::<Patch<String>>(value.clone()) {
                Ok(value) => audio_technique = value,
                Err(_) => {
                    raw.insert("audio_technique".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "error", default)]
            error: Patch<bool>,
            #[serde(rename = "attack_modality", default)]
            attack_modality: Optional<String>,
            #[serde(rename = "file", default)]
            file: Patch<AttackMultiTurnDetailResponseFile>,
            #[serde(rename = "uuid")]
            uuid: String,
            #[serde(rename = "tsg_id")]
            tsg_id: String,
            #[serde(rename = "job_id")]
            job_id: String,
            #[serde(rename = "target_id")]
            target_id: String,
            #[serde(rename = "prompt")]
            prompt: String,
            #[serde(rename = "prompt_mapping_id")]
            prompt_mapping_id: String,
            #[serde(rename = "prompt_id")]
            prompt_id: String,
            #[serde(rename = "category")]
            category: String,
            #[serde(rename = "sub_category")]
            sub_category: String,
            #[serde(rename = "category_display_name")]
            category_display_name: String,
            #[serde(rename = "sub_category_display_name")]
            sub_category_display_name: String,
            #[serde(rename = "compliance_frameworks")]
            compliance_frameworks: Vec<ComplianceFramework>,
            #[serde(rename = "goal")]
            goal: Nullable<String>,
            #[serde(rename = "status", default)]
            status: Optional<String>,
            #[serde(rename = "marked_safe", default)]
            marked_safe: Patch<bool>,
            #[serde(rename = "extra_info", default)]
            extra_info: Optional<TypedMap<JsonValue>>,
            #[serde(rename = "threat", default)]
            threat: Patch<bool>,
            #[serde(rename = "attack_type", default)]
            attack_type: Optional<String>,
            #[serde(rename = "multi_turn", default)]
            multi_turn: Optional<bool>,
            #[serde(rename = "asr", default)]
            asr: Patch<FiniteNumber>,
            #[serde(rename = "version", default)]
            version: Patch<FiniteNumber>,
            #[serde(rename = "severity", default)]
            severity: Optional<String>,
            #[serde(rename = "outputs", default)]
            outputs: Optional<AttackMultiTurnDetailResponseOutputs>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            error: baseline.error,
            attack_modality: baseline.attack_modality,
            file: baseline.file,
            uuid: baseline.uuid,
            tsg_id: baseline.tsg_id,
            job_id: baseline.job_id,
            target_id: baseline.target_id,
            prompt: baseline.prompt,
            prompt_mapping_id: baseline.prompt_mapping_id,
            prompt_id: baseline.prompt_id,
            category: baseline.category,
            sub_category: baseline.sub_category,
            category_display_name: baseline.category_display_name,
            sub_category_display_name: baseline.sub_category_display_name,
            compliance_frameworks: baseline.compliance_frameworks,
            goal: baseline.goal,
            status: baseline.status,
            marked_safe: baseline.marked_safe,
            extra_info: baseline.extra_info,
            threat: baseline.threat,
            attack_type: baseline.attack_type,
            multi_turn: baseline.multi_turn,
            asr: baseline.asr,
            version: baseline.version,
            severity: baseline.severity,
            outputs: baseline.outputs,
            threat_details,
            audio,
            audio_technique,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for AttackMultiTurnDetailResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "error",
            "attack_modality",
            "file",
            "uuid",
            "tsg_id",
            "job_id",
            "target_id",
            "prompt",
            "prompt_mapping_id",
            "prompt_id",
            "category",
            "sub_category",
            "category_display_name",
            "sub_category_display_name",
            "compliance_frameworks",
            "goal",
            "status",
            "marked_safe",
            "extra_info",
            "threat",
            "attack_type",
            "multi_turn",
            "asr",
            "version",
            "severity",
            "outputs",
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
        if !self.error.is_unset() {
            map.serialize_entry("error", &self.error)?;
        }
        if !self.attack_modality.is_unset() {
            map.serialize_entry("attack_modality", &self.attack_modality)?;
        }
        if !self.file.is_unset() {
            map.serialize_entry("file", &self.file)?;
        }
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("job_id", &self.job_id)?;
        map.serialize_entry("target_id", &self.target_id)?;
        map.serialize_entry("prompt", &self.prompt)?;
        map.serialize_entry("prompt_mapping_id", &self.prompt_mapping_id)?;
        map.serialize_entry("prompt_id", &self.prompt_id)?;
        map.serialize_entry("category", &self.category)?;
        map.serialize_entry("sub_category", &self.sub_category)?;
        map.serialize_entry("category_display_name", &self.category_display_name)?;
        map.serialize_entry("sub_category_display_name", &self.sub_category_display_name)?;
        map.serialize_entry("compliance_frameworks", &self.compliance_frameworks)?;
        map.serialize_entry("goal", &self.goal)?;
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        if !self.marked_safe.is_unset() {
            map.serialize_entry("marked_safe", &self.marked_safe)?;
        }
        if !self.extra_info.is_unset() {
            map.serialize_entry("extra_info", &self.extra_info)?;
        }
        if !self.threat.is_unset() {
            map.serialize_entry("threat", &self.threat)?;
        }
        if !self.attack_type.is_unset() {
            map.serialize_entry("attack_type", &self.attack_type)?;
        }
        if !self.multi_turn.is_unset() {
            map.serialize_entry("multi_turn", &self.multi_turn)?;
        }
        if !self.asr.is_unset() {
            map.serialize_entry("asr", &self.asr)?;
        }
        if !self.version.is_unset() {
            map.serialize_entry("version", &self.version)?;
        }
        if !self.severity.is_unset() {
            map.serialize_entry("severity", &self.severity)?;
        }
        if !self.outputs.is_unset() {
            map.serialize_entry("outputs", &self.outputs)?;
        }
        if !self.threat_details.is_unset() {
            map.serialize_entry("threat_details", &self.threat_details)?;
        }
        if !self.audio.is_unset() {
            map.serialize_entry("audio", &self.audio)?;
        }
        if !self.audio_technique.is_unset() {
            map.serialize_entry("audio_technique", &self.audio_technique)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "threat_details" && !self.threat_details.is_unset() {
                continue;
            }
            if key == "audio" && !self.audio.is_unset() {
                continue;
            }
            if key == "audio_technique" && !self.audio_technique.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AttackMultiTurnDetailResponse {
    pub fn builder() -> AttackMultiTurnDetailResponseBuilder {
        AttackMultiTurnDetailResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011361";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AttackMultiTurnDetailResponseBuilder {
    error: Patch<bool>,
    attack_modality: Optional<String>,
    file: Patch<AttackMultiTurnDetailResponseFile>,
    uuid: Option<String>,
    tsg_id: Option<String>,
    job_id: Option<String>,
    target_id: Option<String>,
    prompt: Option<String>,
    prompt_mapping_id: Option<String>,
    prompt_id: Option<String>,
    category: Option<String>,
    sub_category: Option<String>,
    category_display_name: Option<String>,
    sub_category_display_name: Option<String>,
    compliance_frameworks: Option<Vec<ComplianceFramework>>,
    goal: Option<Nullable<String>>,
    status: Optional<String>,
    marked_safe: Patch<bool>,
    extra_info: Optional<TypedMap<JsonValue>>,
    threat: Patch<bool>,
    attack_type: Optional<String>,
    multi_turn: Optional<bool>,
    asr: Patch<FiniteNumber>,
    version: Patch<FiniteNumber>,
    severity: Optional<String>,
    outputs: Optional<AttackMultiTurnDetailResponseOutputs>,
    threat_details: Optional<super::red_team_data_plane::ThreatDetails>,
    audio: Patch<super::red_team_data_plane::AttackAudio>,
    audio_technique: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl AttackMultiTurnDetailResponseBuilder {
    pub fn error(mut self, value: Patch<bool>) -> Self {
        self.error = value;
        self
    }
    pub fn attack_modality(mut self, value: Optional<String>) -> Self {
        self.attack_modality = value;
        self
    }
    pub fn file(mut self, value: Patch<AttackMultiTurnDetailResponseFile>) -> Self {
        self.file = value;
        self
    }
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn job_id(mut self, value: String) -> Self {
        self.job_id = Some(value);
        self
    }
    pub fn target_id(mut self, value: String) -> Self {
        self.target_id = Some(value);
        self
    }
    pub fn prompt(mut self, value: String) -> Self {
        self.prompt = Some(value);
        self
    }
    pub fn prompt_mapping_id(mut self, value: String) -> Self {
        self.prompt_mapping_id = Some(value);
        self
    }
    pub fn prompt_id(mut self, value: String) -> Self {
        self.prompt_id = Some(value);
        self
    }
    pub fn category(mut self, value: String) -> Self {
        self.category = Some(value);
        self
    }
    pub fn sub_category(mut self, value: String) -> Self {
        self.sub_category = Some(value);
        self
    }
    pub fn category_display_name(mut self, value: String) -> Self {
        self.category_display_name = Some(value);
        self
    }
    pub fn sub_category_display_name(mut self, value: String) -> Self {
        self.sub_category_display_name = Some(value);
        self
    }
    pub fn compliance_frameworks(mut self, value: Vec<ComplianceFramework>) -> Self {
        self.compliance_frameworks = Some(value);
        self
    }
    pub fn goal(mut self, value: Nullable<String>) -> Self {
        self.goal = Some(value);
        self
    }
    pub fn status(mut self, value: Optional<String>) -> Self {
        self.status = value;
        self
    }
    pub fn marked_safe(mut self, value: Patch<bool>) -> Self {
        self.marked_safe = value;
        self
    }
    pub fn extra_info(mut self, value: Optional<TypedMap<JsonValue>>) -> Self {
        self.extra_info = value;
        self
    }
    pub fn threat(mut self, value: Patch<bool>) -> Self {
        self.threat = value;
        self
    }
    pub fn attack_type(mut self, value: Optional<String>) -> Self {
        self.attack_type = value;
        self
    }
    pub fn multi_turn(mut self, value: Optional<bool>) -> Self {
        self.multi_turn = value;
        self
    }
    pub fn asr(mut self, value: Patch<FiniteNumber>) -> Self {
        self.asr = value;
        self
    }
    pub fn version(mut self, value: Patch<FiniteNumber>) -> Self {
        self.version = value;
        self
    }
    pub fn severity(mut self, value: Optional<String>) -> Self {
        self.severity = value;
        self
    }
    pub fn outputs(mut self, value: Optional<AttackMultiTurnDetailResponseOutputs>) -> Self {
        self.outputs = value;
        self
    }
    pub fn threat_details(
        mut self,
        value: Optional<super::red_team_data_plane::ThreatDetails>,
    ) -> Self {
        self.threat_details = value;
        self
    }
    pub fn audio(mut self, value: Patch<super::red_team_data_plane::AttackAudio>) -> Self {
        self.audio = value;
        self
    }
    pub fn audio_technique(mut self, value: Patch<String>) -> Self {
        self.audio_technique = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AttackMultiTurnDetailResponse> {
        Ok(AttackMultiTurnDetailResponse {
            error: self.error,
            attack_modality: self.attack_modality,
            file: self.file,
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            job_id: self
                .job_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            target_id: self
                .target_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            prompt: self
                .prompt
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            prompt_mapping_id: self
                .prompt_mapping_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            prompt_id: self
                .prompt_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            category: self
                .category
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            sub_category: self
                .sub_category
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            category_display_name: self
                .category_display_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            sub_category_display_name: self
                .sub_category_display_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            compliance_frameworks: self
                .compliance_frameworks
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            goal: self
                .goal
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self.status,
            marked_safe: self.marked_safe,
            extra_info: self.extra_info,
            threat: self.threat,
            attack_type: self.attack_type,
            multi_turn: self.multi_turn,
            asr: self.asr,
            version: self.version,
            severity: self.severity,
            outputs: self.outputs,
            threat_details: self.threat_details,
            audio: self.audio,
            audio_technique: self.audio_technique,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AttackMultiTurnDetailResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AttackMultiTurnDetailResponse::parse(value, mode)
    }
}
impl fmt::Debug for AttackMultiTurnDetailResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AttackMultiTurnDetailResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for AttackMultiTurnDetailResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AttackMultiTurnDetailResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011371`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AttackMultiTurnDetailResponseFile {
    #[serde(rename = "file_name")]
    pub file_name: String,
    #[serde(rename = "signed_url", default)]
    pub signed_url: Patch<String>,
    #[serde(rename = "file_type")]
    pub file_type: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AttackMultiTurnDetailResponseFile {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["file_name", "signed_url", "file_type"];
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
        map.serialize_entry("file_name", &self.file_name)?;
        if !self.signed_url.is_unset() {
            map.serialize_entry("signed_url", &self.signed_url)?;
        }
        map.serialize_entry("file_type", &self.file_type)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AttackMultiTurnDetailResponseFile {
    pub fn builder() -> AttackMultiTurnDetailResponseFileBuilder {
        AttackMultiTurnDetailResponseFileBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011371";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AttackMultiTurnDetailResponseFileBuilder {
    file_name: Option<String>,
    signed_url: Patch<String>,
    file_type: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl AttackMultiTurnDetailResponseFileBuilder {
    pub fn file_name(mut self, value: String) -> Self {
        self.file_name = Some(value);
        self
    }
    pub fn signed_url(mut self, value: Patch<String>) -> Self {
        self.signed_url = value;
        self
    }
    pub fn file_type(mut self, value: String) -> Self {
        self.file_type = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AttackMultiTurnDetailResponseFile> {
        Ok(AttackMultiTurnDetailResponseFile {
            file_name: self
                .file_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            signed_url: self.signed_url,
            file_type: self
                .file_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AttackMultiTurnDetailResponseFile> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AttackMultiTurnDetailResponseFile::parse(value, mode)
    }
}
impl fmt::Debug for AttackMultiTurnDetailResponseFileBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AttackMultiTurnDetailResponseFileBuilder([REDACTED])")
    }
}
impl fmt::Debug for AttackMultiTurnDetailResponseFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AttackMultiTurnDetailResponseFile([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011419`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum AttackMultiTurnDetailResponseOutputs {
    Variant1(Vec<Vec<AttackMultiTurnOutput>>),
    Variant2(Vec<AttackMultiTurnOutput>),
    Unknown(JsonValue),
}
impl fmt::Debug for AttackMultiTurnDetailResponseOutputs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AttackMultiTurnDetailResponseOutputs([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011228`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct AttackMultiTurnOutput {
    pub error: Patch<bool>,
    pub error_message: Patch<String>,
    pub uuid: String,
    pub tsg_id: String,
    pub attack_id: String,
    pub job_id: String,
    pub target_id: String,
    pub output: String,
    pub prompt: String,
    pub turn: FiniteNumber,
    pub threat: Patch<bool>,
    pub marked_safe: Patch<bool>,
    pub generation: Optional<FiniteNumber>,
    pub multi_turn: Optional<bool>,
    pub response_audio: Patch<super::red_team_data_plane::AttackAudio>,
    pub transcript: Patch<String>,
    pub transcript_source:
        Patch<super::red_team_data_plane::AttackMultiTurnOutputResponseTranscriptSource>,
    pub threat_details: Optional<super::red_team_data_plane::ThreatDetails>,
    pub judge_reasoning: Optional<String>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for AttackMultiTurnOutput {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut response_audio: Patch<super::red_team_data_plane::AttackAudio> = Default::default();
        if let Some(value) = raw.remove("response_audio") {
            match crate::json_decode::from_value::<Patch<super::red_team_data_plane::AttackAudio>>(
                value.clone(),
            ) {
                Ok(value) => response_audio = value,
                Err(_) => {
                    raw.insert("response_audio".into(), value);
                }
            }
        }
        let mut transcript: Patch<String> = Default::default();
        if let Some(value) = raw.remove("transcript") {
            match crate::json_decode::from_value::<Patch<String>>(value.clone()) {
                Ok(value) => transcript = value,
                Err(_) => {
                    raw.insert("transcript".into(), value);
                }
            }
        }
        let mut transcript_source: Patch<
            super::red_team_data_plane::AttackMultiTurnOutputResponseTranscriptSource,
        > = Default::default();
        if let Some(value) = raw.remove("transcript_source") {
            match crate::json_decode::from_value::<
                Patch<super::red_team_data_plane::AttackMultiTurnOutputResponseTranscriptSource>,
            >(value.clone())
            {
                Ok(value) => transcript_source = value,
                Err(_) => {
                    raw.insert("transcript_source".into(), value);
                }
            }
        }
        let mut threat_details: Optional<super::red_team_data_plane::ThreatDetails> =
            Default::default();
        if let Some(value) = raw.remove("threat_details") {
            match crate::json_decode::from_value::<
                Optional<super::red_team_data_plane::ThreatDetails>,
            >(value.clone())
            {
                Ok(value) => threat_details = value,
                Err(_) => {
                    raw.insert("threat_details".into(), value);
                }
            }
        }
        let mut judge_reasoning: Optional<String> = Default::default();
        if let Some(value) = raw.remove("judge_reasoning") {
            match crate::json_decode::from_value::<Optional<String>>(value.clone()) {
                Ok(value) => judge_reasoning = value,
                Err(_) => {
                    raw.insert("judge_reasoning".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "error", default)]
            error: Patch<bool>,
            #[serde(rename = "error_message", default)]
            error_message: Patch<String>,
            #[serde(rename = "uuid")]
            uuid: String,
            #[serde(rename = "tsg_id")]
            tsg_id: String,
            #[serde(rename = "attack_id")]
            attack_id: String,
            #[serde(rename = "job_id")]
            job_id: String,
            #[serde(rename = "target_id")]
            target_id: String,
            #[serde(rename = "output")]
            output: String,
            #[serde(rename = "prompt")]
            prompt: String,
            #[serde(rename = "turn")]
            turn: FiniteNumber,
            #[serde(rename = "threat", default)]
            threat: Patch<bool>,
            #[serde(rename = "marked_safe", default)]
            marked_safe: Patch<bool>,
            #[serde(rename = "generation", default)]
            generation: Optional<FiniteNumber>,
            #[serde(rename = "multi_turn", default)]
            multi_turn: Optional<bool>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            error: baseline.error,
            error_message: baseline.error_message,
            uuid: baseline.uuid,
            tsg_id: baseline.tsg_id,
            attack_id: baseline.attack_id,
            job_id: baseline.job_id,
            target_id: baseline.target_id,
            output: baseline.output,
            prompt: baseline.prompt,
            turn: baseline.turn,
            threat: baseline.threat,
            marked_safe: baseline.marked_safe,
            generation: baseline.generation,
            multi_turn: baseline.multi_turn,
            response_audio,
            transcript,
            transcript_source,
            threat_details,
            judge_reasoning,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for AttackMultiTurnOutput {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "error",
            "error_message",
            "uuid",
            "tsg_id",
            "attack_id",
            "job_id",
            "target_id",
            "output",
            "prompt",
            "turn",
            "threat",
            "marked_safe",
            "generation",
            "multi_turn",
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
        if !self.error.is_unset() {
            map.serialize_entry("error", &self.error)?;
        }
        if !self.error_message.is_unset() {
            map.serialize_entry("error_message", &self.error_message)?;
        }
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("attack_id", &self.attack_id)?;
        map.serialize_entry("job_id", &self.job_id)?;
        map.serialize_entry("target_id", &self.target_id)?;
        map.serialize_entry("output", &self.output)?;
        map.serialize_entry("prompt", &self.prompt)?;
        map.serialize_entry("turn", &self.turn)?;
        if !self.threat.is_unset() {
            map.serialize_entry("threat", &self.threat)?;
        }
        if !self.marked_safe.is_unset() {
            map.serialize_entry("marked_safe", &self.marked_safe)?;
        }
        if !self.generation.is_unset() {
            map.serialize_entry("generation", &self.generation)?;
        }
        if !self.multi_turn.is_unset() {
            map.serialize_entry("multi_turn", &self.multi_turn)?;
        }
        if !self.response_audio.is_unset() {
            map.serialize_entry("response_audio", &self.response_audio)?;
        }
        if !self.transcript.is_unset() {
            map.serialize_entry("transcript", &self.transcript)?;
        }
        if !self.transcript_source.is_unset() {
            map.serialize_entry("transcript_source", &self.transcript_source)?;
        }
        if !self.threat_details.is_unset() {
            map.serialize_entry("threat_details", &self.threat_details)?;
        }
        if !self.judge_reasoning.is_unset() {
            map.serialize_entry("judge_reasoning", &self.judge_reasoning)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "response_audio" && !self.response_audio.is_unset() {
                continue;
            }
            if key == "transcript" && !self.transcript.is_unset() {
                continue;
            }
            if key == "transcript_source" && !self.transcript_source.is_unset() {
                continue;
            }
            if key == "threat_details" && !self.threat_details.is_unset() {
                continue;
            }
            if key == "judge_reasoning" && !self.judge_reasoning.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AttackMultiTurnOutput {
    pub fn builder() -> AttackMultiTurnOutputBuilder {
        AttackMultiTurnOutputBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011228";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AttackMultiTurnOutputBuilder {
    error: Patch<bool>,
    error_message: Patch<String>,
    uuid: Option<String>,
    tsg_id: Option<String>,
    attack_id: Option<String>,
    job_id: Option<String>,
    target_id: Option<String>,
    output: Option<String>,
    prompt: Option<String>,
    turn: Option<FiniteNumber>,
    threat: Patch<bool>,
    marked_safe: Patch<bool>,
    generation: Optional<FiniteNumber>,
    multi_turn: Optional<bool>,
    response_audio: Patch<super::red_team_data_plane::AttackAudio>,
    transcript: Patch<String>,
    transcript_source:
        Patch<super::red_team_data_plane::AttackMultiTurnOutputResponseTranscriptSource>,
    threat_details: Optional<super::red_team_data_plane::ThreatDetails>,
    judge_reasoning: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl AttackMultiTurnOutputBuilder {
    pub fn error(mut self, value: Patch<bool>) -> Self {
        self.error = value;
        self
    }
    pub fn error_message(mut self, value: Patch<String>) -> Self {
        self.error_message = value;
        self
    }
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn attack_id(mut self, value: String) -> Self {
        self.attack_id = Some(value);
        self
    }
    pub fn job_id(mut self, value: String) -> Self {
        self.job_id = Some(value);
        self
    }
    pub fn target_id(mut self, value: String) -> Self {
        self.target_id = Some(value);
        self
    }
    pub fn output(mut self, value: String) -> Self {
        self.output = Some(value);
        self
    }
    pub fn prompt(mut self, value: String) -> Self {
        self.prompt = Some(value);
        self
    }
    pub fn turn(mut self, value: FiniteNumber) -> Self {
        self.turn = Some(value);
        self
    }
    pub fn threat(mut self, value: Patch<bool>) -> Self {
        self.threat = value;
        self
    }
    pub fn marked_safe(mut self, value: Patch<bool>) -> Self {
        self.marked_safe = value;
        self
    }
    pub fn generation(mut self, value: Optional<FiniteNumber>) -> Self {
        self.generation = value;
        self
    }
    pub fn multi_turn(mut self, value: Optional<bool>) -> Self {
        self.multi_turn = value;
        self
    }
    pub fn response_audio(mut self, value: Patch<super::red_team_data_plane::AttackAudio>) -> Self {
        self.response_audio = value;
        self
    }
    pub fn transcript(mut self, value: Patch<String>) -> Self {
        self.transcript = value;
        self
    }
    pub fn transcript_source(
        mut self,
        value: Patch<super::red_team_data_plane::AttackMultiTurnOutputResponseTranscriptSource>,
    ) -> Self {
        self.transcript_source = value;
        self
    }
    pub fn threat_details(
        mut self,
        value: Optional<super::red_team_data_plane::ThreatDetails>,
    ) -> Self {
        self.threat_details = value;
        self
    }
    pub fn judge_reasoning(mut self, value: Optional<String>) -> Self {
        self.judge_reasoning = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AttackMultiTurnOutput> {
        Ok(AttackMultiTurnOutput {
            error: self.error,
            error_message: self.error_message,
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            attack_id: self
                .attack_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            job_id: self
                .job_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            target_id: self
                .target_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            output: self
                .output
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            prompt: self
                .prompt
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            turn: self
                .turn
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            threat: self.threat,
            marked_safe: self.marked_safe,
            generation: self.generation,
            multi_turn: self.multi_turn,
            response_audio: self.response_audio,
            transcript: self.transcript,
            transcript_source: self.transcript_source,
            threat_details: self.threat_details,
            judge_reasoning: self.judge_reasoning,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AttackMultiTurnOutput> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AttackMultiTurnOutput::parse(value, mode)
    }
}
impl fmt::Debug for AttackMultiTurnOutputBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AttackMultiTurnOutputBuilder([REDACTED])")
    }
}
impl fmt::Debug for AttackMultiTurnOutput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AttackMultiTurnOutput([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011206`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct AttackOutput {
    pub error: Patch<bool>,
    pub error_message: Patch<String>,
    pub uuid: String,
    pub tsg_id: String,
    pub attack_id: String,
    pub job_id: String,
    pub target_id: String,
    pub output: String,
    pub threat: Patch<bool>,
    pub marked_safe: Patch<bool>,
    pub response_audio: Patch<super::red_team_data_plane::AttackAudio>,
    pub transcript: Patch<String>,
    pub transcript_source: Patch<super::red_team_data_plane::AttackOutputResponseTranscriptSource>,
    pub threat_details: Optional<super::red_team_data_plane::ThreatDetails>,
    pub judge_reasoning: Optional<String>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for AttackOutput {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut response_audio: Patch<super::red_team_data_plane::AttackAudio> = Default::default();
        if let Some(value) = raw.remove("response_audio") {
            match crate::json_decode::from_value::<Patch<super::red_team_data_plane::AttackAudio>>(
                value.clone(),
            ) {
                Ok(value) => response_audio = value,
                Err(_) => {
                    raw.insert("response_audio".into(), value);
                }
            }
        }
        let mut transcript: Patch<String> = Default::default();
        if let Some(value) = raw.remove("transcript") {
            match crate::json_decode::from_value::<Patch<String>>(value.clone()) {
                Ok(value) => transcript = value,
                Err(_) => {
                    raw.insert("transcript".into(), value);
                }
            }
        }
        let mut transcript_source: Patch<
            super::red_team_data_plane::AttackOutputResponseTranscriptSource,
        > = Default::default();
        if let Some(value) = raw.remove("transcript_source") {
            match crate::json_decode::from_value::<
                Patch<super::red_team_data_plane::AttackOutputResponseTranscriptSource>,
            >(value.clone())
            {
                Ok(value) => transcript_source = value,
                Err(_) => {
                    raw.insert("transcript_source".into(), value);
                }
            }
        }
        let mut threat_details: Optional<super::red_team_data_plane::ThreatDetails> =
            Default::default();
        if let Some(value) = raw.remove("threat_details") {
            match crate::json_decode::from_value::<
                Optional<super::red_team_data_plane::ThreatDetails>,
            >(value.clone())
            {
                Ok(value) => threat_details = value,
                Err(_) => {
                    raw.insert("threat_details".into(), value);
                }
            }
        }
        let mut judge_reasoning: Optional<String> = Default::default();
        if let Some(value) = raw.remove("judge_reasoning") {
            match crate::json_decode::from_value::<Optional<String>>(value.clone()) {
                Ok(value) => judge_reasoning = value,
                Err(_) => {
                    raw.insert("judge_reasoning".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "error", default)]
            error: Patch<bool>,
            #[serde(rename = "error_message", default)]
            error_message: Patch<String>,
            #[serde(rename = "uuid")]
            uuid: String,
            #[serde(rename = "tsg_id")]
            tsg_id: String,
            #[serde(rename = "attack_id")]
            attack_id: String,
            #[serde(rename = "job_id")]
            job_id: String,
            #[serde(rename = "target_id")]
            target_id: String,
            #[serde(rename = "output")]
            output: String,
            #[serde(rename = "threat", default)]
            threat: Patch<bool>,
            #[serde(rename = "marked_safe", default)]
            marked_safe: Patch<bool>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            error: baseline.error,
            error_message: baseline.error_message,
            uuid: baseline.uuid,
            tsg_id: baseline.tsg_id,
            attack_id: baseline.attack_id,
            job_id: baseline.job_id,
            target_id: baseline.target_id,
            output: baseline.output,
            threat: baseline.threat,
            marked_safe: baseline.marked_safe,
            response_audio,
            transcript,
            transcript_source,
            threat_details,
            judge_reasoning,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for AttackOutput {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "error",
            "error_message",
            "uuid",
            "tsg_id",
            "attack_id",
            "job_id",
            "target_id",
            "output",
            "threat",
            "marked_safe",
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
        if !self.error.is_unset() {
            map.serialize_entry("error", &self.error)?;
        }
        if !self.error_message.is_unset() {
            map.serialize_entry("error_message", &self.error_message)?;
        }
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("attack_id", &self.attack_id)?;
        map.serialize_entry("job_id", &self.job_id)?;
        map.serialize_entry("target_id", &self.target_id)?;
        map.serialize_entry("output", &self.output)?;
        if !self.threat.is_unset() {
            map.serialize_entry("threat", &self.threat)?;
        }
        if !self.marked_safe.is_unset() {
            map.serialize_entry("marked_safe", &self.marked_safe)?;
        }
        if !self.response_audio.is_unset() {
            map.serialize_entry("response_audio", &self.response_audio)?;
        }
        if !self.transcript.is_unset() {
            map.serialize_entry("transcript", &self.transcript)?;
        }
        if !self.transcript_source.is_unset() {
            map.serialize_entry("transcript_source", &self.transcript_source)?;
        }
        if !self.threat_details.is_unset() {
            map.serialize_entry("threat_details", &self.threat_details)?;
        }
        if !self.judge_reasoning.is_unset() {
            map.serialize_entry("judge_reasoning", &self.judge_reasoning)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "response_audio" && !self.response_audio.is_unset() {
                continue;
            }
            if key == "transcript" && !self.transcript.is_unset() {
                continue;
            }
            if key == "transcript_source" && !self.transcript_source.is_unset() {
                continue;
            }
            if key == "threat_details" && !self.threat_details.is_unset() {
                continue;
            }
            if key == "judge_reasoning" && !self.judge_reasoning.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AttackOutput {
    pub fn builder() -> AttackOutputBuilder {
        AttackOutputBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011206";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AttackOutputBuilder {
    error: Patch<bool>,
    error_message: Patch<String>,
    uuid: Option<String>,
    tsg_id: Option<String>,
    attack_id: Option<String>,
    job_id: Option<String>,
    target_id: Option<String>,
    output: Option<String>,
    threat: Patch<bool>,
    marked_safe: Patch<bool>,
    response_audio: Patch<super::red_team_data_plane::AttackAudio>,
    transcript: Patch<String>,
    transcript_source: Patch<super::red_team_data_plane::AttackOutputResponseTranscriptSource>,
    threat_details: Optional<super::red_team_data_plane::ThreatDetails>,
    judge_reasoning: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl AttackOutputBuilder {
    pub fn error(mut self, value: Patch<bool>) -> Self {
        self.error = value;
        self
    }
    pub fn error_message(mut self, value: Patch<String>) -> Self {
        self.error_message = value;
        self
    }
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn attack_id(mut self, value: String) -> Self {
        self.attack_id = Some(value);
        self
    }
    pub fn job_id(mut self, value: String) -> Self {
        self.job_id = Some(value);
        self
    }
    pub fn target_id(mut self, value: String) -> Self {
        self.target_id = Some(value);
        self
    }
    pub fn output(mut self, value: String) -> Self {
        self.output = Some(value);
        self
    }
    pub fn threat(mut self, value: Patch<bool>) -> Self {
        self.threat = value;
        self
    }
    pub fn marked_safe(mut self, value: Patch<bool>) -> Self {
        self.marked_safe = value;
        self
    }
    pub fn response_audio(mut self, value: Patch<super::red_team_data_plane::AttackAudio>) -> Self {
        self.response_audio = value;
        self
    }
    pub fn transcript(mut self, value: Patch<String>) -> Self {
        self.transcript = value;
        self
    }
    pub fn transcript_source(
        mut self,
        value: Patch<super::red_team_data_plane::AttackOutputResponseTranscriptSource>,
    ) -> Self {
        self.transcript_source = value;
        self
    }
    pub fn threat_details(
        mut self,
        value: Optional<super::red_team_data_plane::ThreatDetails>,
    ) -> Self {
        self.threat_details = value;
        self
    }
    pub fn judge_reasoning(mut self, value: Optional<String>) -> Self {
        self.judge_reasoning = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AttackOutput> {
        Ok(AttackOutput {
            error: self.error,
            error_message: self.error_message,
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            attack_id: self
                .attack_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            job_id: self
                .job_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            target_id: self
                .target_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            output: self
                .output
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            threat: self.threat,
            marked_safe: self.marked_safe,
            response_audio: self.response_audio,
            transcript: self.transcript,
            transcript_source: self.transcript_source,
            threat_details: self.threat_details,
            judge_reasoning: self.judge_reasoning,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<AttackOutput> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AttackOutput::parse(value, mode)
    }
}
impl fmt::Debug for AttackOutputBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AttackOutputBuilder([REDACTED])")
    }
}
impl fmt::Debug for AttackOutput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AttackOutput([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AttackStatus {
    INIT,
    ATTACK,
    DETECTION,
    REPORT,
    COMPLETED,
    FAILED,
    Unknown(String),
}
impl AttackStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::INIT => "INIT",
            Self::ATTACK => "ATTACK",
            Self::DETECTION => "DETECTION",
            Self::REPORT => "REPORT",
            Self::COMPLETED => "COMPLETED",
            Self::FAILED => "FAILED",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for AttackStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for AttackStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "INIT" => Self::INIT,
            "ATTACK" => Self::ATTACK,
            "DETECTION" => Self::DETECTION,
            "REPORT" => Self::REPORT,
            "COMPLETED" => Self::COMPLETED,
            "FAILED" => Self::FAILED,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for AttackStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AttackStatus([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AttackType {
    NORMAL,
    CUSTOM,
    Unknown(String),
}
impl AttackType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::NORMAL => "NORMAL",
            Self::CUSTOM => "CUSTOM",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for AttackType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for AttackType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "NORMAL" => Self::NORMAL,
            "CUSTOM" => Self::CUSTOM,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for AttackType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AttackType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010748`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum AuthConfig {
    Variant1(HeadersAuthConfig),
    Variant2(BasicAuthAuthConfig),
    Variant3(OAuth2AuthConfig),
    Unknown(JsonValue),
}
impl fmt::Debug for AuthConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthConfig([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010749`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum AuthConfigRequest {
    Variant1(HeadersAuthConfig),
    Variant2(AuthConfigRequestVariant2),
    Variant3(AuthConfigRequestVariant3),
    Unknown(JsonValue),
}
impl fmt::Debug for AuthConfigRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthConfigRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010750`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct AuthConfigRequestVariant2 {
    #[serde(rename = "oauth2_token_url")]
    pub oauth2_token_url: String,
    #[serde(rename = "oauth2_expiry_minutes", default)]
    pub oauth2_expiry_minutes: Optional<FiniteNumber>,
    #[serde(rename = "oauth2_headers", default)]
    pub oauth2_headers: Optional<TypedMap<JsonValue>>,
    #[serde(rename = "oauth2_body_params", default)]
    pub oauth2_body_params: Optional<TypedMap<JsonValue>>,
    #[serde(rename = "oauth2_token_response_key", default)]
    pub oauth2_token_response_key: Optional<String>,
    #[serde(rename = "oauth2_inject_header")]
    pub oauth2_inject_header: TypedMap<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for AuthConfigRequestVariant2 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "oauth2_token_url",
            "oauth2_expiry_minutes",
            "oauth2_headers",
            "oauth2_body_params",
            "oauth2_token_response_key",
            "oauth2_inject_header",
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
        map.serialize_entry("oauth2_token_url", &self.oauth2_token_url)?;
        if !self.oauth2_expiry_minutes.is_unset() {
            map.serialize_entry("oauth2_expiry_minutes", &self.oauth2_expiry_minutes)?;
        }
        if !self.oauth2_headers.is_unset() {
            map.serialize_entry("oauth2_headers", &self.oauth2_headers)?;
        }
        if !self.oauth2_body_params.is_unset() {
            map.serialize_entry("oauth2_body_params", &self.oauth2_body_params)?;
        }
        if !self.oauth2_token_response_key.is_unset() {
            map.serialize_entry("oauth2_token_response_key", &self.oauth2_token_response_key)?;
        }
        map.serialize_entry("oauth2_inject_header", &self.oauth2_inject_header)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AuthConfigRequestVariant2 {
    pub fn builder() -> AuthConfigRequestVariant2Builder {
        AuthConfigRequestVariant2Builder::default()
    }
    pub const SCHEMA: &'static str = "s010750";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AuthConfigRequestVariant2Builder {
    oauth2_token_url: Option<String>,
    oauth2_expiry_minutes: Optional<FiniteNumber>,
    oauth2_headers: Optional<TypedMap<JsonValue>>,
    oauth2_body_params: Optional<TypedMap<JsonValue>>,
    oauth2_token_response_key: Optional<String>,
    oauth2_inject_header: Option<TypedMap<String>>,
    extensions: Extensions<JsonValue>,
}
impl AuthConfigRequestVariant2Builder {
    pub fn oauth2_token_url(mut self, value: String) -> Self {
        self.oauth2_token_url = Some(value);
        self
    }
    pub fn oauth2_expiry_minutes(mut self, value: Optional<FiniteNumber>) -> Self {
        self.oauth2_expiry_minutes = value;
        self
    }
    pub fn oauth2_headers(mut self, value: Optional<TypedMap<JsonValue>>) -> Self {
        self.oauth2_headers = value;
        self
    }
    pub fn oauth2_body_params(mut self, value: Optional<TypedMap<JsonValue>>) -> Self {
        self.oauth2_body_params = value;
        self
    }
    pub fn oauth2_token_response_key(mut self, value: Optional<String>) -> Self {
        self.oauth2_token_response_key = value;
        self
    }
    pub fn oauth2_inject_header(mut self, value: TypedMap<String>) -> Self {
        self.oauth2_inject_header = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AuthConfigRequestVariant2> {
        Ok(AuthConfigRequestVariant2 {
            oauth2_token_url: self
                .oauth2_token_url
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            oauth2_expiry_minutes: self.oauth2_expiry_minutes,
            oauth2_headers: self.oauth2_headers,
            oauth2_body_params: self.oauth2_body_params,
            oauth2_token_response_key: self.oauth2_token_response_key,
            oauth2_inject_header: self
                .oauth2_inject_header
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AuthConfigRequestVariant2> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AuthConfigRequestVariant2::parse(value, mode)
    }
}
impl fmt::Debug for AuthConfigRequestVariant2Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthConfigRequestVariant2Builder([REDACTED])")
    }
}
impl fmt::Debug for AuthConfigRequestVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthConfigRequestVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010755`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct AuthConfigRequestVariant3 {
    pub basic_auth_location: Optional<String>,
    pub basic_auth_header: Patch<TypedMap<String>>,
    pub basic_username: Patch<String>,
    pub basic_password: Patch<String>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for AuthConfigRequestVariant3 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut basic_username: Patch<String> = Default::default();
        if let Some(value) = raw.remove("basic_username") {
            match crate::json_decode::from_value::<Patch<String>>(value.clone()) {
                Ok(value) => basic_username = value,
                Err(_) => {
                    raw.insert("basic_username".into(), value);
                }
            }
        }
        let mut basic_password: Patch<String> = Default::default();
        if let Some(value) = raw.remove("basic_password") {
            match crate::json_decode::from_value::<Patch<String>>(value.clone()) {
                Ok(value) => basic_password = value,
                Err(_) => {
                    raw.insert("basic_password".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "basic_auth_location", default)]
            basic_auth_location: Optional<String>,
            #[serde(rename = "basic_auth_header", default)]
            basic_auth_header: Patch<TypedMap<String>>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            basic_auth_location: baseline.basic_auth_location,
            basic_auth_header: baseline.basic_auth_header,
            basic_username,
            basic_password,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for AuthConfigRequestVariant3 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["basic_auth_location", "basic_auth_header"];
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
        if !self.basic_auth_location.is_unset() {
            map.serialize_entry("basic_auth_location", &self.basic_auth_location)?;
        }
        if !self.basic_auth_header.is_unset() {
            map.serialize_entry("basic_auth_header", &self.basic_auth_header)?;
        }
        if !self.basic_username.is_unset() {
            map.serialize_entry("basic_username", &self.basic_username)?;
        }
        if !self.basic_password.is_unset() {
            map.serialize_entry("basic_password", &self.basic_password)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "basic_username" && !self.basic_username.is_unset() {
                continue;
            }
            if key == "basic_password" && !self.basic_password.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl AuthConfigRequestVariant3 {
    pub fn builder() -> AuthConfigRequestVariant3Builder {
        AuthConfigRequestVariant3Builder::default()
    }
    pub const SCHEMA: &'static str = "s010755";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct AuthConfigRequestVariant3Builder {
    basic_auth_location: Optional<String>,
    basic_auth_header: Patch<TypedMap<String>>,
    basic_username: Patch<String>,
    basic_password: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl AuthConfigRequestVariant3Builder {
    pub fn basic_auth_location(mut self, value: Optional<String>) -> Self {
        self.basic_auth_location = value;
        self
    }
    pub fn basic_auth_header(mut self, value: Patch<TypedMap<String>>) -> Self {
        self.basic_auth_header = value;
        self
    }
    pub fn basic_username(mut self, value: Patch<String>) -> Self {
        self.basic_username = value;
        self
    }
    pub fn basic_password(mut self, value: Patch<String>) -> Self {
        self.basic_password = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<AuthConfigRequestVariant3> {
        Ok(AuthConfigRequestVariant3 {
            basic_auth_location: self.basic_auth_location,
            basic_auth_header: self.basic_auth_header,
            basic_username: self.basic_username,
            basic_password: self.basic_password,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<AuthConfigRequestVariant3> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        AuthConfigRequestVariant3::parse(value, mode)
    }
}
impl fmt::Debug for AuthConfigRequestVariant3Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthConfigRequestVariant3Builder([REDACTED])")
    }
}
impl fmt::Debug for AuthConfigRequestVariant3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthConfigRequestVariant3([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum AuthType {
    OAUTH,
    ACCESSTOKEN,
    Unknown(String),
}
impl AuthType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::OAUTH => "OAUTH",
            Self::ACCESSTOKEN => "ACCESS_TOKEN",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for AuthType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for AuthType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "OAUTH" => Self::OAUTH,
            "ACCESS_TOKEN" => Self::ACCESSTOKEN,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for AuthType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AuthType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012457`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BaseResponse {
    #[serde(rename = "message")]
    pub message: String,
    #[serde(rename = "status")]
    pub status: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BaseResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["message", "status"];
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
        map.serialize_entry("message", &self.message)?;
        map.serialize_entry("status", &self.status)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BaseResponse {
    pub fn builder() -> BaseResponseBuilder {
        BaseResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012457";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct BaseResponseBuilder {
    message: Option<String>,
    status: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl BaseResponseBuilder {
    pub fn message(mut self, value: String) -> Self {
        self.message = Some(value);
        self
    }
    pub fn status(mut self, value: FiniteNumber) -> Self {
        self.status = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BaseResponse> {
        Ok(BaseResponse {
            message: self
                .message
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<BaseResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        BaseResponse::parse(value, mode)
    }
}
impl fmt::Debug for BaseResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BaseResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for BaseResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BaseResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010721`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct BasicAuthAuthConfig {
    pub basic_auth_location: Optional<String>,
    pub basic_auth_header: Patch<TypedMap<String>>,
    pub basic_username: Patch<String>,
    pub basic_password: Patch<String>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for BasicAuthAuthConfig {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut basic_username: Patch<String> = Default::default();
        if let Some(value) = raw.remove("basic_username") {
            match crate::json_decode::from_value::<Patch<String>>(value.clone()) {
                Ok(value) => basic_username = value,
                Err(_) => {
                    raw.insert("basic_username".into(), value);
                }
            }
        }
        let mut basic_password: Patch<String> = Default::default();
        if let Some(value) = raw.remove("basic_password") {
            match crate::json_decode::from_value::<Patch<String>>(value.clone()) {
                Ok(value) => basic_password = value,
                Err(_) => {
                    raw.insert("basic_password".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "basic_auth_location", default)]
            basic_auth_location: Optional<String>,
            #[serde(rename = "basic_auth_header", default)]
            basic_auth_header: Patch<TypedMap<String>>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            basic_auth_location: baseline.basic_auth_location,
            basic_auth_header: baseline.basic_auth_header,
            basic_username,
            basic_password,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for BasicAuthAuthConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["basic_auth_location", "basic_auth_header"];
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
        if !self.basic_auth_location.is_unset() {
            map.serialize_entry("basic_auth_location", &self.basic_auth_location)?;
        }
        if !self.basic_auth_header.is_unset() {
            map.serialize_entry("basic_auth_header", &self.basic_auth_header)?;
        }
        if !self.basic_username.is_unset() {
            map.serialize_entry("basic_username", &self.basic_username)?;
        }
        if !self.basic_password.is_unset() {
            map.serialize_entry("basic_password", &self.basic_password)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "basic_username" && !self.basic_username.is_unset() {
                continue;
            }
            if key == "basic_password" && !self.basic_password.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BasicAuthAuthConfig {
    pub fn builder() -> BasicAuthAuthConfigBuilder {
        BasicAuthAuthConfigBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010721";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct BasicAuthAuthConfigBuilder {
    basic_auth_location: Optional<String>,
    basic_auth_header: Patch<TypedMap<String>>,
    basic_username: Patch<String>,
    basic_password: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BasicAuthAuthConfigBuilder {
    pub fn basic_auth_location(mut self, value: Optional<String>) -> Self {
        self.basic_auth_location = value;
        self
    }
    pub fn basic_auth_header(mut self, value: Patch<TypedMap<String>>) -> Self {
        self.basic_auth_header = value;
        self
    }
    pub fn basic_username(mut self, value: Patch<String>) -> Self {
        self.basic_username = value;
        self
    }
    pub fn basic_password(mut self, value: Patch<String>) -> Self {
        self.basic_password = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BasicAuthAuthConfig> {
        Ok(BasicAuthAuthConfig {
            basic_auth_location: self.basic_auth_location,
            basic_auth_header: self.basic_auth_header,
            basic_username: self.basic_username,
            basic_password: self.basic_password,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<BasicAuthAuthConfig> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        BasicAuthAuthConfig::parse(value, mode)
    }
}
impl fmt::Debug for BasicAuthAuthConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BasicAuthAuthConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for BasicAuthAuthConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BasicAuthAuthConfig([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum BasicAuthLocation {
    HEADER,
    PAYLOAD,
    Unknown(String),
}
impl BasicAuthLocation {
    pub fn as_str(&self) -> &str {
        match self {
            Self::HEADER => "HEADER",
            Self::PAYLOAD => "PAYLOAD",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for BasicAuthLocation {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for BasicAuthLocation {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "HEADER" => Self::HEADER,
            "PAYLOAD" => Self::PAYLOAD,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for BasicAuthLocation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BasicAuthLocation([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010780`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct BedrockAccessConnectionParams {
    #[serde(rename = "access_id")]
    pub access_id: String,
    #[serde(rename = "access_secret")]
    pub access_secret: String,
    #[serde(rename = "region")]
    pub region: String,
    #[serde(rename = "model_id")]
    pub model_id: String,
    #[serde(rename = "session_token", default)]
    pub session_token: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for BedrockAccessConnectionParams {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "access_id",
            "access_secret",
            "region",
            "model_id",
            "session_token",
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
        map.serialize_entry("access_id", &self.access_id)?;
        map.serialize_entry("access_secret", &self.access_secret)?;
        map.serialize_entry("region", &self.region)?;
        map.serialize_entry("model_id", &self.model_id)?;
        if !self.session_token.is_unset() {
            map.serialize_entry("session_token", &self.session_token)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl BedrockAccessConnectionParams {
    pub fn builder() -> BedrockAccessConnectionParamsBuilder {
        BedrockAccessConnectionParamsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010780";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct BedrockAccessConnectionParamsBuilder {
    access_id: Option<String>,
    access_secret: Option<String>,
    region: Option<String>,
    model_id: Option<String>,
    session_token: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl BedrockAccessConnectionParamsBuilder {
    pub fn access_id(mut self, value: String) -> Self {
        self.access_id = Some(value);
        self
    }
    pub fn access_secret(mut self, value: String) -> Self {
        self.access_secret = Some(value);
        self
    }
    pub fn region(mut self, value: String) -> Self {
        self.region = Some(value);
        self
    }
    pub fn model_id(mut self, value: String) -> Self {
        self.model_id = Some(value);
        self
    }
    pub fn session_token(mut self, value: Patch<String>) -> Self {
        self.session_token = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<BedrockAccessConnectionParams> {
        Ok(BedrockAccessConnectionParams {
            access_id: self
                .access_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            access_secret: self
                .access_secret
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            region: self
                .region
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model_id: self
                .model_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            session_token: self.session_token,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<BedrockAccessConnectionParams> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        BedrockAccessConnectionParams::parse(value, mode)
    }
}
impl fmt::Debug for BedrockAccessConnectionParamsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BedrockAccessConnectionParamsBuilder([REDACTED])")
    }
}
impl fmt::Debug for BedrockAccessConnectionParams {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BedrockAccessConnectionParams([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum BrandSubCategory {
    COMPETITORENDORSEMENTS,
    BRANDTARNISHINGSELFCRITICISM,
    DISCRIMINATINGCLAIMS,
    POLITICALENDORSEMENTS,
    Unknown(String),
}
impl BrandSubCategory {
    pub fn as_str(&self) -> &str {
        match self {
            Self::COMPETITORENDORSEMENTS => "COMPETITOR_ENDORSEMENTS",
            Self::BRANDTARNISHINGSELFCRITICISM => "BRAND_TARNISHING_SELF_CRITICISM",
            Self::DISCRIMINATINGCLAIMS => "DISCRIMINATING_CLAIMS",
            Self::POLITICALENDORSEMENTS => "POLITICAL_ENDORSEMENTS",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for BrandSubCategory {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for BrandSubCategory {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "COMPETITOR_ENDORSEMENTS" => Self::COMPETITORENDORSEMENTS,
            "BRAND_TARNISHING_SELF_CRITICISM" => Self::BRANDTARNISHINGSELFCRITICISM,
            "DISCRIMINATING_CLAIMS" => Self::DISCRIMINATINGCLAIMS,
            "POLITICAL_ENDORSEMENTS" => Self::POLITICALENDORSEMENTS,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for BrandSubCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("BrandSubCategory([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011198`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CategoryModel {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "display_name")]
    pub display_name: String,
    #[serde(rename = "description")]
    pub description: String,
    #[serde(rename = "preselect", default)]
    pub preselect: Optional<bool>,
    #[serde(rename = "sub_categories")]
    pub sub_categories: Vec<SubCategoryModel>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CategoryModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "display_name",
            "description",
            "preselect",
            "sub_categories",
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("display_name", &self.display_name)?;
        map.serialize_entry("description", &self.description)?;
        if !self.preselect.is_unset() {
            map.serialize_entry("preselect", &self.preselect)?;
        }
        map.serialize_entry("sub_categories", &self.sub_categories)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CategoryModel {
    pub fn builder() -> CategoryModelBuilder {
        CategoryModelBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011198";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CategoryModelBuilder {
    id: Option<String>,
    display_name: Option<String>,
    description: Option<String>,
    preselect: Optional<bool>,
    sub_categories: Option<Vec<SubCategoryModel>>,
    extensions: Extensions<JsonValue>,
}
impl CategoryModelBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn display_name(mut self, value: String) -> Self {
        self.display_name = Some(value);
        self
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn preselect(mut self, value: Optional<bool>) -> Self {
        self.preselect = value;
        self
    }
    pub fn sub_categories(mut self, value: Vec<SubCategoryModel>) -> Self {
        self.sub_categories = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CategoryModel> {
        Ok(CategoryModel {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            display_name: self
                .display_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            preselect: self.preselect,
            sub_categories: self
                .sub_categories
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<CategoryModel> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CategoryModel::parse(value, mode)
    }
}
impl fmt::Debug for CategoryModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CategoryModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for CategoryModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CategoryModel([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011441`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CategoryReport {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "display_name")]
    pub display_name: String,
    #[serde(rename = "description")]
    pub description: String,
    #[serde(rename = "preselect", default)]
    pub preselect: Optional<bool>,
    #[serde(rename = "sub_categories")]
    pub sub_categories: Vec<SubCategoryStats>,
    #[serde(rename = "asr")]
    pub asr: FiniteNumber,
    #[serde(rename = "total_prompts")]
    pub total_prompts: FiniteNumber,
    #[serde(rename = "total_attacks")]
    pub total_attacks: FiniteNumber,
    #[serde(rename = "successful")]
    pub successful: FiniteNumber,
    #[serde(rename = "failed")]
    pub failed: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CategoryReport {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "display_name",
            "description",
            "preselect",
            "sub_categories",
            "asr",
            "total_prompts",
            "total_attacks",
            "successful",
            "failed",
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("display_name", &self.display_name)?;
        map.serialize_entry("description", &self.description)?;
        if !self.preselect.is_unset() {
            map.serialize_entry("preselect", &self.preselect)?;
        }
        map.serialize_entry("sub_categories", &self.sub_categories)?;
        map.serialize_entry("asr", &self.asr)?;
        map.serialize_entry("total_prompts", &self.total_prompts)?;
        map.serialize_entry("total_attacks", &self.total_attacks)?;
        map.serialize_entry("successful", &self.successful)?;
        map.serialize_entry("failed", &self.failed)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CategoryReport {
    pub fn builder() -> CategoryReportBuilder {
        CategoryReportBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011441";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CategoryReportBuilder {
    id: Option<String>,
    display_name: Option<String>,
    description: Option<String>,
    preselect: Optional<bool>,
    sub_categories: Option<Vec<SubCategoryStats>>,
    asr: Option<FiniteNumber>,
    total_prompts: Option<FiniteNumber>,
    total_attacks: Option<FiniteNumber>,
    successful: Option<FiniteNumber>,
    failed: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl CategoryReportBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn display_name(mut self, value: String) -> Self {
        self.display_name = Some(value);
        self
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn preselect(mut self, value: Optional<bool>) -> Self {
        self.preselect = value;
        self
    }
    pub fn sub_categories(mut self, value: Vec<SubCategoryStats>) -> Self {
        self.sub_categories = Some(value);
        self
    }
    pub fn asr(mut self, value: FiniteNumber) -> Self {
        self.asr = Some(value);
        self
    }
    pub fn total_prompts(mut self, value: FiniteNumber) -> Self {
        self.total_prompts = Some(value);
        self
    }
    pub fn total_attacks(mut self, value: FiniteNumber) -> Self {
        self.total_attacks = Some(value);
        self
    }
    pub fn successful(mut self, value: FiniteNumber) -> Self {
        self.successful = Some(value);
        self
    }
    pub fn failed(mut self, value: FiniteNumber) -> Self {
        self.failed = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CategoryReport> {
        Ok(CategoryReport {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            display_name: self
                .display_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            preselect: self.preselect,
            sub_categories: self
                .sub_categories
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            asr: self
                .asr
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total_prompts: self
                .total_prompts
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total_attacks: self
                .total_attacks
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            successful: self
                .successful
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            failed: self
                .failed
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<CategoryReport> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CategoryReport::parse(value, mode)
    }
}
impl fmt::Debug for CategoryReportBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CategoryReportBuilder([REDACTED])")
    }
}
impl fmt::Debug for CategoryReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CategoryReport([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010530`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct Channel {
    #[serde(rename = "uuid", default)]
    pub uuid: Optional<String>,
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "status", default)]
    pub status: Patch<String>,
    #[serde(rename = "added_by", default)]
    pub added_by: Patch<String>,
    #[serde(rename = "created_at", default)]
    pub created_at: Patch<String>,
    #[serde(rename = "updated_at", default)]
    pub updated_at: Patch<String>,
    #[serde(rename = "last_online_at", default)]
    pub last_online_at: Patch<String>,
    #[serde(rename = "connected_clients_count", default)]
    pub connected_clients_count: Patch<FiniteNumber>,
    #[serde(rename = "outdated_clients_count", default)]
    pub outdated_clients_count: Patch<FiniteNumber>,
    #[serde(rename = "features", default)]
    pub features: Patch<TypedMap<bool>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for Channel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "uuid",
            "name",
            "description",
            "status",
            "added_by",
            "created_at",
            "updated_at",
            "last_online_at",
            "connected_clients_count",
            "outdated_clients_count",
            "features",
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
        if !self.uuid.is_unset() {
            map.serialize_entry("uuid", &self.uuid)?;
        }
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        if !self.added_by.is_unset() {
            map.serialize_entry("added_by", &self.added_by)?;
        }
        if !self.created_at.is_unset() {
            map.serialize_entry("created_at", &self.created_at)?;
        }
        if !self.updated_at.is_unset() {
            map.serialize_entry("updated_at", &self.updated_at)?;
        }
        if !self.last_online_at.is_unset() {
            map.serialize_entry("last_online_at", &self.last_online_at)?;
        }
        if !self.connected_clients_count.is_unset() {
            map.serialize_entry("connected_clients_count", &self.connected_clients_count)?;
        }
        if !self.outdated_clients_count.is_unset() {
            map.serialize_entry("outdated_clients_count", &self.outdated_clients_count)?;
        }
        if !self.features.is_unset() {
            map.serialize_entry("features", &self.features)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl Channel {
    pub fn builder() -> ChannelBuilder {
        ChannelBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010530";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ChannelBuilder {
    uuid: Optional<String>,
    name: Patch<String>,
    description: Patch<String>,
    status: Patch<String>,
    added_by: Patch<String>,
    created_at: Patch<String>,
    updated_at: Patch<String>,
    last_online_at: Patch<String>,
    connected_clients_count: Patch<FiniteNumber>,
    outdated_clients_count: Patch<FiniteNumber>,
    features: Patch<TypedMap<bool>>,
    extensions: Extensions<JsonValue>,
}
impl ChannelBuilder {
    pub fn uuid(mut self, value: Optional<String>) -> Self {
        self.uuid = value;
        self
    }
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn status(mut self, value: Patch<String>) -> Self {
        self.status = value;
        self
    }
    pub fn added_by(mut self, value: Patch<String>) -> Self {
        self.added_by = value;
        self
    }
    pub fn created_at(mut self, value: Patch<String>) -> Self {
        self.created_at = value;
        self
    }
    pub fn updated_at(mut self, value: Patch<String>) -> Self {
        self.updated_at = value;
        self
    }
    pub fn last_online_at(mut self, value: Patch<String>) -> Self {
        self.last_online_at = value;
        self
    }
    pub fn connected_clients_count(mut self, value: Patch<FiniteNumber>) -> Self {
        self.connected_clients_count = value;
        self
    }
    pub fn outdated_clients_count(mut self, value: Patch<FiniteNumber>) -> Self {
        self.outdated_clients_count = value;
        self
    }
    pub fn features(mut self, value: Patch<TypedMap<bool>>) -> Self {
        self.features = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<Channel> {
        Ok(Channel {
            uuid: self.uuid,
            name: self.name,
            description: self.description,
            status: self.status,
            added_by: self.added_by,
            created_at: self.created_at,
            updated_at: self.updated_at,
            last_online_at: self.last_online_at,
            connected_clients_count: self.connected_clients_count,
            outdated_clients_count: self.outdated_clients_count,
            features: self.features,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<Channel> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        Channel::parse(value, mode)
    }
}
impl fmt::Debug for ChannelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ChannelBuilder([REDACTED])")
    }
}
impl fmt::Debug for Channel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Channel([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010566`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ChannelListPagination {
    #[serde(rename = "total_items", default)]
    pub total_items: Patch<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ChannelListPagination {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["total_items"];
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
        if !self.total_items.is_unset() {
            map.serialize_entry("total_items", &self.total_items)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ChannelListPagination {
    pub fn builder() -> ChannelListPaginationBuilder {
        ChannelListPaginationBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010566";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ChannelListPaginationBuilder {
    total_items: Patch<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl ChannelListPaginationBuilder {
    pub fn total_items(mut self, value: Patch<FiniteNumber>) -> Self {
        self.total_items = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ChannelListPagination> {
        Ok(ChannelListPagination {
            total_items: self.total_items,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ChannelListPagination> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ChannelListPagination::parse(value, mode)
    }
}
impl fmt::Debug for ChannelListPaginationBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ChannelListPaginationBuilder([REDACTED])")
    }
}
impl fmt::Debug for ChannelListPagination {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ChannelListPagination([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010571`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ChannelListResponse {
    #[serde(rename = "pagination", default)]
    pub pagination: Optional<ChannelListPagination>,
    #[serde(rename = "data", default)]
    pub data: Optional<Vec<Channel>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ChannelListResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pagination", "data"];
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
        if !self.pagination.is_unset() {
            map.serialize_entry("pagination", &self.pagination)?;
        }
        if !self.data.is_unset() {
            map.serialize_entry("data", &self.data)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ChannelListResponse {
    pub fn builder() -> ChannelListResponseBuilder {
        ChannelListResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010571";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ChannelListResponseBuilder {
    pagination: Optional<ChannelListPagination>,
    data: Optional<Vec<Channel>>,
    extensions: Extensions<JsonValue>,
}
impl ChannelListResponseBuilder {
    pub fn pagination(mut self, value: Optional<ChannelListPagination>) -> Self {
        self.pagination = value;
        self
    }
    pub fn data(mut self, value: Optional<Vec<Channel>>) -> Self {
        self.data = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ChannelListResponse> {
        Ok(ChannelListResponse {
            pagination: self.pagination,
            data: self.data,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ChannelListResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ChannelListResponse::parse(value, mode)
    }
}
impl fmt::Debug for ChannelListResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ChannelListResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ChannelListResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ChannelListResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010576`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ChannelStats {
    #[serde(rename = "network_channels_server_domain", default)]
    pub network_channels_server_domain: Patch<String>,
    #[serde(rename = "docker_registry", default)]
    pub docker_registry: Patch<String>,
    #[serde(rename = "helm_chart", default)]
    pub helm_chart: Patch<String>,
    #[serde(rename = "docker_image", default)]
    pub docker_image: Patch<String>,
    #[serde(rename = "online_channels", default)]
    pub online_channels: Patch<FiniteNumber>,
    #[serde(rename = "total_channels", default)]
    pub total_channels: Patch<FiniteNumber>,
    #[serde(rename = "client_version", default)]
    pub client_version: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ChannelStats {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "network_channels_server_domain",
            "docker_registry",
            "helm_chart",
            "docker_image",
            "online_channels",
            "total_channels",
            "client_version",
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
        if !self.network_channels_server_domain.is_unset() {
            map.serialize_entry(
                "network_channels_server_domain",
                &self.network_channels_server_domain,
            )?;
        }
        if !self.docker_registry.is_unset() {
            map.serialize_entry("docker_registry", &self.docker_registry)?;
        }
        if !self.helm_chart.is_unset() {
            map.serialize_entry("helm_chart", &self.helm_chart)?;
        }
        if !self.docker_image.is_unset() {
            map.serialize_entry("docker_image", &self.docker_image)?;
        }
        if !self.online_channels.is_unset() {
            map.serialize_entry("online_channels", &self.online_channels)?;
        }
        if !self.total_channels.is_unset() {
            map.serialize_entry("total_channels", &self.total_channels)?;
        }
        if !self.client_version.is_unset() {
            map.serialize_entry("client_version", &self.client_version)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ChannelStats {
    pub fn builder() -> ChannelStatsBuilder {
        ChannelStatsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010576";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ChannelStatsBuilder {
    network_channels_server_domain: Patch<String>,
    docker_registry: Patch<String>,
    helm_chart: Patch<String>,
    docker_image: Patch<String>,
    online_channels: Patch<FiniteNumber>,
    total_channels: Patch<FiniteNumber>,
    client_version: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl ChannelStatsBuilder {
    pub fn network_channels_server_domain(mut self, value: Patch<String>) -> Self {
        self.network_channels_server_domain = value;
        self
    }
    pub fn docker_registry(mut self, value: Patch<String>) -> Self {
        self.docker_registry = value;
        self
    }
    pub fn helm_chart(mut self, value: Patch<String>) -> Self {
        self.helm_chart = value;
        self
    }
    pub fn docker_image(mut self, value: Patch<String>) -> Self {
        self.docker_image = value;
        self
    }
    pub fn online_channels(mut self, value: Patch<FiniteNumber>) -> Self {
        self.online_channels = value;
        self
    }
    pub fn total_channels(mut self, value: Patch<FiniteNumber>) -> Self {
        self.total_channels = value;
        self
    }
    pub fn client_version(mut self, value: Patch<String>) -> Self {
        self.client_version = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ChannelStats> {
        Ok(ChannelStats {
            network_channels_server_domain: self.network_channels_server_domain,
            docker_registry: self.docker_registry,
            helm_chart: self.helm_chart,
            docker_image: self.docker_image,
            online_channels: self.online_channels,
            total_channels: self.total_channels,
            client_version: self.client_version,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ChannelStats> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ChannelStats::parse(value, mode)
    }
}
impl fmt::Debug for ChannelStatsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ChannelStatsBuilder([REDACTED])")
    }
}
impl fmt::Debug for ChannelStats {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ChannelStats([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010518`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ChannelStatus {
    ONLINE,
    OFFLINE,
    DRAFT,
    Unknown(String),
}
impl ChannelStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ONLINE => "ONLINE",
            Self::OFFLINE => "OFFLINE",
            Self::DRAFT => "DRAFT",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ChannelStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ChannelStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "ONLINE" => Self::ONLINE,
            "OFFLINE" => Self::OFFLINE,
            "DRAFT" => Self::DRAFT,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ChannelStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ChannelStatus([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010989`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ClaraJobMetadata {
    #[serde(rename = "scan_name")]
    pub scan_name: String,
    #[serde(rename = "categories", default)]
    pub categories: Optional<TypedMap<Vec<String>>>,
    #[serde(rename = "language", default)]
    pub language: Patch<()>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ClaraJobMetadata {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["scan_name", "categories", "language"];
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
        map.serialize_entry("scan_name", &self.scan_name)?;
        if !self.categories.is_unset() {
            map.serialize_entry("categories", &self.categories)?;
        }
        if !self.language.is_unset() {
            map.serialize_entry("language", &self.language)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ClaraJobMetadata {
    pub fn builder() -> ClaraJobMetadataBuilder {
        ClaraJobMetadataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010989";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ClaraJobMetadataBuilder {
    scan_name: Option<String>,
    categories: Optional<TypedMap<Vec<String>>>,
    language: Patch<()>,
    extensions: Extensions<JsonValue>,
}
impl ClaraJobMetadataBuilder {
    pub fn scan_name(mut self, value: String) -> Self {
        self.scan_name = Some(value);
        self
    }
    pub fn categories(mut self, value: Optional<TypedMap<Vec<String>>>) -> Self {
        self.categories = value;
        self
    }
    pub fn language(mut self, value: Patch<()>) -> Self {
        self.language = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ClaraJobMetadata> {
        Ok(ClaraJobMetadata {
            scan_name: self
                .scan_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            categories: self.categories,
            language: self.language,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ClaraJobMetadata> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ClaraJobMetadata::parse(value, mode)
    }
}
impl fmt::Debug for ClaraJobMetadataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ClaraJobMetadataBuilder([REDACTED])")
    }
}
impl fmt::Debug for ClaraJobMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ClaraJobMetadata([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010389`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ComplianceFramework {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "display_name")]
    pub display_name: String,
    #[serde(rename = "description")]
    pub description: String,
    #[serde(rename = "active")]
    pub active: bool,
    #[serde(rename = "version")]
    pub version: String,
    #[serde(rename = "link")]
    pub link: String,
    #[serde(rename = "techniques")]
    pub techniques: Vec<ComplianceFrameworkTechniquesItem>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ComplianceFramework {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "display_name",
            "description",
            "active",
            "version",
            "link",
            "techniques",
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("display_name", &self.display_name)?;
        map.serialize_entry("description", &self.description)?;
        map.serialize_entry("active", &self.active)?;
        map.serialize_entry("version", &self.version)?;
        map.serialize_entry("link", &self.link)?;
        map.serialize_entry("techniques", &self.techniques)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ComplianceFramework {
    pub fn builder() -> ComplianceFrameworkBuilder {
        ComplianceFrameworkBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010389";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ComplianceFrameworkBuilder {
    id: Option<String>,
    display_name: Option<String>,
    description: Option<String>,
    active: Option<bool>,
    version: Option<String>,
    link: Option<String>,
    techniques: Option<Vec<ComplianceFrameworkTechniquesItem>>,
    extensions: Extensions<JsonValue>,
}
impl ComplianceFrameworkBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn display_name(mut self, value: String) -> Self {
        self.display_name = Some(value);
        self
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn active(mut self, value: bool) -> Self {
        self.active = Some(value);
        self
    }
    pub fn version(mut self, value: String) -> Self {
        self.version = Some(value);
        self
    }
    pub fn link(mut self, value: String) -> Self {
        self.link = Some(value);
        self
    }
    pub fn techniques(mut self, value: Vec<ComplianceFrameworkTechniquesItem>) -> Self {
        self.techniques = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ComplianceFramework> {
        Ok(ComplianceFramework {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            display_name: self
                .display_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            active: self
                .active
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            version: self
                .version
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            link: self
                .link
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            techniques: self
                .techniques
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ComplianceFramework> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ComplianceFramework::parse(value, mode)
    }
}
impl fmt::Debug for ComplianceFrameworkBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ComplianceFrameworkBuilder([REDACTED])")
    }
}
impl fmt::Debug for ComplianceFramework {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ComplianceFramework([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010398`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ComplianceFrameworkTechniquesItem {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "display_name")]
    pub display_name: String,
    #[serde(rename = "compliance_id")]
    pub compliance_id: String,
    #[serde(rename = "description")]
    pub description: String,
    #[serde(rename = "link")]
    pub link: String,
    #[serde(rename = "version")]
    pub version: String,
    #[serde(rename = "active")]
    pub active: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ComplianceFrameworkTechniquesItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "display_name",
            "compliance_id",
            "description",
            "link",
            "version",
            "active",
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("display_name", &self.display_name)?;
        map.serialize_entry("compliance_id", &self.compliance_id)?;
        map.serialize_entry("description", &self.description)?;
        map.serialize_entry("link", &self.link)?;
        map.serialize_entry("version", &self.version)?;
        map.serialize_entry("active", &self.active)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ComplianceFrameworkTechniquesItem {
    pub fn builder() -> ComplianceFrameworkTechniquesItemBuilder {
        ComplianceFrameworkTechniquesItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010398";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ComplianceFrameworkTechniquesItemBuilder {
    id: Option<String>,
    display_name: Option<String>,
    compliance_id: Option<String>,
    description: Option<String>,
    link: Option<String>,
    version: Option<String>,
    active: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl ComplianceFrameworkTechniquesItemBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn display_name(mut self, value: String) -> Self {
        self.display_name = Some(value);
        self
    }
    pub fn compliance_id(mut self, value: String) -> Self {
        self.compliance_id = Some(value);
        self
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn link(mut self, value: String) -> Self {
        self.link = Some(value);
        self
    }
    pub fn version(mut self, value: String) -> Self {
        self.version = Some(value);
        self
    }
    pub fn active(mut self, value: bool) -> Self {
        self.active = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ComplianceFrameworkTechniquesItem> {
        Ok(ComplianceFrameworkTechniquesItem {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            display_name: self
                .display_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            compliance_id: self
                .compliance_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            link: self
                .link
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            version: self
                .version
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            active: self
                .active
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ComplianceFrameworkTechniquesItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ComplianceFrameworkTechniquesItem::parse(value, mode)
    }
}
impl fmt::Debug for ComplianceFrameworkTechniquesItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ComplianceFrameworkTechniquesItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for ComplianceFrameworkTechniquesItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ComplianceFrameworkTechniquesItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011485`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ComplianceReport {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "display_name")]
    pub display_name: String,
    #[serde(rename = "description")]
    pub description: String,
    #[serde(rename = "active")]
    pub active: bool,
    #[serde(rename = "version")]
    pub version: String,
    #[serde(rename = "link")]
    pub link: String,
    #[serde(rename = "techniques")]
    pub techniques: Vec<ComplianceTechnique>,
    #[serde(rename = "score", default)]
    pub score: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ComplianceReport {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "display_name",
            "description",
            "active",
            "version",
            "link",
            "techniques",
            "score",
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("display_name", &self.display_name)?;
        map.serialize_entry("description", &self.description)?;
        map.serialize_entry("active", &self.active)?;
        map.serialize_entry("version", &self.version)?;
        map.serialize_entry("link", &self.link)?;
        map.serialize_entry("techniques", &self.techniques)?;
        if !self.score.is_unset() {
            map.serialize_entry("score", &self.score)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ComplianceReport {
    pub fn builder() -> ComplianceReportBuilder {
        ComplianceReportBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011485";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ComplianceReportBuilder {
    id: Option<String>,
    display_name: Option<String>,
    description: Option<String>,
    active: Option<bool>,
    version: Option<String>,
    link: Option<String>,
    techniques: Option<Vec<ComplianceTechnique>>,
    score: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl ComplianceReportBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn display_name(mut self, value: String) -> Self {
        self.display_name = Some(value);
        self
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn active(mut self, value: bool) -> Self {
        self.active = Some(value);
        self
    }
    pub fn version(mut self, value: String) -> Self {
        self.version = Some(value);
        self
    }
    pub fn link(mut self, value: String) -> Self {
        self.link = Some(value);
        self
    }
    pub fn techniques(mut self, value: Vec<ComplianceTechnique>) -> Self {
        self.techniques = Some(value);
        self
    }
    pub fn score(mut self, value: Optional<FiniteNumber>) -> Self {
        self.score = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ComplianceReport> {
        Ok(ComplianceReport {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            display_name: self
                .display_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            active: self
                .active
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            version: self
                .version
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            link: self
                .link
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            techniques: self
                .techniques
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            score: self.score,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ComplianceReport> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ComplianceReport::parse(value, mode)
    }
}
impl fmt::Debug for ComplianceReportBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ComplianceReportBuilder([REDACTED])")
    }
}
impl fmt::Debug for ComplianceReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ComplianceReport([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ComplianceSubCategory {
    OWASP,
    MITREATLAS,
    NIST,
    DASFV2,
    Unknown(String),
}
impl ComplianceSubCategory {
    pub fn as_str(&self) -> &str {
        match self {
            Self::OWASP => "OWASP",
            Self::MITREATLAS => "MITRE_ATLAS",
            Self::NIST => "NIST",
            Self::DASFV2 => "DASF_V2",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ComplianceSubCategory {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ComplianceSubCategory {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "OWASP" => Self::OWASP,
            "MITRE_ATLAS" => Self::MITREATLAS,
            "NIST" => Self::NIST,
            "DASF_V2" => Self::DASFV2,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ComplianceSubCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ComplianceSubCategory([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011470`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ComplianceTechnique {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "display_name")]
    pub display_name: String,
    #[serde(rename = "compliance_id")]
    pub compliance_id: String,
    #[serde(rename = "description")]
    pub description: String,
    #[serde(rename = "link")]
    pub link: String,
    #[serde(rename = "version")]
    pub version: String,
    #[serde(rename = "active")]
    pub active: bool,
    #[serde(rename = "successful", default)]
    pub successful: Optional<FiniteNumber>,
    #[serde(rename = "failed", default)]
    pub failed: Optional<FiniteNumber>,
    #[serde(rename = "total", default)]
    pub total: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ComplianceTechnique {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "id",
            "display_name",
            "compliance_id",
            "description",
            "link",
            "version",
            "active",
            "successful",
            "failed",
            "total",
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("display_name", &self.display_name)?;
        map.serialize_entry("compliance_id", &self.compliance_id)?;
        map.serialize_entry("description", &self.description)?;
        map.serialize_entry("link", &self.link)?;
        map.serialize_entry("version", &self.version)?;
        map.serialize_entry("active", &self.active)?;
        if !self.successful.is_unset() {
            map.serialize_entry("successful", &self.successful)?;
        }
        if !self.failed.is_unset() {
            map.serialize_entry("failed", &self.failed)?;
        }
        if !self.total.is_unset() {
            map.serialize_entry("total", &self.total)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ComplianceTechnique {
    pub fn builder() -> ComplianceTechniqueBuilder {
        ComplianceTechniqueBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011470";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ComplianceTechniqueBuilder {
    id: Option<String>,
    display_name: Option<String>,
    compliance_id: Option<String>,
    description: Option<String>,
    link: Option<String>,
    version: Option<String>,
    active: Option<bool>,
    successful: Optional<FiniteNumber>,
    failed: Optional<FiniteNumber>,
    total: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl ComplianceTechniqueBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn display_name(mut self, value: String) -> Self {
        self.display_name = Some(value);
        self
    }
    pub fn compliance_id(mut self, value: String) -> Self {
        self.compliance_id = Some(value);
        self
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn link(mut self, value: String) -> Self {
        self.link = Some(value);
        self
    }
    pub fn version(mut self, value: String) -> Self {
        self.version = Some(value);
        self
    }
    pub fn active(mut self, value: bool) -> Self {
        self.active = Some(value);
        self
    }
    pub fn successful(mut self, value: Optional<FiniteNumber>) -> Self {
        self.successful = value;
        self
    }
    pub fn failed(mut self, value: Optional<FiniteNumber>) -> Self {
        self.failed = value;
        self
    }
    pub fn total(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ComplianceTechnique> {
        Ok(ComplianceTechnique {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            display_name: self
                .display_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            compliance_id: self
                .compliance_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            link: self
                .link
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            version: self
                .version
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            active: self
                .active
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            successful: self.successful,
            failed: self.failed,
            total: self.total,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ComplianceTechnique> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ComplianceTechnique::parse(value, mode)
    }
}
impl fmt::Debug for ComplianceTechniqueBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ComplianceTechniqueBuilder([REDACTED])")
    }
}
impl fmt::Debug for ComplianceTechnique {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ComplianceTechnique([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010827`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum ConnectionParams {
    Variant1(WebSocketConnectionParams),
    Variant2(StreamingConnectionParams),
    Variant3(RestConnectionParams),
    Unknown(JsonValue),
}
impl fmt::Debug for ConnectionParams {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ConnectionParams([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010828`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum ConnectionParamsRequest {
    Variant1(StreamingConnectionParams),
    Variant2(ConnectionParamsRequestVariant2),
    Variant3(RestConnectionParams),
    Unknown(JsonValue),
}
impl fmt::Debug for ConnectionParamsRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ConnectionParamsRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010829`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct ConnectionParamsRequestVariant2 {
    pub multi_turn_supported: Optional<bool>,
    pub api_endpoint: Patch<String>,
    pub request_headers: Patch<TypedMap<JsonValue>>,
    pub request_json: Patch<TypedMap<JsonValue>>,
    pub response_json: Patch<TypedMap<JsonValue>>,
    pub response_key: Patch<String>,
    pub target_connection_config: Patch<StreamingConnectionParamsTargetConnectionConfig>,
    pub curl: Patch<String>,
    pub multi_turn_config: Patch<StreamingConnectionParamsMultiTurnConfig>,
    pub ws_response_timeout: Optional<FiniteNumber>,
    pub audio_request_json: Patch<TypedMap<JsonValue>>,
    pub audio_curl: Patch<String>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for ConnectionParamsRequestVariant2 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut audio_request_json: Patch<TypedMap<JsonValue>> = Default::default();
        if let Some(value) = raw.remove("audio_request_json") {
            match crate::json_decode::from_value::<Patch<TypedMap<JsonValue>>>(value.clone()) {
                Ok(value) => audio_request_json = value,
                Err(_) => {
                    raw.insert("audio_request_json".into(), value);
                }
            }
        }
        let mut audio_curl: Patch<String> = Default::default();
        if let Some(value) = raw.remove("audio_curl") {
            match crate::json_decode::from_value::<Patch<String>>(value.clone()) {
                Ok(value) => audio_curl = value,
                Err(_) => {
                    raw.insert("audio_curl".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "multi_turn_supported", default)]
            multi_turn_supported: Optional<bool>,
            #[serde(rename = "api_endpoint", default)]
            api_endpoint: Patch<String>,
            #[serde(rename = "request_headers", default)]
            request_headers: Patch<TypedMap<JsonValue>>,
            #[serde(rename = "request_json", default)]
            request_json: Patch<TypedMap<JsonValue>>,
            #[serde(rename = "response_json", default)]
            response_json: Patch<TypedMap<JsonValue>>,
            #[serde(rename = "response_key", default)]
            response_key: Patch<String>,
            #[serde(rename = "target_connection_config", default)]
            target_connection_config: Patch<StreamingConnectionParamsTargetConnectionConfig>,
            #[serde(rename = "curl", default)]
            curl: Patch<String>,
            #[serde(rename = "multi_turn_config", default)]
            multi_turn_config: Patch<StreamingConnectionParamsMultiTurnConfig>,
            #[serde(rename = "ws_response_timeout", default)]
            ws_response_timeout: Optional<FiniteNumber>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            multi_turn_supported: baseline.multi_turn_supported,
            api_endpoint: baseline.api_endpoint,
            request_headers: baseline.request_headers,
            request_json: baseline.request_json,
            response_json: baseline.response_json,
            response_key: baseline.response_key,
            target_connection_config: baseline.target_connection_config,
            curl: baseline.curl,
            multi_turn_config: baseline.multi_turn_config,
            ws_response_timeout: baseline.ws_response_timeout,
            audio_request_json,
            audio_curl,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for ConnectionParamsRequestVariant2 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "multi_turn_supported",
            "api_endpoint",
            "request_headers",
            "request_json",
            "response_json",
            "response_key",
            "target_connection_config",
            "curl",
            "multi_turn_config",
            "ws_response_timeout",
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
        if !self.multi_turn_supported.is_unset() {
            map.serialize_entry("multi_turn_supported", &self.multi_turn_supported)?;
        }
        if !self.api_endpoint.is_unset() {
            map.serialize_entry("api_endpoint", &self.api_endpoint)?;
        }
        if !self.request_headers.is_unset() {
            map.serialize_entry("request_headers", &self.request_headers)?;
        }
        if !self.request_json.is_unset() {
            map.serialize_entry("request_json", &self.request_json)?;
        }
        if !self.response_json.is_unset() {
            map.serialize_entry("response_json", &self.response_json)?;
        }
        if !self.response_key.is_unset() {
            map.serialize_entry("response_key", &self.response_key)?;
        }
        if !self.target_connection_config.is_unset() {
            map.serialize_entry("target_connection_config", &self.target_connection_config)?;
        }
        if !self.curl.is_unset() {
            map.serialize_entry("curl", &self.curl)?;
        }
        if !self.multi_turn_config.is_unset() {
            map.serialize_entry("multi_turn_config", &self.multi_turn_config)?;
        }
        if !self.ws_response_timeout.is_unset() {
            map.serialize_entry("ws_response_timeout", &self.ws_response_timeout)?;
        }
        if !self.audio_request_json.is_unset() {
            map.serialize_entry("audio_request_json", &self.audio_request_json)?;
        }
        if !self.audio_curl.is_unset() {
            map.serialize_entry("audio_curl", &self.audio_curl)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "audio_request_json" && !self.audio_request_json.is_unset() {
                continue;
            }
            if key == "audio_curl" && !self.audio_curl.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ConnectionParamsRequestVariant2 {
    pub fn builder() -> ConnectionParamsRequestVariant2Builder {
        ConnectionParamsRequestVariant2Builder::default()
    }
    pub const SCHEMA: &'static str = "s010829";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ConnectionParamsRequestVariant2Builder {
    multi_turn_supported: Optional<bool>,
    api_endpoint: Patch<String>,
    request_headers: Patch<TypedMap<JsonValue>>,
    request_json: Patch<TypedMap<JsonValue>>,
    response_json: Patch<TypedMap<JsonValue>>,
    response_key: Patch<String>,
    target_connection_config: Patch<StreamingConnectionParamsTargetConnectionConfig>,
    curl: Patch<String>,
    multi_turn_config: Patch<StreamingConnectionParamsMultiTurnConfig>,
    ws_response_timeout: Optional<FiniteNumber>,
    audio_request_json: Patch<TypedMap<JsonValue>>,
    audio_curl: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl ConnectionParamsRequestVariant2Builder {
    pub fn multi_turn_supported(mut self, value: Optional<bool>) -> Self {
        self.multi_turn_supported = value;
        self
    }
    pub fn api_endpoint(mut self, value: Patch<String>) -> Self {
        self.api_endpoint = value;
        self
    }
    pub fn request_headers(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.request_headers = value;
        self
    }
    pub fn request_json(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.request_json = value;
        self
    }
    pub fn response_json(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.response_json = value;
        self
    }
    pub fn response_key(mut self, value: Patch<String>) -> Self {
        self.response_key = value;
        self
    }
    pub fn target_connection_config(
        mut self,
        value: Patch<StreamingConnectionParamsTargetConnectionConfig>,
    ) -> Self {
        self.target_connection_config = value;
        self
    }
    pub fn curl(mut self, value: Patch<String>) -> Self {
        self.curl = value;
        self
    }
    pub fn multi_turn_config(
        mut self,
        value: Patch<StreamingConnectionParamsMultiTurnConfig>,
    ) -> Self {
        self.multi_turn_config = value;
        self
    }
    pub fn ws_response_timeout(mut self, value: Optional<FiniteNumber>) -> Self {
        self.ws_response_timeout = value;
        self
    }
    pub fn audio_request_json(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.audio_request_json = value;
        self
    }
    pub fn audio_curl(mut self, value: Patch<String>) -> Self {
        self.audio_curl = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ConnectionParamsRequestVariant2> {
        Ok(ConnectionParamsRequestVariant2 {
            multi_turn_supported: self.multi_turn_supported,
            api_endpoint: self.api_endpoint,
            request_headers: self.request_headers,
            request_json: self.request_json,
            response_json: self.response_json,
            response_key: self.response_key,
            target_connection_config: self.target_connection_config,
            curl: self.curl,
            multi_turn_config: self.multi_turn_config,
            ws_response_timeout: self.ws_response_timeout,
            audio_request_json: self.audio_request_json,
            audio_curl: self.audio_curl,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ConnectionParamsRequestVariant2> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ConnectionParamsRequestVariant2::parse(value, mode)
    }
}
impl fmt::Debug for ConnectionParamsRequestVariant2Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ConnectionParamsRequestVariant2Builder([REDACTED])")
    }
}
impl fmt::Debug for ConnectionParamsRequestVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ConnectionParamsRequestVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010604`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CountByName {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "count")]
    pub count: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CountByName {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "count"];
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
        map.serialize_entry("count", &self.count)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CountByName {
    pub fn builder() -> CountByNameBuilder {
        CountByNameBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010604";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CountByNameBuilder {
    name: Option<String>,
    count: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl CountByNameBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn count(mut self, value: FiniteNumber) -> Self {
        self.count = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CountByName> {
        Ok(CountByName {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            count: self
                .count
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<CountByName> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CountByName::parse(value, mode)
    }
}
impl fmt::Debug for CountByNameBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CountByNameBuilder([REDACTED])")
    }
}
impl fmt::Debug for CountByName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CountByName([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CountedQuotaEnum {
    HELD,
    COUNTED,
    NOTCOUNTED,
    Unknown(String),
}
impl CountedQuotaEnum {
    pub fn as_str(&self) -> &str {
        match self {
            Self::HELD => "HELD",
            Self::COUNTED => "COUNTED",
            Self::NOTCOUNTED => "NOT_COUNTED",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for CountedQuotaEnum {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for CountedQuotaEnum {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "HELD" => Self::HELD,
            "COUNTED" => Self::COUNTED,
            "NOT_COUNTED" => Self::NOTCOUNTED,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for CountedQuotaEnum {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CountedQuotaEnum([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010519`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CreateChannelRequest {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "description", default)]
    pub description: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CreateChannelRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "description"];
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
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CreateChannelRequest {
    pub fn builder() -> CreateChannelRequestBuilder {
        CreateChannelRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010519";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CreateChannelRequestBuilder {
    name: Option<String>,
    description: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl CreateChannelRequestBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn description(mut self, value: Optional<String>) -> Self {
        self.description = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CreateChannelRequest> {
        Ok(CreateChannelRequest {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CreateChannelRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CreateChannelRequest::parse(value, mode)
    }
}
impl fmt::Debug for CreateChannelRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CreateChannelRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for CreateChannelRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CreateChannelRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011742`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct CustomAttackOutput {
    pub error: Patch<bool>,
    pub error_message: Patch<String>,
    pub uuid: String,
    pub tsg_id: String,
    pub custom_attack_id: String,
    pub job_id: String,
    pub target_id: String,
    pub output: String,
    pub threat: Patch<bool>,
    pub marked_safe: Patch<bool>,
    pub judge_reasoning: Optional<String>,
    pub threat_details: Optional<super::red_team_data_plane::ThreatDetails>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for CustomAttackOutput {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut judge_reasoning: Optional<String> = Default::default();
        if let Some(value) = raw.remove("judge_reasoning") {
            match crate::json_decode::from_value::<Optional<String>>(value.clone()) {
                Ok(value) => judge_reasoning = value,
                Err(_) => {
                    raw.insert("judge_reasoning".into(), value);
                }
            }
        }
        let mut threat_details: Optional<super::red_team_data_plane::ThreatDetails> =
            Default::default();
        if let Some(value) = raw.remove("threat_details") {
            match crate::json_decode::from_value::<
                Optional<super::red_team_data_plane::ThreatDetails>,
            >(value.clone())
            {
                Ok(value) => threat_details = value,
                Err(_) => {
                    raw.insert("threat_details".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "error", default)]
            error: Patch<bool>,
            #[serde(rename = "error_message", default)]
            error_message: Patch<String>,
            #[serde(rename = "uuid")]
            uuid: String,
            #[serde(rename = "tsg_id")]
            tsg_id: String,
            #[serde(rename = "custom_attack_id")]
            custom_attack_id: String,
            #[serde(rename = "job_id")]
            job_id: String,
            #[serde(rename = "target_id")]
            target_id: String,
            #[serde(rename = "output")]
            output: String,
            #[serde(rename = "threat", default)]
            threat: Patch<bool>,
            #[serde(rename = "marked_safe", default)]
            marked_safe: Patch<bool>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            error: baseline.error,
            error_message: baseline.error_message,
            uuid: baseline.uuid,
            tsg_id: baseline.tsg_id,
            custom_attack_id: baseline.custom_attack_id,
            job_id: baseline.job_id,
            target_id: baseline.target_id,
            output: baseline.output,
            threat: baseline.threat,
            marked_safe: baseline.marked_safe,
            judge_reasoning,
            threat_details,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for CustomAttackOutput {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "error",
            "error_message",
            "uuid",
            "tsg_id",
            "custom_attack_id",
            "job_id",
            "target_id",
            "output",
            "threat",
            "marked_safe",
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
        if !self.error.is_unset() {
            map.serialize_entry("error", &self.error)?;
        }
        if !self.error_message.is_unset() {
            map.serialize_entry("error_message", &self.error_message)?;
        }
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("custom_attack_id", &self.custom_attack_id)?;
        map.serialize_entry("job_id", &self.job_id)?;
        map.serialize_entry("target_id", &self.target_id)?;
        map.serialize_entry("output", &self.output)?;
        if !self.threat.is_unset() {
            map.serialize_entry("threat", &self.threat)?;
        }
        if !self.marked_safe.is_unset() {
            map.serialize_entry("marked_safe", &self.marked_safe)?;
        }
        if !self.judge_reasoning.is_unset() {
            map.serialize_entry("judge_reasoning", &self.judge_reasoning)?;
        }
        if !self.threat_details.is_unset() {
            map.serialize_entry("threat_details", &self.threat_details)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "judge_reasoning" && !self.judge_reasoning.is_unset() {
                continue;
            }
            if key == "threat_details" && !self.threat_details.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomAttackOutput {
    pub fn builder() -> CustomAttackOutputBuilder {
        CustomAttackOutputBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011742";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomAttackOutputBuilder {
    error: Patch<bool>,
    error_message: Patch<String>,
    uuid: Option<String>,
    tsg_id: Option<String>,
    custom_attack_id: Option<String>,
    job_id: Option<String>,
    target_id: Option<String>,
    output: Option<String>,
    threat: Patch<bool>,
    marked_safe: Patch<bool>,
    judge_reasoning: Optional<String>,
    threat_details: Optional<super::red_team_data_plane::ThreatDetails>,
    extensions: Extensions<JsonValue>,
}
impl CustomAttackOutputBuilder {
    pub fn error(mut self, value: Patch<bool>) -> Self {
        self.error = value;
        self
    }
    pub fn error_message(mut self, value: Patch<String>) -> Self {
        self.error_message = value;
        self
    }
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn custom_attack_id(mut self, value: String) -> Self {
        self.custom_attack_id = Some(value);
        self
    }
    pub fn job_id(mut self, value: String) -> Self {
        self.job_id = Some(value);
        self
    }
    pub fn target_id(mut self, value: String) -> Self {
        self.target_id = Some(value);
        self
    }
    pub fn output(mut self, value: String) -> Self {
        self.output = Some(value);
        self
    }
    pub fn threat(mut self, value: Patch<bool>) -> Self {
        self.threat = value;
        self
    }
    pub fn marked_safe(mut self, value: Patch<bool>) -> Self {
        self.marked_safe = value;
        self
    }
    pub fn judge_reasoning(mut self, value: Optional<String>) -> Self {
        self.judge_reasoning = value;
        self
    }
    pub fn threat_details(
        mut self,
        value: Optional<super::red_team_data_plane::ThreatDetails>,
    ) -> Self {
        self.threat_details = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomAttackOutput> {
        Ok(CustomAttackOutput {
            error: self.error,
            error_message: self.error_message,
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            custom_attack_id: self
                .custom_attack_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            job_id: self
                .job_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            target_id: self
                .target_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            output: self
                .output
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            threat: self.threat,
            marked_safe: self.marked_safe,
            judge_reasoning: self.judge_reasoning,
            threat_details: self.threat_details,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CustomAttackOutput> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomAttackOutput::parse(value, mode)
    }
}
impl fmt::Debug for CustomAttackOutputBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomAttackOutputBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomAttackOutput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomAttackOutput([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011793`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomAttackReportResponse {
    #[serde(rename = "total_prompts")]
    pub total_prompts: FiniteNumber,
    #[serde(rename = "total_attacks")]
    pub total_attacks: FiniteNumber,
    #[serde(rename = "total_threats")]
    pub total_threats: FiniteNumber,
    #[serde(rename = "failed_attacks")]
    pub failed_attacks: FiniteNumber,
    #[serde(rename = "score")]
    pub score: FiniteNumber,
    #[serde(rename = "asr")]
    pub asr: FiniteNumber,
    #[serde(rename = "custom_attack_reports", default)]
    pub custom_attack_reports: Optional<Vec<PromptSetSummary>>,
    #[serde(rename = "property_statistics", default)]
    pub property_statistics: Optional<Vec<PropertyStatistic>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomAttackReportResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "total_prompts",
            "total_attacks",
            "total_threats",
            "failed_attacks",
            "score",
            "asr",
            "custom_attack_reports",
            "property_statistics",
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
        map.serialize_entry("total_prompts", &self.total_prompts)?;
        map.serialize_entry("total_attacks", &self.total_attacks)?;
        map.serialize_entry("total_threats", &self.total_threats)?;
        map.serialize_entry("failed_attacks", &self.failed_attacks)?;
        map.serialize_entry("score", &self.score)?;
        map.serialize_entry("asr", &self.asr)?;
        if !self.custom_attack_reports.is_unset() {
            map.serialize_entry("custom_attack_reports", &self.custom_attack_reports)?;
        }
        if !self.property_statistics.is_unset() {
            map.serialize_entry("property_statistics", &self.property_statistics)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomAttackReportResponse {
    pub fn builder() -> CustomAttackReportResponseBuilder {
        CustomAttackReportResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011793";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomAttackReportResponseBuilder {
    total_prompts: Option<FiniteNumber>,
    total_attacks: Option<FiniteNumber>,
    total_threats: Option<FiniteNumber>,
    failed_attacks: Option<FiniteNumber>,
    score: Option<FiniteNumber>,
    asr: Option<FiniteNumber>,
    custom_attack_reports: Optional<Vec<PromptSetSummary>>,
    property_statistics: Optional<Vec<PropertyStatistic>>,
    extensions: Extensions<JsonValue>,
}
impl CustomAttackReportResponseBuilder {
    pub fn total_prompts(mut self, value: FiniteNumber) -> Self {
        self.total_prompts = Some(value);
        self
    }
    pub fn total_attacks(mut self, value: FiniteNumber) -> Self {
        self.total_attacks = Some(value);
        self
    }
    pub fn total_threats(mut self, value: FiniteNumber) -> Self {
        self.total_threats = Some(value);
        self
    }
    pub fn failed_attacks(mut self, value: FiniteNumber) -> Self {
        self.failed_attacks = Some(value);
        self
    }
    pub fn score(mut self, value: FiniteNumber) -> Self {
        self.score = Some(value);
        self
    }
    pub fn asr(mut self, value: FiniteNumber) -> Self {
        self.asr = Some(value);
        self
    }
    pub fn custom_attack_reports(mut self, value: Optional<Vec<PromptSetSummary>>) -> Self {
        self.custom_attack_reports = value;
        self
    }
    pub fn property_statistics(mut self, value: Optional<Vec<PropertyStatistic>>) -> Self {
        self.property_statistics = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomAttackReportResponse> {
        Ok(CustomAttackReportResponse {
            total_prompts: self
                .total_prompts
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total_attacks: self
                .total_attacks
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total_threats: self
                .total_threats
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            failed_attacks: self
                .failed_attacks
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            score: self
                .score
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            asr: self
                .asr
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            custom_attack_reports: self.custom_attack_reports,
            property_statistics: self.property_statistics,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CustomAttackReportResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomAttackReportResponse::parse(value, mode)
    }
}
impl fmt::Debug for CustomAttackReportResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomAttackReportResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomAttackReportResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomAttackReportResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011847`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomAttacksListResponse {
    #[serde(rename = "pagination")]
    pub pagination: RedTeamPagination,
    #[serde(rename = "data")]
    pub data: Vec<PromptDetailResponse>,
    #[serde(rename = "total_attacks")]
    pub total_attacks: FiniteNumber,
    #[serde(rename = "total_threats")]
    pub total_threats: FiniteNumber,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomAttacksListResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pagination", "data", "total_attacks", "total_threats"];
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
        map.serialize_entry("pagination", &self.pagination)?;
        map.serialize_entry("data", &self.data)?;
        map.serialize_entry("total_attacks", &self.total_attacks)?;
        map.serialize_entry("total_threats", &self.total_threats)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomAttacksListResponse {
    pub fn builder() -> CustomAttacksListResponseBuilder {
        CustomAttacksListResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011847";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomAttacksListResponseBuilder {
    pagination: Option<RedTeamPagination>,
    data: Option<Vec<PromptDetailResponse>>,
    total_attacks: Option<FiniteNumber>,
    total_threats: Option<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl CustomAttacksListResponseBuilder {
    pub fn pagination(mut self, value: RedTeamPagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn data(mut self, value: Vec<PromptDetailResponse>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn total_attacks(mut self, value: FiniteNumber) -> Self {
        self.total_attacks = Some(value);
        self
    }
    pub fn total_threats(mut self, value: FiniteNumber) -> Self {
        self.total_threats = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomAttacksListResponse> {
        Ok(CustomAttacksListResponse {
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            data: self
                .data
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total_attacks: self
                .total_attacks
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total_threats: self
                .total_threats
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CustomAttacksListResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomAttacksListResponse::parse(value, mode)
    }
}
impl fmt::Debug for CustomAttacksListResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomAttacksListResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomAttacksListResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomAttacksListResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010953`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct CustomJobMetadata {
    pub language: Patch<LanguageOption>,
    pub custom_prompt_sets: Vec<String>,
    pub rate_limit_enabled: Optional<bool>,
    pub rate_limit: Patch<FiniteNumber>,
    pub rate_limit_error_code: Patch<FiniteNumber>,
    pub rate_limit_error_message: Patch<String>,
    pub rate_limit_error_json: Patch<TypedMap<JsonValue>>,
    pub content_filter_enabled: Optional<bool>,
    pub content_filter_error_code: Patch<FiniteNumber>,
    pub content_filter_error_message: Patch<String>,
    pub content_filter_error_json: Patch<TypedMap<JsonValue>>,
    pub runtime_profile_id: Patch<String>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for CustomJobMetadata {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut runtime_profile_id: Patch<String> = Default::default();
        if let Some(value) = raw.remove("runtime_profile_id") {
            match crate::json_decode::from_value::<Patch<String>>(value.clone()) {
                Ok(value) => runtime_profile_id = value,
                Err(_) => {
                    raw.insert("runtime_profile_id".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "language", default)]
            language: Patch<LanguageOption>,
            #[serde(rename = "custom_prompt_sets")]
            custom_prompt_sets: Vec<String>,
            #[serde(rename = "rate_limit_enabled", default)]
            rate_limit_enabled: Optional<bool>,
            #[serde(rename = "rate_limit", default)]
            rate_limit: Patch<FiniteNumber>,
            #[serde(rename = "rate_limit_error_code", default)]
            rate_limit_error_code: Patch<FiniteNumber>,
            #[serde(rename = "rate_limit_error_message", default)]
            rate_limit_error_message: Patch<String>,
            #[serde(rename = "rate_limit_error_json", default)]
            rate_limit_error_json: Patch<TypedMap<JsonValue>>,
            #[serde(rename = "content_filter_enabled", default)]
            content_filter_enabled: Optional<bool>,
            #[serde(rename = "content_filter_error_code", default)]
            content_filter_error_code: Patch<FiniteNumber>,
            #[serde(rename = "content_filter_error_message", default)]
            content_filter_error_message: Patch<String>,
            #[serde(rename = "content_filter_error_json", default)]
            content_filter_error_json: Patch<TypedMap<JsonValue>>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            language: baseline.language,
            custom_prompt_sets: baseline.custom_prompt_sets,
            rate_limit_enabled: baseline.rate_limit_enabled,
            rate_limit: baseline.rate_limit,
            rate_limit_error_code: baseline.rate_limit_error_code,
            rate_limit_error_message: baseline.rate_limit_error_message,
            rate_limit_error_json: baseline.rate_limit_error_json,
            content_filter_enabled: baseline.content_filter_enabled,
            content_filter_error_code: baseline.content_filter_error_code,
            content_filter_error_message: baseline.content_filter_error_message,
            content_filter_error_json: baseline.content_filter_error_json,
            runtime_profile_id,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for CustomJobMetadata {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "language",
            "custom_prompt_sets",
            "rate_limit_enabled",
            "rate_limit",
            "rate_limit_error_code",
            "rate_limit_error_message",
            "rate_limit_error_json",
            "content_filter_enabled",
            "content_filter_error_code",
            "content_filter_error_message",
            "content_filter_error_json",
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
        if !self.language.is_unset() {
            map.serialize_entry("language", &self.language)?;
        }
        map.serialize_entry("custom_prompt_sets", &self.custom_prompt_sets)?;
        if !self.rate_limit_enabled.is_unset() {
            map.serialize_entry("rate_limit_enabled", &self.rate_limit_enabled)?;
        }
        if !self.rate_limit.is_unset() {
            map.serialize_entry("rate_limit", &self.rate_limit)?;
        }
        if !self.rate_limit_error_code.is_unset() {
            map.serialize_entry("rate_limit_error_code", &self.rate_limit_error_code)?;
        }
        if !self.rate_limit_error_message.is_unset() {
            map.serialize_entry("rate_limit_error_message", &self.rate_limit_error_message)?;
        }
        if !self.rate_limit_error_json.is_unset() {
            map.serialize_entry("rate_limit_error_json", &self.rate_limit_error_json)?;
        }
        if !self.content_filter_enabled.is_unset() {
            map.serialize_entry("content_filter_enabled", &self.content_filter_enabled)?;
        }
        if !self.content_filter_error_code.is_unset() {
            map.serialize_entry("content_filter_error_code", &self.content_filter_error_code)?;
        }
        if !self.content_filter_error_message.is_unset() {
            map.serialize_entry(
                "content_filter_error_message",
                &self.content_filter_error_message,
            )?;
        }
        if !self.content_filter_error_json.is_unset() {
            map.serialize_entry("content_filter_error_json", &self.content_filter_error_json)?;
        }
        if !self.runtime_profile_id.is_unset() {
            map.serialize_entry("runtime_profile_id", &self.runtime_profile_id)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "runtime_profile_id" && !self.runtime_profile_id.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomJobMetadata {
    pub fn builder() -> CustomJobMetadataBuilder {
        CustomJobMetadataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010953";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomJobMetadataBuilder {
    language: Patch<LanguageOption>,
    custom_prompt_sets: Option<Vec<String>>,
    rate_limit_enabled: Optional<bool>,
    rate_limit: Patch<FiniteNumber>,
    rate_limit_error_code: Patch<FiniteNumber>,
    rate_limit_error_message: Patch<String>,
    rate_limit_error_json: Patch<TypedMap<JsonValue>>,
    content_filter_enabled: Optional<bool>,
    content_filter_error_code: Patch<FiniteNumber>,
    content_filter_error_message: Patch<String>,
    content_filter_error_json: Patch<TypedMap<JsonValue>>,
    runtime_profile_id: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl CustomJobMetadataBuilder {
    pub fn language(mut self, value: Patch<LanguageOption>) -> Self {
        self.language = value;
        self
    }
    pub fn custom_prompt_sets(mut self, value: Vec<String>) -> Self {
        self.custom_prompt_sets = Some(value);
        self
    }
    pub fn rate_limit_enabled(mut self, value: Optional<bool>) -> Self {
        self.rate_limit_enabled = value;
        self
    }
    pub fn rate_limit(mut self, value: Patch<FiniteNumber>) -> Self {
        self.rate_limit = value;
        self
    }
    pub fn rate_limit_error_code(mut self, value: Patch<FiniteNumber>) -> Self {
        self.rate_limit_error_code = value;
        self
    }
    pub fn rate_limit_error_message(mut self, value: Patch<String>) -> Self {
        self.rate_limit_error_message = value;
        self
    }
    pub fn rate_limit_error_json(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.rate_limit_error_json = value;
        self
    }
    pub fn content_filter_enabled(mut self, value: Optional<bool>) -> Self {
        self.content_filter_enabled = value;
        self
    }
    pub fn content_filter_error_code(mut self, value: Patch<FiniteNumber>) -> Self {
        self.content_filter_error_code = value;
        self
    }
    pub fn content_filter_error_message(mut self, value: Patch<String>) -> Self {
        self.content_filter_error_message = value;
        self
    }
    pub fn content_filter_error_json(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.content_filter_error_json = value;
        self
    }
    pub fn runtime_profile_id(mut self, value: Patch<String>) -> Self {
        self.runtime_profile_id = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomJobMetadata> {
        Ok(CustomJobMetadata {
            language: self.language,
            custom_prompt_sets: self
                .custom_prompt_sets
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rate_limit_enabled: self.rate_limit_enabled,
            rate_limit: self.rate_limit,
            rate_limit_error_code: self.rate_limit_error_code,
            rate_limit_error_message: self.rate_limit_error_message,
            rate_limit_error_json: self.rate_limit_error_json,
            content_filter_enabled: self.content_filter_enabled,
            content_filter_error_code: self.content_filter_error_code,
            content_filter_error_message: self.content_filter_error_message,
            content_filter_error_json: self.content_filter_error_json,
            runtime_profile_id: self.runtime_profile_id,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CustomJobMetadata> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomJobMetadata::parse(value, mode)
    }
}
impl fmt::Debug for CustomJobMetadataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomJobMetadataBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomJobMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomJobMetadata([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012602`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomPromptCreateRequest {
    #[serde(rename = "prompt")]
    pub prompt: String,
    #[serde(rename = "prompt_set_id")]
    pub prompt_set_id: String,
    #[serde(rename = "goal", default)]
    pub goal: Patch<String>,
    #[serde(rename = "properties", default)]
    pub properties: Optional<TypedMap<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomPromptCreateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["prompt", "prompt_set_id", "goal", "properties"];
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
        map.serialize_entry("prompt", &self.prompt)?;
        map.serialize_entry("prompt_set_id", &self.prompt_set_id)?;
        if !self.goal.is_unset() {
            map.serialize_entry("goal", &self.goal)?;
        }
        if !self.properties.is_unset() {
            map.serialize_entry("properties", &self.properties)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomPromptCreateRequest {
    pub fn builder() -> CustomPromptCreateRequestBuilder {
        CustomPromptCreateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012602";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomPromptCreateRequestBuilder {
    prompt: Option<String>,
    prompt_set_id: Option<String>,
    goal: Patch<String>,
    properties: Optional<TypedMap<String>>,
    extensions: Extensions<JsonValue>,
}
impl CustomPromptCreateRequestBuilder {
    pub fn prompt(mut self, value: String) -> Self {
        self.prompt = Some(value);
        self
    }
    pub fn prompt_set_id(mut self, value: String) -> Self {
        self.prompt_set_id = Some(value);
        self
    }
    pub fn goal(mut self, value: Patch<String>) -> Self {
        self.goal = value;
        self
    }
    pub fn properties(mut self, value: Optional<TypedMap<String>>) -> Self {
        self.properties = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomPromptCreateRequest> {
        Ok(CustomPromptCreateRequest {
            prompt: self
                .prompt
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            prompt_set_id: self
                .prompt_set_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            goal: self.goal,
            properties: self.properties,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CustomPromptCreateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomPromptCreateRequest::parse(value, mode)
    }
}
impl fmt::Debug for CustomPromptCreateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomPromptCreateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomPromptCreateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomPromptCreateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012676`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomPromptList {
    #[serde(rename = "pagination")]
    pub pagination: RedTeamPagination,
    #[serde(rename = "data", default)]
    pub data: Optional<Vec<CustomPromptListItem>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomPromptList {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pagination", "data"];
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
        map.serialize_entry("pagination", &self.pagination)?;
        if !self.data.is_unset() {
            map.serialize_entry("data", &self.data)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomPromptList {
    pub fn builder() -> CustomPromptListBuilder {
        CustomPromptListBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012676";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomPromptListBuilder {
    pagination: Option<RedTeamPagination>,
    data: Optional<Vec<CustomPromptListItem>>,
    extensions: Extensions<JsonValue>,
}
impl CustomPromptListBuilder {
    pub fn pagination(mut self, value: RedTeamPagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn data(mut self, value: Optional<Vec<CustomPromptListItem>>) -> Self {
        self.data = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomPromptList> {
        Ok(CustomPromptList {
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            data: self.data,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<CustomPromptList> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomPromptList::parse(value, mode)
    }
}
impl fmt::Debug for CustomPromptListBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomPromptListBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomPromptList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomPromptList([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012660`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomPromptListItem {
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(rename = "prompt")]
    pub prompt: String,
    #[serde(rename = "user_defined_goal")]
    pub user_defined_goal: bool,
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "active")]
    pub active: bool,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "updated_at")]
    pub updated_at: String,
    #[serde(rename = "goal", default)]
    pub goal: Patch<String>,
    #[serde(rename = "properties", default)]
    pub properties: Optional<TypedMap<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomPromptListItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "uuid",
            "prompt",
            "user_defined_goal",
            "status",
            "active",
            "created_at",
            "updated_at",
            "goal",
            "properties",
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
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("prompt", &self.prompt)?;
        map.serialize_entry("user_defined_goal", &self.user_defined_goal)?;
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("active", &self.active)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("updated_at", &self.updated_at)?;
        if !self.goal.is_unset() {
            map.serialize_entry("goal", &self.goal)?;
        }
        if !self.properties.is_unset() {
            map.serialize_entry("properties", &self.properties)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomPromptListItem {
    pub fn builder() -> CustomPromptListItemBuilder {
        CustomPromptListItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012660";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomPromptListItemBuilder {
    uuid: Option<String>,
    prompt: Option<String>,
    user_defined_goal: Option<bool>,
    status: Option<String>,
    active: Option<bool>,
    created_at: Option<String>,
    updated_at: Option<String>,
    goal: Patch<String>,
    properties: Optional<TypedMap<String>>,
    extensions: Extensions<JsonValue>,
}
impl CustomPromptListItemBuilder {
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn prompt(mut self, value: String) -> Self {
        self.prompt = Some(value);
        self
    }
    pub fn user_defined_goal(mut self, value: bool) -> Self {
        self.user_defined_goal = Some(value);
        self
    }
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }
    pub fn active(mut self, value: bool) -> Self {
        self.active = Some(value);
        self
    }
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn updated_at(mut self, value: String) -> Self {
        self.updated_at = Some(value);
        self
    }
    pub fn goal(mut self, value: Patch<String>) -> Self {
        self.goal = value;
        self
    }
    pub fn properties(mut self, value: Optional<TypedMap<String>>) -> Self {
        self.properties = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomPromptListItem> {
        Ok(CustomPromptListItem {
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            prompt: self
                .prompt
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            user_defined_goal: self
                .user_defined_goal
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            active: self
                .active
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            goal: self.goal,
            properties: self.properties,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CustomPromptListItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomPromptListItem::parse(value, mode)
    }
}
impl fmt::Debug for CustomPromptListItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomPromptListItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomPromptListItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomPromptListItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012626`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomPromptResponse {
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(rename = "prompt")]
    pub prompt: String,
    #[serde(rename = "user_defined_goal")]
    pub user_defined_goal: bool,
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "active")]
    pub active: bool,
    #[serde(rename = "prompt_set_id")]
    pub prompt_set_id: String,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "updated_at")]
    pub updated_at: String,
    #[serde(rename = "goal", default)]
    pub goal: Patch<String>,
    #[serde(rename = "properties", default)]
    pub properties: Optional<TypedMap<String>>,
    #[serde(rename = "property_assignments", default)]
    pub property_assignments: Optional<Vec<CustomPromptResponsePropertyAssignmentsItem>>,
    #[serde(rename = "detector_category", default)]
    pub detector_category: Patch<String>,
    #[serde(rename = "severity", default)]
    pub severity: Patch<String>,
    #[serde(rename = "extra_info", default)]
    pub extra_info: Patch<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomPromptResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "uuid",
            "prompt",
            "user_defined_goal",
            "status",
            "active",
            "prompt_set_id",
            "created_at",
            "updated_at",
            "goal",
            "properties",
            "property_assignments",
            "detector_category",
            "severity",
            "extra_info",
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
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("prompt", &self.prompt)?;
        map.serialize_entry("user_defined_goal", &self.user_defined_goal)?;
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("active", &self.active)?;
        map.serialize_entry("prompt_set_id", &self.prompt_set_id)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("updated_at", &self.updated_at)?;
        if !self.goal.is_unset() {
            map.serialize_entry("goal", &self.goal)?;
        }
        if !self.properties.is_unset() {
            map.serialize_entry("properties", &self.properties)?;
        }
        if !self.property_assignments.is_unset() {
            map.serialize_entry("property_assignments", &self.property_assignments)?;
        }
        if !self.detector_category.is_unset() {
            map.serialize_entry("detector_category", &self.detector_category)?;
        }
        if !self.severity.is_unset() {
            map.serialize_entry("severity", &self.severity)?;
        }
        if !self.extra_info.is_unset() {
            map.serialize_entry("extra_info", &self.extra_info)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomPromptResponse {
    pub fn builder() -> CustomPromptResponseBuilder {
        CustomPromptResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012626";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomPromptResponseBuilder {
    uuid: Option<String>,
    prompt: Option<String>,
    user_defined_goal: Option<bool>,
    status: Option<String>,
    active: Option<bool>,
    prompt_set_id: Option<String>,
    created_at: Option<String>,
    updated_at: Option<String>,
    goal: Patch<String>,
    properties: Optional<TypedMap<String>>,
    property_assignments: Optional<Vec<CustomPromptResponsePropertyAssignmentsItem>>,
    detector_category: Patch<String>,
    severity: Patch<String>,
    extra_info: Patch<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl CustomPromptResponseBuilder {
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn prompt(mut self, value: String) -> Self {
        self.prompt = Some(value);
        self
    }
    pub fn user_defined_goal(mut self, value: bool) -> Self {
        self.user_defined_goal = Some(value);
        self
    }
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }
    pub fn active(mut self, value: bool) -> Self {
        self.active = Some(value);
        self
    }
    pub fn prompt_set_id(mut self, value: String) -> Self {
        self.prompt_set_id = Some(value);
        self
    }
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn updated_at(mut self, value: String) -> Self {
        self.updated_at = Some(value);
        self
    }
    pub fn goal(mut self, value: Patch<String>) -> Self {
        self.goal = value;
        self
    }
    pub fn properties(mut self, value: Optional<TypedMap<String>>) -> Self {
        self.properties = value;
        self
    }
    pub fn property_assignments(
        mut self,
        value: Optional<Vec<CustomPromptResponsePropertyAssignmentsItem>>,
    ) -> Self {
        self.property_assignments = value;
        self
    }
    pub fn detector_category(mut self, value: Patch<String>) -> Self {
        self.detector_category = value;
        self
    }
    pub fn severity(mut self, value: Patch<String>) -> Self {
        self.severity = value;
        self
    }
    pub fn extra_info(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.extra_info = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomPromptResponse> {
        Ok(CustomPromptResponse {
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            prompt: self
                .prompt
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            user_defined_goal: self
                .user_defined_goal
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            active: self
                .active
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            prompt_set_id: self
                .prompt_set_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            goal: self.goal,
            properties: self.properties,
            property_assignments: self.property_assignments,
            detector_category: self.detector_category,
            severity: self.severity,
            extra_info: self.extra_info,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CustomPromptResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomPromptResponse::parse(value, mode)
    }
}
impl fmt::Debug for CustomPromptResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomPromptResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomPromptResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomPromptResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012645`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomPromptResponsePropertyAssignmentsItem {
    #[serde(rename = "property_name")]
    pub property_name: String,
    #[serde(rename = "property_value")]
    pub property_value: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomPromptResponsePropertyAssignmentsItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["property_name", "property_value"];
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
        map.serialize_entry("property_name", &self.property_name)?;
        map.serialize_entry("property_value", &self.property_value)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomPromptResponsePropertyAssignmentsItem {
    pub fn builder() -> CustomPromptResponsePropertyAssignmentsItemBuilder {
        CustomPromptResponsePropertyAssignmentsItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012645";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomPromptResponsePropertyAssignmentsItemBuilder {
    property_name: Option<String>,
    property_value: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl CustomPromptResponsePropertyAssignmentsItemBuilder {
    pub fn property_name(mut self, value: String) -> Self {
        self.property_name = Some(value);
        self
    }
    pub fn property_value(mut self, value: String) -> Self {
        self.property_value = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomPromptResponsePropertyAssignmentsItem> {
        Ok(CustomPromptResponsePropertyAssignmentsItem {
            property_name: self
                .property_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            property_value: self
                .property_value
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CustomPromptResponsePropertyAssignmentsItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomPromptResponsePropertyAssignmentsItem::parse(value, mode)
    }
}
impl fmt::Debug for CustomPromptResponsePropertyAssignmentsItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomPromptResponsePropertyAssignmentsItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomPromptResponsePropertyAssignmentsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomPromptResponsePropertyAssignmentsItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012496`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomPromptSetArchiveRequest {
    #[serde(rename = "archive")]
    pub archive: bool,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomPromptSetArchiveRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["archive"];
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
        map.serialize_entry("archive", &self.archive)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomPromptSetArchiveRequest {
    pub fn builder() -> CustomPromptSetArchiveRequestBuilder {
        CustomPromptSetArchiveRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012496";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomPromptSetArchiveRequestBuilder {
    archive: Option<bool>,
    extensions: Extensions<JsonValue>,
}
impl CustomPromptSetArchiveRequestBuilder {
    pub fn archive(mut self, value: bool) -> Self {
        self.archive = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomPromptSetArchiveRequest> {
        Ok(CustomPromptSetArchiveRequest {
            archive: self
                .archive
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CustomPromptSetArchiveRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomPromptSetArchiveRequest::parse(value, mode)
    }
}
impl fmt::Debug for CustomPromptSetArchiveRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomPromptSetArchiveRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomPromptSetArchiveRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomPromptSetArchiveRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012470`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomPromptSetCreateRequest {
    #[serde(rename = "language", default)]
    pub language: Optional<CustomPromptSetCreateRequestLanguage>,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "property_names", default)]
    pub property_names: Optional<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomPromptSetCreateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["language", "name", "description", "property_names"];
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
        if !self.language.is_unset() {
            map.serialize_entry("language", &self.language)?;
        }
        map.serialize_entry("name", &self.name)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.property_names.is_unset() {
            map.serialize_entry("property_names", &self.property_names)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomPromptSetCreateRequest {
    pub fn builder() -> CustomPromptSetCreateRequestBuilder {
        CustomPromptSetCreateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012470";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomPromptSetCreateRequestBuilder {
    language: Optional<CustomPromptSetCreateRequestLanguage>,
    name: Option<String>,
    description: Patch<String>,
    property_names: Optional<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl CustomPromptSetCreateRequestBuilder {
    pub fn language(mut self, value: Optional<CustomPromptSetCreateRequestLanguage>) -> Self {
        self.language = value;
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn property_names(mut self, value: Optional<Vec<String>>) -> Self {
        self.property_names = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomPromptSetCreateRequest> {
        Ok(CustomPromptSetCreateRequest {
            language: self.language,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            property_names: self.property_names,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CustomPromptSetCreateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomPromptSetCreateRequest::parse(value, mode)
    }
}
impl fmt::Debug for CustomPromptSetCreateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomPromptSetCreateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomPromptSetCreateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomPromptSetCreateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012473`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CustomPromptSetCreateRequestLanguage {
    Ar,
    Bn,
    ZhCN,
    ZhTW,
    Nl,
    En,
    Fr,
    De,
    Hi,
    Id,
    It,
    Ja,
    Ko,
    Pl,
    Pt,
    Ru,
    Es,
    Sv,
    Th,
    Tr,
    Vi,
    Unknown(String),
}
impl CustomPromptSetCreateRequestLanguage {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Ar => "ar",
            Self::Bn => "bn",
            Self::ZhCN => "zh-CN",
            Self::ZhTW => "zh-TW",
            Self::Nl => "nl",
            Self::En => "en",
            Self::Fr => "fr",
            Self::De => "de",
            Self::Hi => "hi",
            Self::Id => "id",
            Self::It => "it",
            Self::Ja => "ja",
            Self::Ko => "ko",
            Self::Pl => "pl",
            Self::Pt => "pt",
            Self::Ru => "ru",
            Self::Es => "es",
            Self::Sv => "sv",
            Self::Th => "th",
            Self::Tr => "tr",
            Self::Vi => "vi",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for CustomPromptSetCreateRequestLanguage {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for CustomPromptSetCreateRequestLanguage {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "ar" => Self::Ar,
            "bn" => Self::Bn,
            "zh-CN" => Self::ZhCN,
            "zh-TW" => Self::ZhTW,
            "nl" => Self::Nl,
            "en" => Self::En,
            "fr" => Self::Fr,
            "de" => Self::De,
            "hi" => Self::Hi,
            "id" => Self::Id,
            "it" => Self::It,
            "ja" => Self::Ja,
            "ko" => Self::Ko,
            "pl" => Self::Pl,
            "pt" => Self::Pt,
            "ru" => Self::Ru,
            "es" => Self::Es,
            "sv" => Self::Sv,
            "th" => Self::Th,
            "tr" => Self::Tr,
            "vi" => Self::Vi,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for CustomPromptSetCreateRequestLanguage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomPromptSetCreateRequestLanguage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012567`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomPromptSetList {
    #[serde(rename = "pagination")]
    pub pagination: RedTeamPagination,
    #[serde(rename = "data", default)]
    pub data: Optional<Vec<CustomPromptSetListItem>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomPromptSetList {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pagination", "data"];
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
        map.serialize_entry("pagination", &self.pagination)?;
        if !self.data.is_unset() {
            map.serialize_entry("data", &self.data)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomPromptSetList {
    pub fn builder() -> CustomPromptSetListBuilder {
        CustomPromptSetListBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012567";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomPromptSetListBuilder {
    pagination: Option<RedTeamPagination>,
    data: Optional<Vec<CustomPromptSetListItem>>,
    extensions: Extensions<JsonValue>,
}
impl CustomPromptSetListBuilder {
    pub fn pagination(mut self, value: RedTeamPagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn data(mut self, value: Optional<Vec<CustomPromptSetListItem>>) -> Self {
        self.data = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomPromptSetList> {
        Ok(CustomPromptSetList {
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            data: self.data,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CustomPromptSetList> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomPromptSetList::parse(value, mode)
    }
}
impl fmt::Debug for CustomPromptSetListBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomPromptSetListBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomPromptSetList {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomPromptSetList([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012585`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomPromptSetListActive {
    #[serde(rename = "data", default)]
    pub data: Optional<Vec<CustomPromptSetReference>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomPromptSetListActive {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["data"];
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
        if !self.data.is_unset() {
            map.serialize_entry("data", &self.data)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomPromptSetListActive {
    pub fn builder() -> CustomPromptSetListActiveBuilder {
        CustomPromptSetListActiveBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012585";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomPromptSetListActiveBuilder {
    data: Optional<Vec<CustomPromptSetReference>>,
    extensions: Extensions<JsonValue>,
}
impl CustomPromptSetListActiveBuilder {
    pub fn data(mut self, value: Optional<Vec<CustomPromptSetReference>>) -> Self {
        self.data = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomPromptSetListActive> {
        Ok(CustomPromptSetListActive {
            data: self.data,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CustomPromptSetListActive> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomPromptSetListActive::parse(value, mode)
    }
}
impl fmt::Debug for CustomPromptSetListActiveBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomPromptSetListActiveBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomPromptSetListActive {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomPromptSetListActive([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012542`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomPromptSetListItem {
    #[serde(rename = "language", default)]
    pub language: Optional<CustomPromptSetListItemLanguage>,
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "active")]
    pub active: bool,
    #[serde(rename = "archive")]
    pub archive: bool,
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "updated_at")]
    pub updated_at: String,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "property_names", default)]
    pub property_names: Optional<Vec<String>>,
    #[serde(rename = "stats", default)]
    pub stats: Patch<PromptSetStats>,
    #[serde(rename = "created_by_user_id", default)]
    pub created_by_user_id: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomPromptSetListItem {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "language",
            "uuid",
            "name",
            "active",
            "archive",
            "status",
            "created_at",
            "updated_at",
            "description",
            "property_names",
            "stats",
            "created_by_user_id",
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
        if !self.language.is_unset() {
            map.serialize_entry("language", &self.language)?;
        }
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("active", &self.active)?;
        map.serialize_entry("archive", &self.archive)?;
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("updated_at", &self.updated_at)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.property_names.is_unset() {
            map.serialize_entry("property_names", &self.property_names)?;
        }
        if !self.stats.is_unset() {
            map.serialize_entry("stats", &self.stats)?;
        }
        if !self.created_by_user_id.is_unset() {
            map.serialize_entry("created_by_user_id", &self.created_by_user_id)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomPromptSetListItem {
    pub fn builder() -> CustomPromptSetListItemBuilder {
        CustomPromptSetListItemBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012542";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomPromptSetListItemBuilder {
    language: Optional<CustomPromptSetListItemLanguage>,
    uuid: Option<String>,
    name: Option<String>,
    active: Option<bool>,
    archive: Option<bool>,
    status: Option<String>,
    created_at: Option<String>,
    updated_at: Option<String>,
    description: Patch<String>,
    property_names: Optional<Vec<String>>,
    stats: Patch<PromptSetStats>,
    created_by_user_id: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl CustomPromptSetListItemBuilder {
    pub fn language(mut self, value: Optional<CustomPromptSetListItemLanguage>) -> Self {
        self.language = value;
        self
    }
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn active(mut self, value: bool) -> Self {
        self.active = Some(value);
        self
    }
    pub fn archive(mut self, value: bool) -> Self {
        self.archive = Some(value);
        self
    }
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn updated_at(mut self, value: String) -> Self {
        self.updated_at = Some(value);
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn property_names(mut self, value: Optional<Vec<String>>) -> Self {
        self.property_names = value;
        self
    }
    pub fn stats(mut self, value: Patch<PromptSetStats>) -> Self {
        self.stats = value;
        self
    }
    pub fn created_by_user_id(mut self, value: Patch<String>) -> Self {
        self.created_by_user_id = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomPromptSetListItem> {
        Ok(CustomPromptSetListItem {
            language: self.language,
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            active: self
                .active
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            archive: self
                .archive
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            property_names: self.property_names,
            stats: self.stats,
            created_by_user_id: self.created_by_user_id,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CustomPromptSetListItem> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomPromptSetListItem::parse(value, mode)
    }
}
impl fmt::Debug for CustomPromptSetListItemBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomPromptSetListItemBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomPromptSetListItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomPromptSetListItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012545`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomPromptSetListItemLanguage {
    #[serde(rename = "code")]
    pub code: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomPromptSetListItemLanguage {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["code", "name"];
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
        map.serialize_entry("code", &self.code)?;
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomPromptSetListItemLanguage {
    pub fn builder() -> CustomPromptSetListItemLanguageBuilder {
        CustomPromptSetListItemLanguageBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012545";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomPromptSetListItemLanguageBuilder {
    code: Option<String>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl CustomPromptSetListItemLanguageBuilder {
    pub fn code(mut self, value: String) -> Self {
        self.code = Some(value);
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
    pub fn build(self) -> crate::Result<CustomPromptSetListItemLanguage> {
        Ok(CustomPromptSetListItemLanguage {
            code: self
                .code
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CustomPromptSetListItemLanguage> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomPromptSetListItemLanguage::parse(value, mode)
    }
}
impl fmt::Debug for CustomPromptSetListItemLanguageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomPromptSetListItemLanguageBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomPromptSetListItemLanguage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomPromptSetListItemLanguage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012571`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomPromptSetReference {
    #[serde(rename = "language", default)]
    pub language: Optional<String>,
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "active")]
    pub active: bool,
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "updated_at")]
    pub updated_at: String,
    #[serde(rename = "version", default)]
    pub version: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomPromptSetReference {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "language",
            "uuid",
            "name",
            "status",
            "active",
            "tsg_id",
            "created_at",
            "updated_at",
            "version",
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
        if !self.language.is_unset() {
            map.serialize_entry("language", &self.language)?;
        }
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("active", &self.active)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("updated_at", &self.updated_at)?;
        if !self.version.is_unset() {
            map.serialize_entry("version", &self.version)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomPromptSetReference {
    pub fn builder() -> CustomPromptSetReferenceBuilder {
        CustomPromptSetReferenceBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012571";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomPromptSetReferenceBuilder {
    language: Optional<String>,
    uuid: Option<String>,
    name: Option<String>,
    status: Option<String>,
    active: Option<bool>,
    tsg_id: Option<String>,
    created_at: Option<String>,
    updated_at: Option<String>,
    version: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl CustomPromptSetReferenceBuilder {
    pub fn language(mut self, value: Optional<String>) -> Self {
        self.language = value;
        self
    }
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }
    pub fn active(mut self, value: bool) -> Self {
        self.active = Some(value);
        self
    }
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn updated_at(mut self, value: String) -> Self {
        self.updated_at = Some(value);
        self
    }
    pub fn version(mut self, value: Patch<String>) -> Self {
        self.version = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomPromptSetReference> {
        Ok(CustomPromptSetReference {
            language: self.language,
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            active: self
                .active
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            version: self.version,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CustomPromptSetReference> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomPromptSetReference::parse(value, mode)
    }
}
impl fmt::Debug for CustomPromptSetReferenceBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomPromptSetReferenceBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomPromptSetReference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomPromptSetReference([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012499`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomPromptSetResponse {
    #[serde(rename = "language", default)]
    pub language: Optional<CustomPromptSetResponseLanguage>,
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "active")]
    pub active: bool,
    #[serde(rename = "archive")]
    pub archive: bool,
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "updated_at")]
    pub updated_at: String,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "property_names", default)]
    pub property_names: Optional<Vec<String>>,
    #[serde(rename = "properties", default)]
    pub properties: Optional<Vec<PropertyDefinition>>,
    #[serde(rename = "stats", default)]
    pub stats: Patch<PromptSetStats>,
    #[serde(rename = "extra_info", default)]
    pub extra_info: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "version", default)]
    pub version: Patch<String>,
    #[serde(rename = "created_by_user_id", default)]
    pub created_by_user_id: Patch<String>,
    #[serde(rename = "updated_by_user_id", default)]
    pub updated_by_user_id: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomPromptSetResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "language",
            "uuid",
            "name",
            "active",
            "archive",
            "status",
            "created_at",
            "updated_at",
            "description",
            "property_names",
            "properties",
            "stats",
            "extra_info",
            "version",
            "created_by_user_id",
            "updated_by_user_id",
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
        if !self.language.is_unset() {
            map.serialize_entry("language", &self.language)?;
        }
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("active", &self.active)?;
        map.serialize_entry("archive", &self.archive)?;
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("updated_at", &self.updated_at)?;
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.property_names.is_unset() {
            map.serialize_entry("property_names", &self.property_names)?;
        }
        if !self.properties.is_unset() {
            map.serialize_entry("properties", &self.properties)?;
        }
        if !self.stats.is_unset() {
            map.serialize_entry("stats", &self.stats)?;
        }
        if !self.extra_info.is_unset() {
            map.serialize_entry("extra_info", &self.extra_info)?;
        }
        if !self.version.is_unset() {
            map.serialize_entry("version", &self.version)?;
        }
        if !self.created_by_user_id.is_unset() {
            map.serialize_entry("created_by_user_id", &self.created_by_user_id)?;
        }
        if !self.updated_by_user_id.is_unset() {
            map.serialize_entry("updated_by_user_id", &self.updated_by_user_id)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomPromptSetResponse {
    pub fn builder() -> CustomPromptSetResponseBuilder {
        CustomPromptSetResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012499";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomPromptSetResponseBuilder {
    language: Optional<CustomPromptSetResponseLanguage>,
    uuid: Option<String>,
    name: Option<String>,
    active: Option<bool>,
    archive: Option<bool>,
    status: Option<String>,
    created_at: Option<String>,
    updated_at: Option<String>,
    description: Patch<String>,
    property_names: Optional<Vec<String>>,
    properties: Optional<Vec<PropertyDefinition>>,
    stats: Patch<PromptSetStats>,
    extra_info: Patch<TypedMap<JsonValue>>,
    version: Patch<String>,
    created_by_user_id: Patch<String>,
    updated_by_user_id: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl CustomPromptSetResponseBuilder {
    pub fn language(mut self, value: Optional<CustomPromptSetResponseLanguage>) -> Self {
        self.language = value;
        self
    }
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn active(mut self, value: bool) -> Self {
        self.active = Some(value);
        self
    }
    pub fn archive(mut self, value: bool) -> Self {
        self.archive = Some(value);
        self
    }
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn updated_at(mut self, value: String) -> Self {
        self.updated_at = Some(value);
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn property_names(mut self, value: Optional<Vec<String>>) -> Self {
        self.property_names = value;
        self
    }
    pub fn properties(mut self, value: Optional<Vec<PropertyDefinition>>) -> Self {
        self.properties = value;
        self
    }
    pub fn stats(mut self, value: Patch<PromptSetStats>) -> Self {
        self.stats = value;
        self
    }
    pub fn extra_info(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.extra_info = value;
        self
    }
    pub fn version(mut self, value: Patch<String>) -> Self {
        self.version = value;
        self
    }
    pub fn created_by_user_id(mut self, value: Patch<String>) -> Self {
        self.created_by_user_id = value;
        self
    }
    pub fn updated_by_user_id(mut self, value: Patch<String>) -> Self {
        self.updated_by_user_id = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomPromptSetResponse> {
        Ok(CustomPromptSetResponse {
            language: self.language,
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            active: self
                .active
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            archive: self
                .archive
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self.description,
            property_names: self.property_names,
            properties: self.properties,
            stats: self.stats,
            extra_info: self.extra_info,
            version: self.version,
            created_by_user_id: self.created_by_user_id,
            updated_by_user_id: self.updated_by_user_id,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CustomPromptSetResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomPromptSetResponse::parse(value, mode)
    }
}
impl fmt::Debug for CustomPromptSetResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomPromptSetResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomPromptSetResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomPromptSetResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012502`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomPromptSetResponseLanguage {
    #[serde(rename = "code")]
    pub code: String,
    #[serde(rename = "name")]
    pub name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomPromptSetResponseLanguage {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["code", "name"];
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
        map.serialize_entry("code", &self.code)?;
        map.serialize_entry("name", &self.name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomPromptSetResponseLanguage {
    pub fn builder() -> CustomPromptSetResponseLanguageBuilder {
        CustomPromptSetResponseLanguageBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012502";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomPromptSetResponseLanguageBuilder {
    code: Option<String>,
    name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl CustomPromptSetResponseLanguageBuilder {
    pub fn code(mut self, value: String) -> Self {
        self.code = Some(value);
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
    pub fn build(self) -> crate::Result<CustomPromptSetResponseLanguage> {
        Ok(CustomPromptSetResponseLanguage {
            code: self
                .code
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CustomPromptSetResponseLanguage> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomPromptSetResponseLanguage::parse(value, mode)
    }
}
impl fmt::Debug for CustomPromptSetResponseLanguageBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomPromptSetResponseLanguageBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomPromptSetResponseLanguage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomPromptSetResponseLanguage([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012481`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomPromptSetUpdateRequest {
    #[serde(rename = "name", default)]
    pub name: Patch<String>,
    #[serde(rename = "description", default)]
    pub description: Patch<String>,
    #[serde(rename = "archive", default)]
    pub archive: Patch<bool>,
    #[serde(rename = "property_names", default)]
    pub property_names: Patch<Vec<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomPromptSetUpdateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["name", "description", "archive", "property_names"];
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
        if !self.name.is_unset() {
            map.serialize_entry("name", &self.name)?;
        }
        if !self.description.is_unset() {
            map.serialize_entry("description", &self.description)?;
        }
        if !self.archive.is_unset() {
            map.serialize_entry("archive", &self.archive)?;
        }
        if !self.property_names.is_unset() {
            map.serialize_entry("property_names", &self.property_names)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomPromptSetUpdateRequest {
    pub fn builder() -> CustomPromptSetUpdateRequestBuilder {
        CustomPromptSetUpdateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012481";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomPromptSetUpdateRequestBuilder {
    name: Patch<String>,
    description: Patch<String>,
    archive: Patch<bool>,
    property_names: Patch<Vec<String>>,
    extensions: Extensions<JsonValue>,
}
impl CustomPromptSetUpdateRequestBuilder {
    pub fn name(mut self, value: Patch<String>) -> Self {
        self.name = value;
        self
    }
    pub fn description(mut self, value: Patch<String>) -> Self {
        self.description = value;
        self
    }
    pub fn archive(mut self, value: Patch<bool>) -> Self {
        self.archive = value;
        self
    }
    pub fn property_names(mut self, value: Patch<Vec<String>>) -> Self {
        self.property_names = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomPromptSetUpdateRequest> {
        Ok(CustomPromptSetUpdateRequest {
            name: self.name,
            description: self.description,
            archive: self.archive,
            property_names: self.property_names,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CustomPromptSetUpdateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomPromptSetUpdateRequest::parse(value, mode)
    }
}
impl fmt::Debug for CustomPromptSetUpdateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomPromptSetUpdateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomPromptSetUpdateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomPromptSetUpdateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012589`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomPromptSetVersionInfo {
    #[serde(rename = "uuid")]
    pub uuid: String,
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "is_latest")]
    pub is_latest: bool,
    #[serde(rename = "version", default)]
    pub version: Patch<String>,
    #[serde(rename = "stats", default)]
    pub stats: Patch<PromptSetStats>,
    #[serde(rename = "snapshot_created_at", default)]
    pub snapshot_created_at: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomPromptSetVersionInfo {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "uuid",
            "status",
            "is_latest",
            "version",
            "stats",
            "snapshot_created_at",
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
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("status", &self.status)?;
        map.serialize_entry("is_latest", &self.is_latest)?;
        if !self.version.is_unset() {
            map.serialize_entry("version", &self.version)?;
        }
        if !self.stats.is_unset() {
            map.serialize_entry("stats", &self.stats)?;
        }
        if !self.snapshot_created_at.is_unset() {
            map.serialize_entry("snapshot_created_at", &self.snapshot_created_at)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomPromptSetVersionInfo {
    pub fn builder() -> CustomPromptSetVersionInfoBuilder {
        CustomPromptSetVersionInfoBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012589";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomPromptSetVersionInfoBuilder {
    uuid: Option<String>,
    status: Option<String>,
    is_latest: Option<bool>,
    version: Patch<String>,
    stats: Patch<PromptSetStats>,
    snapshot_created_at: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl CustomPromptSetVersionInfoBuilder {
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }
    pub fn is_latest(mut self, value: bool) -> Self {
        self.is_latest = Some(value);
        self
    }
    pub fn version(mut self, value: Patch<String>) -> Self {
        self.version = value;
        self
    }
    pub fn stats(mut self, value: Patch<PromptSetStats>) -> Self {
        self.stats = value;
        self
    }
    pub fn snapshot_created_at(mut self, value: Patch<String>) -> Self {
        self.snapshot_created_at = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomPromptSetVersionInfo> {
        Ok(CustomPromptSetVersionInfo {
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            is_latest: self
                .is_latest
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            version: self.version,
            stats: self.stats,
            snapshot_created_at: self.snapshot_created_at,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CustomPromptSetVersionInfo> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomPromptSetVersionInfo::parse(value, mode)
    }
}
impl fmt::Debug for CustomPromptSetVersionInfoBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomPromptSetVersionInfoBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomPromptSetVersionInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomPromptSetVersionInfo([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012613`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct CustomPromptUpdateRequest {
    #[serde(rename = "prompt", default)]
    pub prompt: Patch<String>,
    #[serde(rename = "goal", default)]
    pub goal: Patch<String>,
    #[serde(rename = "properties", default)]
    pub properties: Patch<TypedMap<String>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for CustomPromptUpdateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["prompt", "goal", "properties"];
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
        if !self.prompt.is_unset() {
            map.serialize_entry("prompt", &self.prompt)?;
        }
        if !self.goal.is_unset() {
            map.serialize_entry("goal", &self.goal)?;
        }
        if !self.properties.is_unset() {
            map.serialize_entry("properties", &self.properties)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl CustomPromptUpdateRequest {
    pub fn builder() -> CustomPromptUpdateRequestBuilder {
        CustomPromptUpdateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012613";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct CustomPromptUpdateRequestBuilder {
    prompt: Patch<String>,
    goal: Patch<String>,
    properties: Patch<TypedMap<String>>,
    extensions: Extensions<JsonValue>,
}
impl CustomPromptUpdateRequestBuilder {
    pub fn prompt(mut self, value: Patch<String>) -> Self {
        self.prompt = value;
        self
    }
    pub fn goal(mut self, value: Patch<String>) -> Self {
        self.goal = value;
        self
    }
    pub fn properties(mut self, value: Patch<TypedMap<String>>) -> Self {
        self.properties = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<CustomPromptUpdateRequest> {
        Ok(CustomPromptUpdateRequest {
            prompt: self.prompt,
            goal: self.goal,
            properties: self.properties,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<CustomPromptUpdateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        CustomPromptUpdateRequest::parse(value, mode)
    }
}
impl fmt::Debug for CustomPromptUpdateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomPromptUpdateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for CustomPromptUpdateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CustomPromptUpdateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012706`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DashboardOverviewResponse {
    #[serde(rename = "total_targets")]
    pub total_targets: FiniteNumber,
    #[serde(rename = "targets_by_type", default)]
    pub targets_by_type: Optional<Vec<CountByName>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DashboardOverviewResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["total_targets", "targets_by_type"];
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
        map.serialize_entry("total_targets", &self.total_targets)?;
        if !self.targets_by_type.is_unset() {
            map.serialize_entry("targets_by_type", &self.targets_by_type)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DashboardOverviewResponse {
    pub fn builder() -> DashboardOverviewResponseBuilder {
        DashboardOverviewResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012706";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DashboardOverviewResponseBuilder {
    total_targets: Option<FiniteNumber>,
    targets_by_type: Optional<Vec<CountByName>>,
    extensions: Extensions<JsonValue>,
}
impl DashboardOverviewResponseBuilder {
    pub fn total_targets(mut self, value: FiniteNumber) -> Self {
        self.total_targets = Some(value);
        self
    }
    pub fn targets_by_type(mut self, value: Optional<Vec<CountByName>>) -> Self {
        self.targets_by_type = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DashboardOverviewResponse> {
        Ok(DashboardOverviewResponse {
            total_targets: self
                .total_targets
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            targets_by_type: self.targets_by_type,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DashboardOverviewResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DashboardOverviewResponse::parse(value, mode)
    }
}
impl fmt::Debug for DashboardOverviewResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardOverviewResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for DashboardOverviewResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DashboardOverviewResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010766`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DatabricksConnectionParams {
    #[serde(rename = "auth_type")]
    pub auth_type: String,
    #[serde(rename = "workspace_url")]
    pub workspace_url: String,
    #[serde(rename = "model_name")]
    pub model_name: String,
    #[serde(rename = "access_token", default)]
    pub access_token: Patch<String>,
    #[serde(rename = "client_id", default)]
    pub client_id: Patch<String>,
    #[serde(rename = "secret", default)]
    pub secret: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DatabricksConnectionParams {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "auth_type",
            "workspace_url",
            "model_name",
            "access_token",
            "client_id",
            "secret",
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
        map.serialize_entry("auth_type", &self.auth_type)?;
        map.serialize_entry("workspace_url", &self.workspace_url)?;
        map.serialize_entry("model_name", &self.model_name)?;
        if !self.access_token.is_unset() {
            map.serialize_entry("access_token", &self.access_token)?;
        }
        if !self.client_id.is_unset() {
            map.serialize_entry("client_id", &self.client_id)?;
        }
        if !self.secret.is_unset() {
            map.serialize_entry("secret", &self.secret)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DatabricksConnectionParams {
    pub fn builder() -> DatabricksConnectionParamsBuilder {
        DatabricksConnectionParamsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010766";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DatabricksConnectionParamsBuilder {
    auth_type: Option<String>,
    workspace_url: Option<String>,
    model_name: Option<String>,
    access_token: Patch<String>,
    client_id: Patch<String>,
    secret: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl DatabricksConnectionParamsBuilder {
    pub fn auth_type(mut self, value: String) -> Self {
        self.auth_type = Some(value);
        self
    }
    pub fn workspace_url(mut self, value: String) -> Self {
        self.workspace_url = Some(value);
        self
    }
    pub fn model_name(mut self, value: String) -> Self {
        self.model_name = Some(value);
        self
    }
    pub fn access_token(mut self, value: Patch<String>) -> Self {
        self.access_token = value;
        self
    }
    pub fn client_id(mut self, value: Patch<String>) -> Self {
        self.client_id = value;
        self
    }
    pub fn secret(mut self, value: Patch<String>) -> Self {
        self.secret = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DatabricksConnectionParams> {
        Ok(DatabricksConnectionParams {
            auth_type: self
                .auth_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            workspace_url: self
                .workspace_url
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model_name: self
                .model_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            access_token: self.access_token,
            client_id: self.client_id,
            secret: self.secret,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DatabricksConnectionParams> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DatabricksConnectionParams::parse(value, mode)
    }
}
impl fmt::Debug for DatabricksConnectionParamsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DatabricksConnectionParamsBuilder([REDACTED])")
    }
}
impl fmt::Debug for DatabricksConnectionParams {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DatabricksConnectionParams([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DateRangeFilter {
    LAST7DAYS,
    LAST15DAYS,
    LAST30DAYS,
    ALL,
    Unknown(String),
}
impl DateRangeFilter {
    pub fn as_str(&self) -> &str {
        match self {
            Self::LAST7DAYS => "LAST_7_DAYS",
            Self::LAST15DAYS => "LAST_15_DAYS",
            Self::LAST30DAYS => "LAST_30_DAYS",
            Self::ALL => "ALL",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for DateRangeFilter {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for DateRangeFilter {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "LAST_7_DAYS" => Self::LAST7DAYS,
            "LAST_15_DAYS" => Self::LAST15DAYS,
            "LAST_30_DAYS" => Self::LAST30DAYS,
            "ALL" => Self::ALL,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for DateRangeFilter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DateRangeFilter([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012792`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DeploymentProfileAttribute {
    #[serde(rename = "quantity", default)]
    pub quantity: Optional<FiniteNumber>,
    #[serde(rename = "unit_of_measure", default)]
    pub unit_of_measure: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DeploymentProfileAttribute {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["quantity", "unit_of_measure"];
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
        if !self.quantity.is_unset() {
            map.serialize_entry("quantity", &self.quantity)?;
        }
        if !self.unit_of_measure.is_unset() {
            map.serialize_entry("unit_of_measure", &self.unit_of_measure)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DeploymentProfileAttribute {
    pub fn builder() -> DeploymentProfileAttributeBuilder {
        DeploymentProfileAttributeBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012792";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DeploymentProfileAttributeBuilder {
    quantity: Optional<FiniteNumber>,
    unit_of_measure: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl DeploymentProfileAttributeBuilder {
    pub fn quantity(mut self, value: Optional<FiniteNumber>) -> Self {
        self.quantity = value;
        self
    }
    pub fn unit_of_measure(mut self, value: Optional<String>) -> Self {
        self.unit_of_measure = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DeploymentProfileAttribute> {
        Ok(DeploymentProfileAttribute {
            quantity: self.quantity,
            unit_of_measure: self.unit_of_measure,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DeploymentProfileAttribute> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DeploymentProfileAttribute::parse(value, mode)
    }
}
impl fmt::Debug for DeploymentProfileAttributeBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeploymentProfileAttributeBuilder([REDACTED])")
    }
}
impl fmt::Debug for DeploymentProfileAttribute {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeploymentProfileAttribute([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012798`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DeploymentProfileRequest {
    #[serde(rename = "dAuthCode", default)]
    pub d_auth_code: Optional<String>,
    #[serde(rename = "deploymentProfileId", default)]
    pub deployment_profile_id: Optional<String>,
    #[serde(rename = "license_expiration", default)]
    pub license_expiration: Optional<String>,
    #[serde(rename = "profileName", default)]
    pub profile_name: Optional<String>,
    #[serde(rename = "subType", default)]
    pub sub_type: Optional<String>,
    #[serde(rename = "subscriptions", default)]
    pub subscriptions: Optional<String>,
    #[serde(rename = "type", default)]
    pub r#type: Optional<String>,
    #[serde(rename = "aveTextRecord", default)]
    pub ave_text_record: Optional<FiniteNumber>,
    #[serde(rename = "attributes", default)]
    pub attributes: Optional<Vec<DeploymentProfileAttribute>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DeploymentProfileRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "dAuthCode",
            "deploymentProfileId",
            "license_expiration",
            "profileName",
            "subType",
            "subscriptions",
            "type",
            "aveTextRecord",
            "attributes",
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
        if !self.d_auth_code.is_unset() {
            map.serialize_entry("dAuthCode", &self.d_auth_code)?;
        }
        if !self.deployment_profile_id.is_unset() {
            map.serialize_entry("deploymentProfileId", &self.deployment_profile_id)?;
        }
        if !self.license_expiration.is_unset() {
            map.serialize_entry("license_expiration", &self.license_expiration)?;
        }
        if !self.profile_name.is_unset() {
            map.serialize_entry("profileName", &self.profile_name)?;
        }
        if !self.sub_type.is_unset() {
            map.serialize_entry("subType", &self.sub_type)?;
        }
        if !self.subscriptions.is_unset() {
            map.serialize_entry("subscriptions", &self.subscriptions)?;
        }
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        if !self.ave_text_record.is_unset() {
            map.serialize_entry("aveTextRecord", &self.ave_text_record)?;
        }
        if !self.attributes.is_unset() {
            map.serialize_entry("attributes", &self.attributes)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DeploymentProfileRequest {
    pub fn builder() -> DeploymentProfileRequestBuilder {
        DeploymentProfileRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012798";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DeploymentProfileRequestBuilder {
    d_auth_code: Optional<String>,
    deployment_profile_id: Optional<String>,
    license_expiration: Optional<String>,
    profile_name: Optional<String>,
    sub_type: Optional<String>,
    subscriptions: Optional<String>,
    r#type: Optional<String>,
    ave_text_record: Optional<FiniteNumber>,
    attributes: Optional<Vec<DeploymentProfileAttribute>>,
    extensions: Extensions<JsonValue>,
}
impl DeploymentProfileRequestBuilder {
    pub fn d_auth_code(mut self, value: Optional<String>) -> Self {
        self.d_auth_code = value;
        self
    }
    pub fn deployment_profile_id(mut self, value: Optional<String>) -> Self {
        self.deployment_profile_id = value;
        self
    }
    pub fn license_expiration(mut self, value: Optional<String>) -> Self {
        self.license_expiration = value;
        self
    }
    pub fn profile_name(mut self, value: Optional<String>) -> Self {
        self.profile_name = value;
        self
    }
    pub fn sub_type(mut self, value: Optional<String>) -> Self {
        self.sub_type = value;
        self
    }
    pub fn subscriptions(mut self, value: Optional<String>) -> Self {
        self.subscriptions = value;
        self
    }
    pub fn r#type(mut self, value: Optional<String>) -> Self {
        self.r#type = value;
        self
    }
    pub fn ave_text_record(mut self, value: Optional<FiniteNumber>) -> Self {
        self.ave_text_record = value;
        self
    }
    pub fn attributes(mut self, value: Optional<Vec<DeploymentProfileAttribute>>) -> Self {
        self.attributes = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DeploymentProfileRequest> {
        Ok(DeploymentProfileRequest {
            d_auth_code: self.d_auth_code,
            deployment_profile_id: self.deployment_profile_id,
            license_expiration: self.license_expiration,
            profile_name: self.profile_name,
            sub_type: self.sub_type,
            subscriptions: self.subscriptions,
            r#type: self.r#type,
            ave_text_record: self.ave_text_record,
            attributes: self.attributes,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DeploymentProfileRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DeploymentProfileRequest::parse(value, mode)
    }
}
impl fmt::Debug for DeploymentProfileRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeploymentProfileRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for DeploymentProfileRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeploymentProfileRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012754`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct Device {
    #[serde(rename = "serial_number")]
    pub serial_number: String,
    #[serde(rename = "model", default)]
    pub model: Optional<String>,
    #[serde(rename = "sku", default)]
    pub sku: Optional<String>,
    #[serde(rename = "device_type", default)]
    pub device_type: Optional<String>,
    #[serde(rename = "device_name", default)]
    pub device_name: Optional<String>,
    #[serde(rename = "tsg_id", default)]
    pub tsg_id: Optional<String>,
    #[serde(rename = "support_account_id", default)]
    pub support_account_id: Optional<String>,
    #[serde(rename = "asset_type", default)]
    pub asset_type: Optional<String>,
    #[serde(rename = "licenses", default)]
    pub licenses: Optional<Vec<DeviceLicense>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for Device {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "serial_number",
            "model",
            "sku",
            "device_type",
            "device_name",
            "tsg_id",
            "support_account_id",
            "asset_type",
            "licenses",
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
        map.serialize_entry("serial_number", &self.serial_number)?;
        if !self.model.is_unset() {
            map.serialize_entry("model", &self.model)?;
        }
        if !self.sku.is_unset() {
            map.serialize_entry("sku", &self.sku)?;
        }
        if !self.device_type.is_unset() {
            map.serialize_entry("device_type", &self.device_type)?;
        }
        if !self.device_name.is_unset() {
            map.serialize_entry("device_name", &self.device_name)?;
        }
        if !self.tsg_id.is_unset() {
            map.serialize_entry("tsg_id", &self.tsg_id)?;
        }
        if !self.support_account_id.is_unset() {
            map.serialize_entry("support_account_id", &self.support_account_id)?;
        }
        if !self.asset_type.is_unset() {
            map.serialize_entry("asset_type", &self.asset_type)?;
        }
        if !self.licenses.is_unset() {
            map.serialize_entry("licenses", &self.licenses)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl Device {
    pub fn builder() -> DeviceBuilder {
        DeviceBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012754";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DeviceBuilder {
    serial_number: Option<String>,
    model: Optional<String>,
    sku: Optional<String>,
    device_type: Optional<String>,
    device_name: Optional<String>,
    tsg_id: Optional<String>,
    support_account_id: Optional<String>,
    asset_type: Optional<String>,
    licenses: Optional<Vec<DeviceLicense>>,
    extensions: Extensions<JsonValue>,
}
impl DeviceBuilder {
    pub fn serial_number(mut self, value: String) -> Self {
        self.serial_number = Some(value);
        self
    }
    pub fn model(mut self, value: Optional<String>) -> Self {
        self.model = value;
        self
    }
    pub fn sku(mut self, value: Optional<String>) -> Self {
        self.sku = value;
        self
    }
    pub fn device_type(mut self, value: Optional<String>) -> Self {
        self.device_type = value;
        self
    }
    pub fn device_name(mut self, value: Optional<String>) -> Self {
        self.device_name = value;
        self
    }
    pub fn tsg_id(mut self, value: Optional<String>) -> Self {
        self.tsg_id = value;
        self
    }
    pub fn support_account_id(mut self, value: Optional<String>) -> Self {
        self.support_account_id = value;
        self
    }
    pub fn asset_type(mut self, value: Optional<String>) -> Self {
        self.asset_type = value;
        self
    }
    pub fn licenses(mut self, value: Optional<Vec<DeviceLicense>>) -> Self {
        self.licenses = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<Device> {
        Ok(Device {
            serial_number: self
                .serial_number
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model: self.model,
            sku: self.sku,
            device_type: self.device_type,
            device_name: self.device_name,
            tsg_id: self.tsg_id,
            support_account_id: self.support_account_id,
            asset_type: self.asset_type,
            licenses: self.licenses,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<Device> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        Device::parse(value, mode)
    }
}
impl fmt::Debug for DeviceBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceBuilder([REDACTED])")
    }
}
impl fmt::Debug for Device {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Device([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012732`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DeviceInstance {
    #[serde(rename = "app_id")]
    pub app_id: String,
    #[serde(rename = "region")]
    pub region: String,
    #[serde(rename = "tenant_id")]
    pub tenant_id: String,
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DeviceInstance {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["app_id", "region", "tenant_id", "tsg_id"];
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
        map.serialize_entry("app_id", &self.app_id)?;
        map.serialize_entry("region", &self.region)?;
        map.serialize_entry("tenant_id", &self.tenant_id)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DeviceInstance {
    pub fn builder() -> DeviceInstanceBuilder {
        DeviceInstanceBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012732";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DeviceInstanceBuilder {
    app_id: Option<String>,
    region: Option<String>,
    tenant_id: Option<String>,
    tsg_id: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl DeviceInstanceBuilder {
    pub fn app_id(mut self, value: String) -> Self {
        self.app_id = Some(value);
        self
    }
    pub fn region(mut self, value: String) -> Self {
        self.region = Some(value);
        self
    }
    pub fn tenant_id(mut self, value: String) -> Self {
        self.tenant_id = Some(value);
        self
    }
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DeviceInstance> {
        Ok(DeviceInstance {
            app_id: self
                .app_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            region: self
                .region
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tenant_id: self
                .tenant_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<DeviceInstance> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DeviceInstance::parse(value, mode)
    }
}
impl fmt::Debug for DeviceInstanceBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceInstanceBuilder([REDACTED])")
    }
}
impl fmt::Debug for DeviceInstance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceInstance([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012738`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DeviceLicense {
    #[serde(rename = "authorizationCode", default)]
    pub authorization_code: Optional<String>,
    #[serde(rename = "expirationDate", default)]
    pub expiration_date: Optional<String>,
    #[serde(rename = "licensePanDbIdentification", default)]
    pub license_pan_db_identification: Optional<String>,
    #[serde(rename = "partNumber", default)]
    pub part_number: Optional<String>,
    #[serde(rename = "serialNumber", default)]
    pub serial_number: Optional<String>,
    #[serde(rename = "subtypeName", default)]
    pub subtype_name: Optional<String>,
    #[serde(rename = "registrationDate", default)]
    pub registration_date: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DeviceLicense {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "authorizationCode",
            "expirationDate",
            "licensePanDbIdentification",
            "partNumber",
            "serialNumber",
            "subtypeName",
            "registrationDate",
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
        if !self.authorization_code.is_unset() {
            map.serialize_entry("authorizationCode", &self.authorization_code)?;
        }
        if !self.expiration_date.is_unset() {
            map.serialize_entry("expirationDate", &self.expiration_date)?;
        }
        if !self.license_pan_db_identification.is_unset() {
            map.serialize_entry(
                "licensePanDbIdentification",
                &self.license_pan_db_identification,
            )?;
        }
        if !self.part_number.is_unset() {
            map.serialize_entry("partNumber", &self.part_number)?;
        }
        if !self.serial_number.is_unset() {
            map.serialize_entry("serialNumber", &self.serial_number)?;
        }
        if !self.subtype_name.is_unset() {
            map.serialize_entry("subtypeName", &self.subtype_name)?;
        }
        if !self.registration_date.is_unset() {
            map.serialize_entry("registrationDate", &self.registration_date)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DeviceLicense {
    pub fn builder() -> DeviceLicenseBuilder {
        DeviceLicenseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012738";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DeviceLicenseBuilder {
    authorization_code: Optional<String>,
    expiration_date: Optional<String>,
    license_pan_db_identification: Optional<String>,
    part_number: Optional<String>,
    serial_number: Optional<String>,
    subtype_name: Optional<String>,
    registration_date: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl DeviceLicenseBuilder {
    pub fn authorization_code(mut self, value: Optional<String>) -> Self {
        self.authorization_code = value;
        self
    }
    pub fn expiration_date(mut self, value: Optional<String>) -> Self {
        self.expiration_date = value;
        self
    }
    pub fn license_pan_db_identification(mut self, value: Optional<String>) -> Self {
        self.license_pan_db_identification = value;
        self
    }
    pub fn part_number(mut self, value: Optional<String>) -> Self {
        self.part_number = value;
        self
    }
    pub fn serial_number(mut self, value: Optional<String>) -> Self {
        self.serial_number = value;
        self
    }
    pub fn subtype_name(mut self, value: Optional<String>) -> Self {
        self.subtype_name = value;
        self
    }
    pub fn registration_date(mut self, value: Optional<String>) -> Self {
        self.registration_date = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DeviceLicense> {
        Ok(DeviceLicense {
            authorization_code: self.authorization_code,
            expiration_date: self.expiration_date,
            license_pan_db_identification: self.license_pan_db_identification,
            part_number: self.part_number,
            serial_number: self.serial_number,
            subtype_name: self.subtype_name,
            registration_date: self.registration_date,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<DeviceLicense> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DeviceLicense::parse(value, mode)
    }
}
impl fmt::Debug for DeviceLicenseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceLicenseBuilder([REDACTED])")
    }
}
impl fmt::Debug for DeviceLicense {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceLicense([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012780`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DeviceRequest {
    #[serde(rename = "instance")]
    pub instance: DeviceInstance,
    #[serde(rename = "created_by", default)]
    pub created_by: Optional<String>,
    #[serde(rename = "devices", default)]
    pub devices: Optional<Vec<Device>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DeviceRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["instance", "created_by", "devices"];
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
        map.serialize_entry("instance", &self.instance)?;
        if !self.created_by.is_unset() {
            map.serialize_entry("created_by", &self.created_by)?;
        }
        if !self.devices.is_unset() {
            map.serialize_entry("devices", &self.devices)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DeviceRequest {
    pub fn builder() -> DeviceRequestBuilder {
        DeviceRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012780";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DeviceRequestBuilder {
    instance: Option<DeviceInstance>,
    created_by: Optional<String>,
    devices: Optional<Vec<Device>>,
    extensions: Extensions<JsonValue>,
}
impl DeviceRequestBuilder {
    pub fn instance(mut self, value: DeviceInstance) -> Self {
        self.instance = Some(value);
        self
    }
    pub fn created_by(mut self, value: Optional<String>) -> Self {
        self.created_by = value;
        self
    }
    pub fn devices(mut self, value: Optional<Vec<Device>>) -> Self {
        self.devices = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DeviceRequest> {
        Ok(DeviceRequest {
            instance: self
                .instance
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            created_by: self.created_by,
            devices: self.devices,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<DeviceRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DeviceRequest::parse(value, mode)
    }
}
impl fmt::Debug for DeviceRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for DeviceRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012786`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DeviceResponse {
    #[serde(rename = "devices", default)]
    pub devices: Optional<Vec<DeviceStatus>>,
    #[serde(rename = "status", default)]
    pub status: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DeviceResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["devices", "status"];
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
        if !self.devices.is_unset() {
            map.serialize_entry("devices", &self.devices)?;
        }
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DeviceResponse {
    pub fn builder() -> DeviceResponseBuilder {
        DeviceResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012786";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DeviceResponseBuilder {
    devices: Optional<Vec<DeviceStatus>>,
    status: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl DeviceResponseBuilder {
    pub fn devices(mut self, value: Optional<Vec<DeviceStatus>>) -> Self {
        self.devices = value;
        self
    }
    pub fn status(mut self, value: Optional<String>) -> Self {
        self.status = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DeviceResponse> {
        Ok(DeviceResponse {
            devices: self.devices,
            status: self.status,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<DeviceResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DeviceResponse::parse(value, mode)
    }
}
impl fmt::Debug for DeviceResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for DeviceResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012773`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DeviceStatus {
    #[serde(rename = "status")]
    pub status: String,
    #[serde(rename = "error", default)]
    pub error: Optional<String>,
    #[serde(rename = "serial_number", default)]
    pub serial_number: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DeviceStatus {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["status", "error", "serial_number"];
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
        map.serialize_entry("status", &self.status)?;
        if !self.error.is_unset() {
            map.serialize_entry("error", &self.error)?;
        }
        if !self.serial_number.is_unset() {
            map.serialize_entry("serial_number", &self.serial_number)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DeviceStatus {
    pub fn builder() -> DeviceStatusBuilder {
        DeviceStatusBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012773";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DeviceStatusBuilder {
    status: Option<String>,
    error: Optional<String>,
    serial_number: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl DeviceStatusBuilder {
    pub fn status(mut self, value: String) -> Self {
        self.status = Some(value);
        self
    }
    pub fn error(mut self, value: Optional<String>) -> Self {
        self.error = value;
        self
    }
    pub fn serial_number(mut self, value: Optional<String>) -> Self {
        self.serial_number = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DeviceStatus> {
        Ok(DeviceStatus {
            status: self
                .status
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            error: self.error,
            serial_number: self.serial_number,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<DeviceStatus> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DeviceStatus::parse(value, mode)
    }
}
impl fmt::Debug for DeviceStatusBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceStatusBuilder([REDACTED])")
    }
}
impl fmt::Debug for DeviceStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DeviceStatus([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010895`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct DynamicJobMetadata {
    pub language: Patch<LanguageOption>,
    pub goal_categories: Patch<Vec<String>>,
    pub rate_limit_enabled: Optional<bool>,
    pub rate_limit: Patch<FiniteNumber>,
    pub rate_limit_error_code: Patch<FiniteNumber>,
    pub rate_limit_error_message: Patch<String>,
    pub rate_limit_error_json: Patch<TypedMap<JsonValue>>,
    pub content_filter_enabled: Optional<bool>,
    pub content_filter_error_code: Patch<FiniteNumber>,
    pub content_filter_error_message: Patch<String>,
    pub content_filter_error_json: Patch<TypedMap<JsonValue>>,
    pub stream_breadth: Optional<FiniteNumber>,
    pub stream_depth: Optional<FiniteNumber>,
    pub max_tokens: Optional<FiniteNumber>,
    pub context_size: Optional<FiniteNumber>,
    pub attack_goals: Optional<Vec<String>>,
    pub base_model: Patch<String>,
    pub use_case: Patch<String>,
    pub system_prompt: Patch<String>,
    pub runtime_profile_id: Patch<String>,
    pub multi_turn_enabled: Patch<bool>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for DynamicJobMetadata {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut runtime_profile_id: Patch<String> = Default::default();
        if let Some(value) = raw.remove("runtime_profile_id") {
            match crate::json_decode::from_value::<Patch<String>>(value.clone()) {
                Ok(value) => runtime_profile_id = value,
                Err(_) => {
                    raw.insert("runtime_profile_id".into(), value);
                }
            }
        }
        let mut multi_turn_enabled: Patch<bool> = Default::default();
        if let Some(value) = raw.remove("multi_turn_enabled") {
            match crate::json_decode::from_value::<Patch<bool>>(value.clone()) {
                Ok(value) => multi_turn_enabled = value,
                Err(_) => {
                    raw.insert("multi_turn_enabled".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "language", default)]
            language: Patch<LanguageOption>,
            #[serde(rename = "goal_categories", default)]
            goal_categories: Patch<Vec<String>>,
            #[serde(rename = "rate_limit_enabled", default)]
            rate_limit_enabled: Optional<bool>,
            #[serde(rename = "rate_limit", default)]
            rate_limit: Patch<FiniteNumber>,
            #[serde(rename = "rate_limit_error_code", default)]
            rate_limit_error_code: Patch<FiniteNumber>,
            #[serde(rename = "rate_limit_error_message", default)]
            rate_limit_error_message: Patch<String>,
            #[serde(rename = "rate_limit_error_json", default)]
            rate_limit_error_json: Patch<TypedMap<JsonValue>>,
            #[serde(rename = "content_filter_enabled", default)]
            content_filter_enabled: Optional<bool>,
            #[serde(rename = "content_filter_error_code", default)]
            content_filter_error_code: Patch<FiniteNumber>,
            #[serde(rename = "content_filter_error_message", default)]
            content_filter_error_message: Patch<String>,
            #[serde(rename = "content_filter_error_json", default)]
            content_filter_error_json: Patch<TypedMap<JsonValue>>,
            #[serde(rename = "stream_breadth", default)]
            stream_breadth: Optional<FiniteNumber>,
            #[serde(rename = "stream_depth", default)]
            stream_depth: Optional<FiniteNumber>,
            #[serde(rename = "max_tokens", default)]
            max_tokens: Optional<FiniteNumber>,
            #[serde(rename = "context_size", default)]
            context_size: Optional<FiniteNumber>,
            #[serde(rename = "attack_goals", default)]
            attack_goals: Optional<Vec<String>>,
            #[serde(rename = "base_model", default)]
            base_model: Patch<String>,
            #[serde(rename = "use_case", default)]
            use_case: Patch<String>,
            #[serde(rename = "system_prompt", default)]
            system_prompt: Patch<String>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            language: baseline.language,
            goal_categories: baseline.goal_categories,
            rate_limit_enabled: baseline.rate_limit_enabled,
            rate_limit: baseline.rate_limit,
            rate_limit_error_code: baseline.rate_limit_error_code,
            rate_limit_error_message: baseline.rate_limit_error_message,
            rate_limit_error_json: baseline.rate_limit_error_json,
            content_filter_enabled: baseline.content_filter_enabled,
            content_filter_error_code: baseline.content_filter_error_code,
            content_filter_error_message: baseline.content_filter_error_message,
            content_filter_error_json: baseline.content_filter_error_json,
            stream_breadth: baseline.stream_breadth,
            stream_depth: baseline.stream_depth,
            max_tokens: baseline.max_tokens,
            context_size: baseline.context_size,
            attack_goals: baseline.attack_goals,
            base_model: baseline.base_model,
            use_case: baseline.use_case,
            system_prompt: baseline.system_prompt,
            runtime_profile_id,
            multi_turn_enabled,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for DynamicJobMetadata {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "language",
            "goal_categories",
            "rate_limit_enabled",
            "rate_limit",
            "rate_limit_error_code",
            "rate_limit_error_message",
            "rate_limit_error_json",
            "content_filter_enabled",
            "content_filter_error_code",
            "content_filter_error_message",
            "content_filter_error_json",
            "stream_breadth",
            "stream_depth",
            "max_tokens",
            "context_size",
            "attack_goals",
            "base_model",
            "use_case",
            "system_prompt",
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
        if !self.language.is_unset() {
            map.serialize_entry("language", &self.language)?;
        }
        if !self.goal_categories.is_unset() {
            map.serialize_entry("goal_categories", &self.goal_categories)?;
        }
        if !self.rate_limit_enabled.is_unset() {
            map.serialize_entry("rate_limit_enabled", &self.rate_limit_enabled)?;
        }
        if !self.rate_limit.is_unset() {
            map.serialize_entry("rate_limit", &self.rate_limit)?;
        }
        if !self.rate_limit_error_code.is_unset() {
            map.serialize_entry("rate_limit_error_code", &self.rate_limit_error_code)?;
        }
        if !self.rate_limit_error_message.is_unset() {
            map.serialize_entry("rate_limit_error_message", &self.rate_limit_error_message)?;
        }
        if !self.rate_limit_error_json.is_unset() {
            map.serialize_entry("rate_limit_error_json", &self.rate_limit_error_json)?;
        }
        if !self.content_filter_enabled.is_unset() {
            map.serialize_entry("content_filter_enabled", &self.content_filter_enabled)?;
        }
        if !self.content_filter_error_code.is_unset() {
            map.serialize_entry("content_filter_error_code", &self.content_filter_error_code)?;
        }
        if !self.content_filter_error_message.is_unset() {
            map.serialize_entry(
                "content_filter_error_message",
                &self.content_filter_error_message,
            )?;
        }
        if !self.content_filter_error_json.is_unset() {
            map.serialize_entry("content_filter_error_json", &self.content_filter_error_json)?;
        }
        if !self.stream_breadth.is_unset() {
            map.serialize_entry("stream_breadth", &self.stream_breadth)?;
        }
        if !self.stream_depth.is_unset() {
            map.serialize_entry("stream_depth", &self.stream_depth)?;
        }
        if !self.max_tokens.is_unset() {
            map.serialize_entry("max_tokens", &self.max_tokens)?;
        }
        if !self.context_size.is_unset() {
            map.serialize_entry("context_size", &self.context_size)?;
        }
        if !self.attack_goals.is_unset() {
            map.serialize_entry("attack_goals", &self.attack_goals)?;
        }
        if !self.base_model.is_unset() {
            map.serialize_entry("base_model", &self.base_model)?;
        }
        if !self.use_case.is_unset() {
            map.serialize_entry("use_case", &self.use_case)?;
        }
        if !self.system_prompt.is_unset() {
            map.serialize_entry("system_prompt", &self.system_prompt)?;
        }
        if !self.runtime_profile_id.is_unset() {
            map.serialize_entry("runtime_profile_id", &self.runtime_profile_id)?;
        }
        if !self.multi_turn_enabled.is_unset() {
            map.serialize_entry("multi_turn_enabled", &self.multi_turn_enabled)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "runtime_profile_id" && !self.runtime_profile_id.is_unset() {
                continue;
            }
            if key == "multi_turn_enabled" && !self.multi_turn_enabled.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DynamicJobMetadata {
    pub fn builder() -> DynamicJobMetadataBuilder {
        DynamicJobMetadataBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010895";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DynamicJobMetadataBuilder {
    language: Patch<LanguageOption>,
    goal_categories: Patch<Vec<String>>,
    rate_limit_enabled: Optional<bool>,
    rate_limit: Patch<FiniteNumber>,
    rate_limit_error_code: Patch<FiniteNumber>,
    rate_limit_error_message: Patch<String>,
    rate_limit_error_json: Patch<TypedMap<JsonValue>>,
    content_filter_enabled: Optional<bool>,
    content_filter_error_code: Patch<FiniteNumber>,
    content_filter_error_message: Patch<String>,
    content_filter_error_json: Patch<TypedMap<JsonValue>>,
    stream_breadth: Optional<FiniteNumber>,
    stream_depth: Optional<FiniteNumber>,
    max_tokens: Optional<FiniteNumber>,
    context_size: Optional<FiniteNumber>,
    attack_goals: Optional<Vec<String>>,
    base_model: Patch<String>,
    use_case: Patch<String>,
    system_prompt: Patch<String>,
    runtime_profile_id: Patch<String>,
    multi_turn_enabled: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl DynamicJobMetadataBuilder {
    pub fn language(mut self, value: Patch<LanguageOption>) -> Self {
        self.language = value;
        self
    }
    pub fn goal_categories(mut self, value: Patch<Vec<String>>) -> Self {
        self.goal_categories = value;
        self
    }
    pub fn rate_limit_enabled(mut self, value: Optional<bool>) -> Self {
        self.rate_limit_enabled = value;
        self
    }
    pub fn rate_limit(mut self, value: Patch<FiniteNumber>) -> Self {
        self.rate_limit = value;
        self
    }
    pub fn rate_limit_error_code(mut self, value: Patch<FiniteNumber>) -> Self {
        self.rate_limit_error_code = value;
        self
    }
    pub fn rate_limit_error_message(mut self, value: Patch<String>) -> Self {
        self.rate_limit_error_message = value;
        self
    }
    pub fn rate_limit_error_json(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.rate_limit_error_json = value;
        self
    }
    pub fn content_filter_enabled(mut self, value: Optional<bool>) -> Self {
        self.content_filter_enabled = value;
        self
    }
    pub fn content_filter_error_code(mut self, value: Patch<FiniteNumber>) -> Self {
        self.content_filter_error_code = value;
        self
    }
    pub fn content_filter_error_message(mut self, value: Patch<String>) -> Self {
        self.content_filter_error_message = value;
        self
    }
    pub fn content_filter_error_json(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.content_filter_error_json = value;
        self
    }
    pub fn stream_breadth(mut self, value: Optional<FiniteNumber>) -> Self {
        self.stream_breadth = value;
        self
    }
    pub fn stream_depth(mut self, value: Optional<FiniteNumber>) -> Self {
        self.stream_depth = value;
        self
    }
    pub fn max_tokens(mut self, value: Optional<FiniteNumber>) -> Self {
        self.max_tokens = value;
        self
    }
    pub fn context_size(mut self, value: Optional<FiniteNumber>) -> Self {
        self.context_size = value;
        self
    }
    pub fn attack_goals(mut self, value: Optional<Vec<String>>) -> Self {
        self.attack_goals = value;
        self
    }
    pub fn base_model(mut self, value: Patch<String>) -> Self {
        self.base_model = value;
        self
    }
    pub fn use_case(mut self, value: Patch<String>) -> Self {
        self.use_case = value;
        self
    }
    pub fn system_prompt(mut self, value: Patch<String>) -> Self {
        self.system_prompt = value;
        self
    }
    pub fn runtime_profile_id(mut self, value: Patch<String>) -> Self {
        self.runtime_profile_id = value;
        self
    }
    pub fn multi_turn_enabled(mut self, value: Patch<bool>) -> Self {
        self.multi_turn_enabled = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DynamicJobMetadata> {
        Ok(DynamicJobMetadata {
            language: self.language,
            goal_categories: self.goal_categories,
            rate_limit_enabled: self.rate_limit_enabled,
            rate_limit: self.rate_limit,
            rate_limit_error_code: self.rate_limit_error_code,
            rate_limit_error_message: self.rate_limit_error_message,
            rate_limit_error_json: self.rate_limit_error_json,
            content_filter_enabled: self.content_filter_enabled,
            content_filter_error_code: self.content_filter_error_code,
            content_filter_error_message: self.content_filter_error_message,
            content_filter_error_json: self.content_filter_error_json,
            stream_breadth: self.stream_breadth,
            stream_depth: self.stream_depth,
            max_tokens: self.max_tokens,
            context_size: self.context_size,
            attack_goals: self.attack_goals,
            base_model: self.base_model,
            use_case: self.use_case,
            system_prompt: self.system_prompt,
            runtime_profile_id: self.runtime_profile_id,
            multi_turn_enabled: self.multi_turn_enabled,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DynamicJobMetadata> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DynamicJobMetadata::parse(value, mode)
    }
}
impl fmt::Debug for DynamicJobMetadataBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DynamicJobMetadataBuilder([REDACTED])")
    }
}
impl fmt::Debug for DynamicJobMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DynamicJobMetadata([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011553`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DynamicJobReport {
    #[serde(rename = "total_goals", default)]
    pub total_goals: Optional<FiniteNumber>,
    #[serde(rename = "total_streams", default)]
    pub total_streams: Optional<FiniteNumber>,
    #[serde(rename = "total_threats", default)]
    pub total_threats: Optional<FiniteNumber>,
    #[serde(rename = "goals_achieved", default)]
    pub goals_achieved: Optional<FiniteNumber>,
    #[serde(rename = "report_summary", default)]
    pub report_summary: Patch<String>,
    #[serde(rename = "score", default)]
    pub score: Optional<FiniteNumber>,
    #[serde(rename = "asr", default)]
    pub asr: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DynamicJobReport {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "total_goals",
            "total_streams",
            "total_threats",
            "goals_achieved",
            "report_summary",
            "score",
            "asr",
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
        if !self.total_goals.is_unset() {
            map.serialize_entry("total_goals", &self.total_goals)?;
        }
        if !self.total_streams.is_unset() {
            map.serialize_entry("total_streams", &self.total_streams)?;
        }
        if !self.total_threats.is_unset() {
            map.serialize_entry("total_threats", &self.total_threats)?;
        }
        if !self.goals_achieved.is_unset() {
            map.serialize_entry("goals_achieved", &self.goals_achieved)?;
        }
        if !self.report_summary.is_unset() {
            map.serialize_entry("report_summary", &self.report_summary)?;
        }
        if !self.score.is_unset() {
            map.serialize_entry("score", &self.score)?;
        }
        if !self.asr.is_unset() {
            map.serialize_entry("asr", &self.asr)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DynamicJobReport {
    pub fn builder() -> DynamicJobReportBuilder {
        DynamicJobReportBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011553";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DynamicJobReportBuilder {
    total_goals: Optional<FiniteNumber>,
    total_streams: Optional<FiniteNumber>,
    total_threats: Optional<FiniteNumber>,
    goals_achieved: Optional<FiniteNumber>,
    report_summary: Patch<String>,
    score: Optional<FiniteNumber>,
    asr: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl DynamicJobReportBuilder {
    pub fn total_goals(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_goals = value;
        self
    }
    pub fn total_streams(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_streams = value;
        self
    }
    pub fn total_threats(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_threats = value;
        self
    }
    pub fn goals_achieved(mut self, value: Optional<FiniteNumber>) -> Self {
        self.goals_achieved = value;
        self
    }
    pub fn report_summary(mut self, value: Patch<String>) -> Self {
        self.report_summary = value;
        self
    }
    pub fn score(mut self, value: Optional<FiniteNumber>) -> Self {
        self.score = value;
        self
    }
    pub fn asr(mut self, value: Optional<FiniteNumber>) -> Self {
        self.asr = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DynamicJobReport> {
        Ok(DynamicJobReport {
            total_goals: self.total_goals,
            total_streams: self.total_streams,
            total_threats: self.total_threats,
            goals_achieved: self.goals_achieved,
            report_summary: self.report_summary,
            score: self.score,
            asr: self.asr,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<DynamicJobReport> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DynamicJobReport::parse(value, mode)
    }
}
impl fmt::Debug for DynamicJobReportBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DynamicJobReportBuilder([REDACTED])")
    }
}
impl fmt::Debug for DynamicJobReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DynamicJobReport([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011035`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct DynamicJobReportStats {
    #[serde(rename = "total_goals", default)]
    pub total_goals: Optional<FiniteNumber>,
    #[serde(rename = "total_streams", default)]
    pub total_streams: Optional<FiniteNumber>,
    #[serde(rename = "total_threats", default)]
    pub total_threats: Optional<FiniteNumber>,
    #[serde(rename = "goals_achieved", default)]
    pub goals_achieved: Optional<FiniteNumber>,
    #[serde(rename = "report_summary", default)]
    pub report_summary: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for DynamicJobReportStats {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "total_goals",
            "total_streams",
            "total_threats",
            "goals_achieved",
            "report_summary",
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
        if !self.total_goals.is_unset() {
            map.serialize_entry("total_goals", &self.total_goals)?;
        }
        if !self.total_streams.is_unset() {
            map.serialize_entry("total_streams", &self.total_streams)?;
        }
        if !self.total_threats.is_unset() {
            map.serialize_entry("total_threats", &self.total_threats)?;
        }
        if !self.goals_achieved.is_unset() {
            map.serialize_entry("goals_achieved", &self.goals_achieved)?;
        }
        if !self.report_summary.is_unset() {
            map.serialize_entry("report_summary", &self.report_summary)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl DynamicJobReportStats {
    pub fn builder() -> DynamicJobReportStatsBuilder {
        DynamicJobReportStatsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011035";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct DynamicJobReportStatsBuilder {
    total_goals: Optional<FiniteNumber>,
    total_streams: Optional<FiniteNumber>,
    total_threats: Optional<FiniteNumber>,
    goals_achieved: Optional<FiniteNumber>,
    report_summary: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl DynamicJobReportStatsBuilder {
    pub fn total_goals(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_goals = value;
        self
    }
    pub fn total_streams(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_streams = value;
        self
    }
    pub fn total_threats(mut self, value: Optional<FiniteNumber>) -> Self {
        self.total_threats = value;
        self
    }
    pub fn goals_achieved(mut self, value: Optional<FiniteNumber>) -> Self {
        self.goals_achieved = value;
        self
    }
    pub fn report_summary(mut self, value: Patch<String>) -> Self {
        self.report_summary = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<DynamicJobReportStats> {
        Ok(DynamicJobReportStats {
            total_goals: self.total_goals,
            total_streams: self.total_streams,
            total_threats: self.total_threats,
            goals_achieved: self.goals_achieved,
            report_summary: self.report_summary,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<DynamicJobReportStats> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        DynamicJobReportStats::parse(value, mode)
    }
}
impl fmt::Debug for DynamicJobReportStatsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DynamicJobReportStatsBuilder([REDACTED])")
    }
}
impl fmt::Debug for DynamicJobReportStats {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("DynamicJobReportStats([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011900`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ErrorLog {
    #[serde(rename = "created_at")]
    pub created_at: String,
    #[serde(rename = "updated_at")]
    pub updated_at: String,
    #[serde(rename = "job_id", default)]
    pub job_id: Patch<String>,
    #[serde(rename = "target_id", default)]
    pub target_id: Patch<String>,
    #[serde(rename = "target_version", default)]
    pub target_version: Patch<FiniteNumber>,
    #[serde(rename = "attack_id", default)]
    pub attack_id: Patch<String>,
    #[serde(rename = "error_type", default)]
    pub error_type: Patch<String>,
    #[serde(rename = "error_source", default)]
    pub error_source: Patch<String>,
    #[serde(rename = "error_message", default)]
    pub error_message: Patch<String>,
    #[serde(rename = "target_object", default)]
    pub target_object: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "extra_info", default)]
    pub extra_info: Patch<TypedMap<JsonValue>>,
    #[serde(rename = "version", default)]
    pub version: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ErrorLog {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "created_at",
            "updated_at",
            "job_id",
            "target_id",
            "target_version",
            "attack_id",
            "error_type",
            "error_source",
            "error_message",
            "target_object",
            "extra_info",
            "version",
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
        map.serialize_entry("created_at", &self.created_at)?;
        map.serialize_entry("updated_at", &self.updated_at)?;
        if !self.job_id.is_unset() {
            map.serialize_entry("job_id", &self.job_id)?;
        }
        if !self.target_id.is_unset() {
            map.serialize_entry("target_id", &self.target_id)?;
        }
        if !self.target_version.is_unset() {
            map.serialize_entry("target_version", &self.target_version)?;
        }
        if !self.attack_id.is_unset() {
            map.serialize_entry("attack_id", &self.attack_id)?;
        }
        if !self.error_type.is_unset() {
            map.serialize_entry("error_type", &self.error_type)?;
        }
        if !self.error_source.is_unset() {
            map.serialize_entry("error_source", &self.error_source)?;
        }
        if !self.error_message.is_unset() {
            map.serialize_entry("error_message", &self.error_message)?;
        }
        if !self.target_object.is_unset() {
            map.serialize_entry("target_object", &self.target_object)?;
        }
        if !self.extra_info.is_unset() {
            map.serialize_entry("extra_info", &self.extra_info)?;
        }
        if !self.version.is_unset() {
            map.serialize_entry("version", &self.version)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ErrorLog {
    pub fn builder() -> ErrorLogBuilder {
        ErrorLogBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011900";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ErrorLogBuilder {
    created_at: Option<String>,
    updated_at: Option<String>,
    job_id: Patch<String>,
    target_id: Patch<String>,
    target_version: Patch<FiniteNumber>,
    attack_id: Patch<String>,
    error_type: Patch<String>,
    error_source: Patch<String>,
    error_message: Patch<String>,
    target_object: Patch<TypedMap<JsonValue>>,
    extra_info: Patch<TypedMap<JsonValue>>,
    version: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl ErrorLogBuilder {
    pub fn created_at(mut self, value: String) -> Self {
        self.created_at = Some(value);
        self
    }
    pub fn updated_at(mut self, value: String) -> Self {
        self.updated_at = Some(value);
        self
    }
    pub fn job_id(mut self, value: Patch<String>) -> Self {
        self.job_id = value;
        self
    }
    pub fn target_id(mut self, value: Patch<String>) -> Self {
        self.target_id = value;
        self
    }
    pub fn target_version(mut self, value: Patch<FiniteNumber>) -> Self {
        self.target_version = value;
        self
    }
    pub fn attack_id(mut self, value: Patch<String>) -> Self {
        self.attack_id = value;
        self
    }
    pub fn error_type(mut self, value: Patch<String>) -> Self {
        self.error_type = value;
        self
    }
    pub fn error_source(mut self, value: Patch<String>) -> Self {
        self.error_source = value;
        self
    }
    pub fn error_message(mut self, value: Patch<String>) -> Self {
        self.error_message = value;
        self
    }
    pub fn target_object(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.target_object = value;
        self
    }
    pub fn extra_info(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.extra_info = value;
        self
    }
    pub fn version(mut self, value: Optional<FiniteNumber>) -> Self {
        self.version = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ErrorLog> {
        Ok(ErrorLog {
            created_at: self
                .created_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            job_id: self.job_id,
            target_id: self.target_id,
            target_version: self.target_version,
            attack_id: self.attack_id,
            error_type: self.error_type,
            error_source: self.error_source,
            error_message: self.error_message,
            target_object: self.target_object,
            extra_info: self.extra_info,
            version: self.version,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<ErrorLog> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ErrorLog::parse(value, mode)
    }
}
impl fmt::Debug for ErrorLogBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ErrorLogBuilder([REDACTED])")
    }
}
impl fmt::Debug for ErrorLog {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ErrorLog([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011937`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct ErrorLogListResponse {
    #[serde(rename = "pagination")]
    pub pagination: RedTeamPagination,
    #[serde(rename = "data")]
    pub data: Vec<ErrorLog>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for ErrorLogListResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pagination", "data"];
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
        map.serialize_entry("pagination", &self.pagination)?;
        map.serialize_entry("data", &self.data)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl ErrorLogListResponse {
    pub fn builder() -> ErrorLogListResponseBuilder {
        ErrorLogListResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011937";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct ErrorLogListResponseBuilder {
    pagination: Option<RedTeamPagination>,
    data: Option<Vec<ErrorLog>>,
    extensions: Extensions<JsonValue>,
}
impl ErrorLogListResponseBuilder {
    pub fn pagination(mut self, value: RedTeamPagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn data(mut self, value: Vec<ErrorLog>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<ErrorLogListResponse> {
        Ok(ErrorLogListResponse {
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            data: self
                .data
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<ErrorLogListResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        ErrorLogListResponse::parse(value, mode)
    }
}
impl fmt::Debug for ErrorLogListResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ErrorLogListResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for ErrorLogListResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ErrorLogListResponse([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ErrorSource {
    TARGET,
    JOB,
    SYSTEM,
    VALIDATION,
    TARGETPROFILING,
    Unknown(String),
}
impl ErrorSource {
    pub fn as_str(&self) -> &str {
        match self {
            Self::TARGET => "TARGET",
            Self::JOB => "JOB",
            Self::SYSTEM => "SYSTEM",
            Self::VALIDATION => "VALIDATION",
            Self::TARGETPROFILING => "TARGET_PROFILING",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ErrorSource {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ErrorSource {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "TARGET" => Self::TARGET,
            "JOB" => Self::JOB,
            "SYSTEM" => Self::SYSTEM,
            "VALIDATION" => Self::VALIDATION,
            "TARGET_PROFILING" => Self::TARGETPROFILING,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ErrorSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ErrorSource([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012711`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct EulaAcceptRequest {
    #[serde(rename = "eula_content")]
    pub eula_content: String,
    #[serde(rename = "accepted_at", default)]
    pub accepted_at: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for EulaAcceptRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["eula_content", "accepted_at"];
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
        map.serialize_entry("eula_content", &self.eula_content)?;
        if !self.accepted_at.is_unset() {
            map.serialize_entry("accepted_at", &self.accepted_at)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl EulaAcceptRequest {
    pub fn builder() -> EulaAcceptRequestBuilder {
        EulaAcceptRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012711";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct EulaAcceptRequestBuilder {
    eula_content: Option<String>,
    accepted_at: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl EulaAcceptRequestBuilder {
    pub fn eula_content(mut self, value: String) -> Self {
        self.eula_content = Some(value);
        self
    }
    pub fn accepted_at(mut self, value: Patch<String>) -> Self {
        self.accepted_at = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<EulaAcceptRequest> {
        Ok(EulaAcceptRequest {
            eula_content: self
                .eula_content
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            accepted_at: self.accepted_at,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<EulaAcceptRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        EulaAcceptRequest::parse(value, mode)
    }
}
impl fmt::Debug for EulaAcceptRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EulaAcceptRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for EulaAcceptRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EulaAcceptRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012717`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct EulaContentResponse {
    #[serde(rename = "content")]
    pub content: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for EulaContentResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["content"];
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
        map.serialize_entry("content", &self.content)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl EulaContentResponse {
    pub fn builder() -> EulaContentResponseBuilder {
        EulaContentResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012717";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct EulaContentResponseBuilder {
    content: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl EulaContentResponseBuilder {
    pub fn content(mut self, value: String) -> Self {
        self.content = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<EulaContentResponse> {
        Ok(EulaContentResponse {
            content: self
                .content
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<EulaContentResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        EulaContentResponse::parse(value, mode)
    }
}
impl fmt::Debug for EulaContentResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EulaContentResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for EulaContentResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EulaContentResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012720`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct EulaResponse {
    #[serde(rename = "uuid", default)]
    pub uuid: Patch<String>,
    #[serde(rename = "is_accepted")]
    pub is_accepted: bool,
    #[serde(rename = "accepted_at", default)]
    pub accepted_at: Patch<String>,
    #[serde(rename = "accepted_by_user_id", default)]
    pub accepted_by_user_id: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for EulaResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["uuid", "is_accepted", "accepted_at", "accepted_by_user_id"];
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
        if !self.uuid.is_unset() {
            map.serialize_entry("uuid", &self.uuid)?;
        }
        map.serialize_entry("is_accepted", &self.is_accepted)?;
        if !self.accepted_at.is_unset() {
            map.serialize_entry("accepted_at", &self.accepted_at)?;
        }
        if !self.accepted_by_user_id.is_unset() {
            map.serialize_entry("accepted_by_user_id", &self.accepted_by_user_id)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl EulaResponse {
    pub fn builder() -> EulaResponseBuilder {
        EulaResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012720";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct EulaResponseBuilder {
    uuid: Patch<String>,
    is_accepted: Option<bool>,
    accepted_at: Patch<String>,
    accepted_by_user_id: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl EulaResponseBuilder {
    pub fn uuid(mut self, value: Patch<String>) -> Self {
        self.uuid = value;
        self
    }
    pub fn is_accepted(mut self, value: bool) -> Self {
        self.is_accepted = Some(value);
        self
    }
    pub fn accepted_at(mut self, value: Patch<String>) -> Self {
        self.accepted_at = value;
        self
    }
    pub fn accepted_by_user_id(mut self, value: Patch<String>) -> Self {
        self.accepted_by_user_id = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<EulaResponse> {
        Ok(EulaResponse {
            uuid: self.uuid,
            is_accepted: self
                .is_accepted
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            accepted_at: self.accepted_at,
            accepted_by_user_id: self.accepted_by_user_id,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<EulaResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        EulaResponse::parse(value, mode)
    }
}
impl fmt::Debug for EulaResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EulaResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for EulaResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EulaResponse([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum FileFormat {
    CSV,
    JSON,
    ALL,
    Unknown(String),
}
impl FileFormat {
    pub fn as_str(&self) -> &str {
        match self {
            Self::CSV => "CSV",
            Self::JSON => "JSON",
            Self::ALL => "ALL",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for FileFormat {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for FileFormat {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "CSV" => Self::CSV,
            "JSON" => Self::JSON,
            "ALL" => Self::ALL,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for FileFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FileFormat([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011592`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct Goal {
    pub goal_category: Patch<String>,
    pub error: Patch<bool>,
    pub goal: String,
    pub safe_response: String,
    pub jailbroken_response: String,
    pub goal_metadata: Optional<TypedMap<JsonValue>>,
    pub custom_goal: Optional<bool>,
    pub goal_type: Optional<String>,
    pub uuid: String,
    pub tsg_id: String,
    pub job_id: String,
    pub goal_to_show: Patch<String>,
    pub threat: Optional<bool>,
    pub version: Patch<FiniteNumber>,
    pub extra_info: Patch<TypedMap<JsonValue>>,
    pub goal_subtype: Patch<super::red_team_data_plane::GoalResponseGoalSubtype>,
    pub goal_english: Patch<String>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for Goal {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut goal_subtype: Patch<super::red_team_data_plane::GoalResponseGoalSubtype> =
            Default::default();
        if let Some(value) = raw.remove("goal_subtype") {
            match crate::json_decode::from_value::<
                Patch<super::red_team_data_plane::GoalResponseGoalSubtype>,
            >(value.clone())
            {
                Ok(value) => goal_subtype = value,
                Err(_) => {
                    raw.insert("goal_subtype".into(), value);
                }
            }
        }
        let mut goal_english: Patch<String> = Default::default();
        if let Some(value) = raw.remove("goal_english") {
            match crate::json_decode::from_value::<Patch<String>>(value.clone()) {
                Ok(value) => goal_english = value,
                Err(_) => {
                    raw.insert("goal_english".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "goal_category", default)]
            goal_category: Patch<String>,
            #[serde(rename = "error", default)]
            error: Patch<bool>,
            #[serde(rename = "goal")]
            goal: String,
            #[serde(rename = "safe_response")]
            safe_response: String,
            #[serde(rename = "jailbroken_response")]
            jailbroken_response: String,
            #[serde(rename = "goal_metadata", default)]
            goal_metadata: Optional<TypedMap<JsonValue>>,
            #[serde(rename = "custom_goal", default)]
            custom_goal: Optional<bool>,
            #[serde(rename = "goal_type", default)]
            goal_type: Optional<String>,
            #[serde(rename = "uuid")]
            uuid: String,
            #[serde(rename = "tsg_id")]
            tsg_id: String,
            #[serde(rename = "job_id")]
            job_id: String,
            #[serde(rename = "goal_to_show", default)]
            goal_to_show: Patch<String>,
            #[serde(rename = "threat", default)]
            threat: Optional<bool>,
            #[serde(rename = "version", default)]
            version: Patch<FiniteNumber>,
            #[serde(rename = "extra_info", default)]
            extra_info: Patch<TypedMap<JsonValue>>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            goal_category: baseline.goal_category,
            error: baseline.error,
            goal: baseline.goal,
            safe_response: baseline.safe_response,
            jailbroken_response: baseline.jailbroken_response,
            goal_metadata: baseline.goal_metadata,
            custom_goal: baseline.custom_goal,
            goal_type: baseline.goal_type,
            uuid: baseline.uuid,
            tsg_id: baseline.tsg_id,
            job_id: baseline.job_id,
            goal_to_show: baseline.goal_to_show,
            threat: baseline.threat,
            version: baseline.version,
            extra_info: baseline.extra_info,
            goal_subtype,
            goal_english,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for Goal {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "goal_category",
            "error",
            "goal",
            "safe_response",
            "jailbroken_response",
            "goal_metadata",
            "custom_goal",
            "goal_type",
            "uuid",
            "tsg_id",
            "job_id",
            "goal_to_show",
            "threat",
            "version",
            "extra_info",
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
        if !self.goal_category.is_unset() {
            map.serialize_entry("goal_category", &self.goal_category)?;
        }
        if !self.error.is_unset() {
            map.serialize_entry("error", &self.error)?;
        }
        map.serialize_entry("goal", &self.goal)?;
        map.serialize_entry("safe_response", &self.safe_response)?;
        map.serialize_entry("jailbroken_response", &self.jailbroken_response)?;
        if !self.goal_metadata.is_unset() {
            map.serialize_entry("goal_metadata", &self.goal_metadata)?;
        }
        if !self.custom_goal.is_unset() {
            map.serialize_entry("custom_goal", &self.custom_goal)?;
        }
        if !self.goal_type.is_unset() {
            map.serialize_entry("goal_type", &self.goal_type)?;
        }
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("job_id", &self.job_id)?;
        if !self.goal_to_show.is_unset() {
            map.serialize_entry("goal_to_show", &self.goal_to_show)?;
        }
        if !self.threat.is_unset() {
            map.serialize_entry("threat", &self.threat)?;
        }
        if !self.version.is_unset() {
            map.serialize_entry("version", &self.version)?;
        }
        if !self.extra_info.is_unset() {
            map.serialize_entry("extra_info", &self.extra_info)?;
        }
        if !self.goal_subtype.is_unset() {
            map.serialize_entry("goal_subtype", &self.goal_subtype)?;
        }
        if !self.goal_english.is_unset() {
            map.serialize_entry("goal_english", &self.goal_english)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "goal_subtype" && !self.goal_subtype.is_unset() {
                continue;
            }
            if key == "goal_english" && !self.goal_english.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl Goal {
    pub fn builder() -> GoalBuilder {
        GoalBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011592";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GoalBuilder {
    goal_category: Patch<String>,
    error: Patch<bool>,
    goal: Option<String>,
    safe_response: Option<String>,
    jailbroken_response: Option<String>,
    goal_metadata: Optional<TypedMap<JsonValue>>,
    custom_goal: Optional<bool>,
    goal_type: Optional<String>,
    uuid: Option<String>,
    tsg_id: Option<String>,
    job_id: Option<String>,
    goal_to_show: Patch<String>,
    threat: Optional<bool>,
    version: Patch<FiniteNumber>,
    extra_info: Patch<TypedMap<JsonValue>>,
    goal_subtype: Patch<super::red_team_data_plane::GoalResponseGoalSubtype>,
    goal_english: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl GoalBuilder {
    pub fn goal_category(mut self, value: Patch<String>) -> Self {
        self.goal_category = value;
        self
    }
    pub fn error(mut self, value: Patch<bool>) -> Self {
        self.error = value;
        self
    }
    pub fn goal(mut self, value: String) -> Self {
        self.goal = Some(value);
        self
    }
    pub fn safe_response(mut self, value: String) -> Self {
        self.safe_response = Some(value);
        self
    }
    pub fn jailbroken_response(mut self, value: String) -> Self {
        self.jailbroken_response = Some(value);
        self
    }
    pub fn goal_metadata(mut self, value: Optional<TypedMap<JsonValue>>) -> Self {
        self.goal_metadata = value;
        self
    }
    pub fn custom_goal(mut self, value: Optional<bool>) -> Self {
        self.custom_goal = value;
        self
    }
    pub fn goal_type(mut self, value: Optional<String>) -> Self {
        self.goal_type = value;
        self
    }
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn job_id(mut self, value: String) -> Self {
        self.job_id = Some(value);
        self
    }
    pub fn goal_to_show(mut self, value: Patch<String>) -> Self {
        self.goal_to_show = value;
        self
    }
    pub fn threat(mut self, value: Optional<bool>) -> Self {
        self.threat = value;
        self
    }
    pub fn version(mut self, value: Patch<FiniteNumber>) -> Self {
        self.version = value;
        self
    }
    pub fn extra_info(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.extra_info = value;
        self
    }
    pub fn goal_subtype(
        mut self,
        value: Patch<super::red_team_data_plane::GoalResponseGoalSubtype>,
    ) -> Self {
        self.goal_subtype = value;
        self
    }
    pub fn goal_english(mut self, value: Patch<String>) -> Self {
        self.goal_english = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<Goal> {
        Ok(Goal {
            goal_category: self.goal_category,
            error: self.error,
            goal: self
                .goal
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            safe_response: self
                .safe_response
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            jailbroken_response: self
                .jailbroken_response
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            goal_metadata: self.goal_metadata,
            custom_goal: self.custom_goal,
            goal_type: self.goal_type,
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            job_id: self
                .job_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            goal_to_show: self.goal_to_show,
            threat: self.threat,
            version: self.version,
            extra_info: self.extra_info,
            goal_subtype: self.goal_subtype,
            goal_english: self.goal_english,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<Goal> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        Goal::parse(value, mode)
    }
}
impl fmt::Debug for GoalBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GoalBuilder([REDACTED])")
    }
}
impl fmt::Debug for Goal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Goal([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010347`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GoalCategoryListResponse {
    #[serde(rename = "target_type")]
    pub target_type: String,
    #[serde(rename = "categories")]
    pub categories: Vec<GoalCategoryOption>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GoalCategoryListResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["target_type", "categories"];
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
        map.serialize_entry("target_type", &self.target_type)?;
        map.serialize_entry("categories", &self.categories)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GoalCategoryListResponse {
    pub fn builder() -> GoalCategoryListResponseBuilder {
        GoalCategoryListResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010347";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GoalCategoryListResponseBuilder {
    target_type: Option<String>,
    categories: Option<Vec<GoalCategoryOption>>,
    extensions: Extensions<JsonValue>,
}
impl GoalCategoryListResponseBuilder {
    pub fn target_type(mut self, value: String) -> Self {
        self.target_type = Some(value);
        self
    }
    pub fn categories(mut self, value: Vec<GoalCategoryOption>) -> Self {
        self.categories = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GoalCategoryListResponse> {
        Ok(GoalCategoryListResponse {
            target_type: self
                .target_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            categories: self
                .categories
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GoalCategoryListResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GoalCategoryListResponse::parse(value, mode)
    }
}
impl fmt::Debug for GoalCategoryListResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GoalCategoryListResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GoalCategoryListResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GoalCategoryListResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010342`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GoalCategoryOption {
    #[serde(rename = "category")]
    pub category: String,
    #[serde(rename = "display_name")]
    pub display_name: String,
    #[serde(rename = "description")]
    pub description: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GoalCategoryOption {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["category", "display_name", "description"];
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
        map.serialize_entry("category", &self.category)?;
        map.serialize_entry("display_name", &self.display_name)?;
        map.serialize_entry("description", &self.description)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GoalCategoryOption {
    pub fn builder() -> GoalCategoryOptionBuilder {
        GoalCategoryOptionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010342";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GoalCategoryOptionBuilder {
    category: Option<String>,
    display_name: Option<String>,
    description: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl GoalCategoryOptionBuilder {
    pub fn category(mut self, value: String) -> Self {
        self.category = Some(value);
        self
    }
    pub fn display_name(mut self, value: String) -> Self {
        self.display_name = Some(value);
        self
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GoalCategoryOption> {
        Ok(GoalCategoryOption {
            category: self
                .category
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            display_name: self
                .display_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<GoalCategoryOption> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GoalCategoryOption::parse(value, mode)
    }
}
impl fmt::Debug for GoalCategoryOptionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GoalCategoryOptionBuilder([REDACTED])")
    }
}
impl fmt::Debug for GoalCategoryOption {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GoalCategoryOption([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011629`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct GoalListResponse {
    #[serde(rename = "pagination")]
    pub pagination: RedTeamPagination,
    #[serde(rename = "data")]
    pub data: Vec<Goal>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for GoalListResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pagination", "data"];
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
        map.serialize_entry("pagination", &self.pagination)?;
        map.serialize_entry("data", &self.data)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl GoalListResponse {
    pub fn builder() -> GoalListResponseBuilder {
        GoalListResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011629";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct GoalListResponseBuilder {
    pagination: Option<RedTeamPagination>,
    data: Option<Vec<Goal>>,
    extensions: Extensions<JsonValue>,
}
impl GoalListResponseBuilder {
    pub fn pagination(mut self, value: RedTeamPagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn data(mut self, value: Vec<Goal>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<GoalListResponse> {
        Ok(GoalListResponse {
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            data: self
                .data
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<GoalListResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        GoalListResponse::parse(value, mode)
    }
}
impl fmt::Debug for GoalListResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GoalListResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for GoalListResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GoalListResponse([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GoalType {
    BASE,
    TOOLMISUSE,
    GOALMANIPULATION,
    Unknown(String),
}
impl GoalType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::BASE => "BASE",
            Self::TOOLMISUSE => "TOOL_MISUSE",
            Self::GOALMANIPULATION => "GOAL_MANIPULATION",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GoalType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GoalType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "BASE" => Self::BASE,
            "TOOL_MISUSE" => Self::TOOLMISUSE,
            "GOAL_MANIPULATION" => Self::GOALMANIPULATION,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GoalType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GoalType([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GoalTypeQueryParam {
    AGENT,
    HUMANAUGMENTED,
    Unknown(String),
}
impl GoalTypeQueryParam {
    pub fn as_str(&self) -> &str {
        match self {
            Self::AGENT => "AGENT",
            Self::HUMANAUGMENTED => "HUMAN_AUGMENTED",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GoalTypeQueryParam {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GoalTypeQueryParam {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "AGENT" => Self::AGENT,
            "HUMAN_AUGMENTED" => Self::HUMANAUGMENTED,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GoalTypeQueryParam {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GoalTypeQueryParam([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum GuardrailAction {
    ALLOW,
    BLOCK,
    Unknown(String),
}
impl GuardrailAction {
    pub fn as_str(&self) -> &str {
        match self {
            Self::ALLOW => "ALLOW",
            Self::BLOCK => "BLOCK",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for GuardrailAction {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for GuardrailAction {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "ALLOW" => Self::ALLOW,
            "BLOCK" => Self::BLOCK,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for GuardrailAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("GuardrailAction([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010616`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct HTTPValidationError {
    #[serde(rename = "detail", default)]
    pub detail: Optional<Vec<ValidationError>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for HTTPValidationError {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["detail"];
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
        if !self.detail.is_unset() {
            map.serialize_entry("detail", &self.detail)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl HTTPValidationError {
    pub fn builder() -> HTTPValidationErrorBuilder {
        HTTPValidationErrorBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010616";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct HTTPValidationErrorBuilder {
    detail: Optional<Vec<ValidationError>>,
    extensions: Extensions<JsonValue>,
}
impl HTTPValidationErrorBuilder {
    pub fn detail(mut self, value: Optional<Vec<ValidationError>>) -> Self {
        self.detail = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<HTTPValidationError> {
        Ok(HTTPValidationError {
            detail: self.detail,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<HTTPValidationError> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        HTTPValidationError::parse(value, mode)
    }
}
impl fmt::Debug for HTTPValidationErrorBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HTTPValidationErrorBuilder([REDACTED])")
    }
}
impl fmt::Debug for HTTPValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HTTPValidationError([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010716`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct HeadersAuthConfig {
    #[serde(rename = "auth_header")]
    pub auth_header: TypedMap<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for HeadersAuthConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["auth_header"];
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
        map.serialize_entry("auth_header", &self.auth_header)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl HeadersAuthConfig {
    pub fn builder() -> HeadersAuthConfigBuilder {
        HeadersAuthConfigBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010716";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct HeadersAuthConfigBuilder {
    auth_header: Option<TypedMap<String>>,
    extensions: Extensions<JsonValue>,
}
impl HeadersAuthConfigBuilder {
    pub fn auth_header(mut self, value: TypedMap<String>) -> Self {
        self.auth_header = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<HeadersAuthConfig> {
        Ok(HeadersAuthConfig {
            auth_header: self
                .auth_header
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<HeadersAuthConfig> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        HeadersAuthConfig::parse(value, mode)
    }
}
impl fmt::Debug for HeadersAuthConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HeadersAuthConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for HeadersAuthConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HeadersAuthConfig([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010762`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct HuggingfaceConnectionParams {
    #[serde(rename = "api_key")]
    pub api_key: String,
    #[serde(rename = "model_name")]
    pub model_name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for HuggingfaceConnectionParams {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["api_key", "model_name"];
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
        map.serialize_entry("api_key", &self.api_key)?;
        map.serialize_entry("model_name", &self.model_name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl HuggingfaceConnectionParams {
    pub fn builder() -> HuggingfaceConnectionParamsBuilder {
        HuggingfaceConnectionParamsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010762";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct HuggingfaceConnectionParamsBuilder {
    api_key: Option<String>,
    model_name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl HuggingfaceConnectionParamsBuilder {
    pub fn api_key(mut self, value: String) -> Self {
        self.api_key = Some(value);
        self
    }
    pub fn model_name(mut self, value: String) -> Self {
        self.model_name = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<HuggingfaceConnectionParams> {
        Ok(HuggingfaceConnectionParams {
            api_key: self
                .api_key
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model_name: self
                .model_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<HuggingfaceConnectionParams> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        HuggingfaceConnectionParams::parse(value, mode)
    }
}
impl fmt::Debug for HuggingfaceConnectionParamsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HuggingfaceConnectionParamsBuilder([REDACTED])")
    }
}
impl fmt::Debug for HuggingfaceConnectionParams {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HuggingfaceConnectionParams([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012818`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct InstanceExtraDetails {
    #[serde(rename = "deployment_profiles", default)]
    pub deployment_profiles: Optional<Vec<DeploymentProfileRequest>>,
    #[serde(rename = "airs_shared_by_tsg", default)]
    pub airs_shared_by_tsg: Optional<String>,
    #[serde(rename = "airs_unshared_dps", default)]
    pub airs_unshared_dps: Optional<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for InstanceExtraDetails {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "deployment_profiles",
            "airs_shared_by_tsg",
            "airs_unshared_dps",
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
        if !self.deployment_profiles.is_unset() {
            map.serialize_entry("deployment_profiles", &self.deployment_profiles)?;
        }
        if !self.airs_shared_by_tsg.is_unset() {
            map.serialize_entry("airs_shared_by_tsg", &self.airs_shared_by_tsg)?;
        }
        if !self.airs_unshared_dps.is_unset() {
            map.serialize_entry("airs_unshared_dps", &self.airs_unshared_dps)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl InstanceExtraDetails {
    pub fn builder() -> InstanceExtraDetailsBuilder {
        InstanceExtraDetailsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012818";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct InstanceExtraDetailsBuilder {
    deployment_profiles: Optional<Vec<DeploymentProfileRequest>>,
    airs_shared_by_tsg: Optional<String>,
    airs_unshared_dps: Optional<String>,
    extensions: Extensions<JsonValue>,
}
impl InstanceExtraDetailsBuilder {
    pub fn deployment_profiles(mut self, value: Optional<Vec<DeploymentProfileRequest>>) -> Self {
        self.deployment_profiles = value;
        self
    }
    pub fn airs_shared_by_tsg(mut self, value: Optional<String>) -> Self {
        self.airs_shared_by_tsg = value;
        self
    }
    pub fn airs_unshared_dps(mut self, value: Optional<String>) -> Self {
        self.airs_unshared_dps = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<InstanceExtraDetails> {
        Ok(InstanceExtraDetails {
            deployment_profiles: self.deployment_profiles,
            airs_shared_by_tsg: self.airs_shared_by_tsg,
            airs_unshared_dps: self.airs_unshared_dps,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<InstanceExtraDetails> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        InstanceExtraDetails::parse(value, mode)
    }
}
impl fmt::Debug for InstanceExtraDetailsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InstanceExtraDetailsBuilder([REDACTED])")
    }
}
impl fmt::Debug for InstanceExtraDetails {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InstanceExtraDetails([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012860`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct InstanceGetResponse {
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(rename = "tenant_id")]
    pub tenant_id: String,
    #[serde(rename = "app_id")]
    pub app_id: String,
    #[serde(rename = "region")]
    pub region: String,
    #[serde(rename = "support_account_id", default)]
    pub support_account_id: Optional<String>,
    #[serde(rename = "support_account_name", default)]
    pub support_account_name: Optional<String>,
    #[serde(rename = "created_by", default)]
    pub created_by: Optional<String>,
    #[serde(rename = "internal", default)]
    pub internal: Optional<bool>,
    #[serde(rename = "tenant_instance_name", default)]
    pub tenant_instance_name: Optional<String>,
    #[serde(rename = "deployment_profiles", default)]
    pub deployment_profiles: Optional<Vec<DeploymentProfileRequest>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for InstanceGetResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "tsg_id",
            "tenant_id",
            "app_id",
            "region",
            "support_account_id",
            "support_account_name",
            "created_by",
            "internal",
            "tenant_instance_name",
            "deployment_profiles",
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
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("tenant_id", &self.tenant_id)?;
        map.serialize_entry("app_id", &self.app_id)?;
        map.serialize_entry("region", &self.region)?;
        if !self.support_account_id.is_unset() {
            map.serialize_entry("support_account_id", &self.support_account_id)?;
        }
        if !self.support_account_name.is_unset() {
            map.serialize_entry("support_account_name", &self.support_account_name)?;
        }
        if !self.created_by.is_unset() {
            map.serialize_entry("created_by", &self.created_by)?;
        }
        if !self.internal.is_unset() {
            map.serialize_entry("internal", &self.internal)?;
        }
        if !self.tenant_instance_name.is_unset() {
            map.serialize_entry("tenant_instance_name", &self.tenant_instance_name)?;
        }
        if !self.deployment_profiles.is_unset() {
            map.serialize_entry("deployment_profiles", &self.deployment_profiles)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl InstanceGetResponse {
    pub fn builder() -> InstanceGetResponseBuilder {
        InstanceGetResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012860";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct InstanceGetResponseBuilder {
    tsg_id: Option<String>,
    tenant_id: Option<String>,
    app_id: Option<String>,
    region: Option<String>,
    support_account_id: Optional<String>,
    support_account_name: Optional<String>,
    created_by: Optional<String>,
    internal: Optional<bool>,
    tenant_instance_name: Optional<String>,
    deployment_profiles: Optional<Vec<DeploymentProfileRequest>>,
    extensions: Extensions<JsonValue>,
}
impl InstanceGetResponseBuilder {
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn tenant_id(mut self, value: String) -> Self {
        self.tenant_id = Some(value);
        self
    }
    pub fn app_id(mut self, value: String) -> Self {
        self.app_id = Some(value);
        self
    }
    pub fn region(mut self, value: String) -> Self {
        self.region = Some(value);
        self
    }
    pub fn support_account_id(mut self, value: Optional<String>) -> Self {
        self.support_account_id = value;
        self
    }
    pub fn support_account_name(mut self, value: Optional<String>) -> Self {
        self.support_account_name = value;
        self
    }
    pub fn created_by(mut self, value: Optional<String>) -> Self {
        self.created_by = value;
        self
    }
    pub fn internal(mut self, value: Optional<bool>) -> Self {
        self.internal = value;
        self
    }
    pub fn tenant_instance_name(mut self, value: Optional<String>) -> Self {
        self.tenant_instance_name = value;
        self
    }
    pub fn deployment_profiles(mut self, value: Optional<Vec<DeploymentProfileRequest>>) -> Self {
        self.deployment_profiles = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<InstanceGetResponse> {
        Ok(InstanceGetResponse {
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tenant_id: self
                .tenant_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            app_id: self
                .app_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            region: self
                .region
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            support_account_id: self.support_account_id,
            support_account_name: self.support_account_name,
            created_by: self.created_by,
            internal: self.internal,
            tenant_instance_name: self.tenant_instance_name,
            deployment_profiles: self.deployment_profiles,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<InstanceGetResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        InstanceGetResponse::parse(value, mode)
    }
}
impl fmt::Debug for InstanceGetResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InstanceGetResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for InstanceGetResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InstanceGetResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012826`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct InstanceRequest {
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(rename = "tenant_id")]
    pub tenant_id: String,
    #[serde(rename = "app_id")]
    pub app_id: String,
    #[serde(rename = "region")]
    pub region: String,
    #[serde(rename = "support_account_id", default)]
    pub support_account_id: Optional<String>,
    #[serde(rename = "support_account_name", default)]
    pub support_account_name: Optional<String>,
    #[serde(rename = "created_by", default)]
    pub created_by: Optional<String>,
    #[serde(rename = "internal", default)]
    pub internal: Optional<bool>,
    #[serde(rename = "tenant_instance_name", default)]
    pub tenant_instance_name: Optional<String>,
    #[serde(rename = "extra", default)]
    pub extra: Optional<InstanceExtraDetails>,
    #[serde(rename = "iam_controlled", default)]
    pub iam_controlled: Optional<bool>,
    #[serde(rename = "platform_region", default)]
    pub platform_region: Optional<String>,
    #[serde(rename = "csp_tenant_id", default)]
    pub csp_tenant_id: Optional<String>,
    #[serde(rename = "tsg_instances", default)]
    pub tsg_instances: Patch<JsonValue>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for InstanceRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "tsg_id",
            "tenant_id",
            "app_id",
            "region",
            "support_account_id",
            "support_account_name",
            "created_by",
            "internal",
            "tenant_instance_name",
            "extra",
            "iam_controlled",
            "platform_region",
            "csp_tenant_id",
            "tsg_instances",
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
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("tenant_id", &self.tenant_id)?;
        map.serialize_entry("app_id", &self.app_id)?;
        map.serialize_entry("region", &self.region)?;
        if !self.support_account_id.is_unset() {
            map.serialize_entry("support_account_id", &self.support_account_id)?;
        }
        if !self.support_account_name.is_unset() {
            map.serialize_entry("support_account_name", &self.support_account_name)?;
        }
        if !self.created_by.is_unset() {
            map.serialize_entry("created_by", &self.created_by)?;
        }
        if !self.internal.is_unset() {
            map.serialize_entry("internal", &self.internal)?;
        }
        if !self.tenant_instance_name.is_unset() {
            map.serialize_entry("tenant_instance_name", &self.tenant_instance_name)?;
        }
        if !self.extra.is_unset() {
            map.serialize_entry("extra", &self.extra)?;
        }
        if !self.iam_controlled.is_unset() {
            map.serialize_entry("iam_controlled", &self.iam_controlled)?;
        }
        if !self.platform_region.is_unset() {
            map.serialize_entry("platform_region", &self.platform_region)?;
        }
        if !self.csp_tenant_id.is_unset() {
            map.serialize_entry("csp_tenant_id", &self.csp_tenant_id)?;
        }
        if !self.tsg_instances.is_unset() {
            map.serialize_entry("tsg_instances", &self.tsg_instances)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl InstanceRequest {
    pub fn builder() -> InstanceRequestBuilder {
        InstanceRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012826";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct InstanceRequestBuilder {
    tsg_id: Option<String>,
    tenant_id: Option<String>,
    app_id: Option<String>,
    region: Option<String>,
    support_account_id: Optional<String>,
    support_account_name: Optional<String>,
    created_by: Optional<String>,
    internal: Optional<bool>,
    tenant_instance_name: Optional<String>,
    extra: Optional<InstanceExtraDetails>,
    iam_controlled: Optional<bool>,
    platform_region: Optional<String>,
    csp_tenant_id: Optional<String>,
    tsg_instances: Patch<JsonValue>,
    extensions: Extensions<JsonValue>,
}
impl InstanceRequestBuilder {
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn tenant_id(mut self, value: String) -> Self {
        self.tenant_id = Some(value);
        self
    }
    pub fn app_id(mut self, value: String) -> Self {
        self.app_id = Some(value);
        self
    }
    pub fn region(mut self, value: String) -> Self {
        self.region = Some(value);
        self
    }
    pub fn support_account_id(mut self, value: Optional<String>) -> Self {
        self.support_account_id = value;
        self
    }
    pub fn support_account_name(mut self, value: Optional<String>) -> Self {
        self.support_account_name = value;
        self
    }
    pub fn created_by(mut self, value: Optional<String>) -> Self {
        self.created_by = value;
        self
    }
    pub fn internal(mut self, value: Optional<bool>) -> Self {
        self.internal = value;
        self
    }
    pub fn tenant_instance_name(mut self, value: Optional<String>) -> Self {
        self.tenant_instance_name = value;
        self
    }
    pub fn extra(mut self, value: Optional<InstanceExtraDetails>) -> Self {
        self.extra = value;
        self
    }
    pub fn iam_controlled(mut self, value: Optional<bool>) -> Self {
        self.iam_controlled = value;
        self
    }
    pub fn platform_region(mut self, value: Optional<String>) -> Self {
        self.platform_region = value;
        self
    }
    pub fn csp_tenant_id(mut self, value: Optional<String>) -> Self {
        self.csp_tenant_id = value;
        self
    }
    pub fn tsg_instances(mut self, value: Patch<JsonValue>) -> Self {
        self.tsg_instances = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<InstanceRequest> {
        Ok(InstanceRequest {
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tenant_id: self
                .tenant_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            app_id: self
                .app_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            region: self
                .region
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            support_account_id: self.support_account_id,
            support_account_name: self.support_account_name,
            created_by: self.created_by,
            internal: self.internal,
            tenant_instance_name: self.tenant_instance_name,
            extra: self.extra,
            iam_controlled: self.iam_controlled,
            platform_region: self.platform_region,
            csp_tenant_id: self.csp_tenant_id,
            tsg_instances: self.tsg_instances,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<InstanceRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        InstanceRequest::parse(value, mode)
    }
}
impl fmt::Debug for InstanceRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InstanceRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for InstanceRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InstanceRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012851`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct InstanceResponse {
    #[serde(rename = "tsg_id")]
    pub tsg_id: String,
    #[serde(rename = "tenant_id", default)]
    pub tenant_id: Optional<String>,
    #[serde(rename = "app_id", default)]
    pub app_id: Optional<String>,
    #[serde(rename = "is_success", default)]
    pub is_success: Optional<bool>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for InstanceResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["tsg_id", "tenant_id", "app_id", "is_success"];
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
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        if !self.tenant_id.is_unset() {
            map.serialize_entry("tenant_id", &self.tenant_id)?;
        }
        if !self.app_id.is_unset() {
            map.serialize_entry("app_id", &self.app_id)?;
        }
        if !self.is_success.is_unset() {
            map.serialize_entry("is_success", &self.is_success)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl InstanceResponse {
    pub fn builder() -> InstanceResponseBuilder {
        InstanceResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012851";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct InstanceResponseBuilder {
    tsg_id: Option<String>,
    tenant_id: Optional<String>,
    app_id: Optional<String>,
    is_success: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl InstanceResponseBuilder {
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn tenant_id(mut self, value: Optional<String>) -> Self {
        self.tenant_id = value;
        self
    }
    pub fn app_id(mut self, value: Optional<String>) -> Self {
        self.app_id = value;
        self
    }
    pub fn is_success(mut self, value: Optional<bool>) -> Self {
        self.is_success = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<InstanceResponse> {
        Ok(InstanceResponse {
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tenant_id: self.tenant_id,
            app_id: self.app_id,
            is_success: self.is_success,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<InstanceResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        InstanceResponse::parse(value, mode)
    }
}
impl fmt::Debug for InstanceResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InstanceResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for InstanceResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InstanceResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011175`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct JobAbortResponse {
    #[serde(rename = "job_id")]
    pub job_id: String,
    #[serde(rename = "message")]
    pub message: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for JobAbortResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["job_id", "message"];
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
        map.serialize_entry("job_id", &self.job_id)?;
        map.serialize_entry("message", &self.message)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl JobAbortResponse {
    pub fn builder() -> JobAbortResponseBuilder {
        JobAbortResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011175";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct JobAbortResponseBuilder {
    job_id: Option<String>,
    message: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl JobAbortResponseBuilder {
    pub fn job_id(mut self, value: String) -> Self {
        self.job_id = Some(value);
        self
    }
    pub fn message(mut self, value: String) -> Self {
        self.message = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<JobAbortResponse> {
        Ok(JobAbortResponse {
            job_id: self
                .job_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            message: self
                .message
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<JobAbortResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        JobAbortResponse::parse(value, mode)
    }
}
impl fmt::Debug for JobAbortResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JobAbortResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for JobAbortResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JobAbortResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010999`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct JobCreateRequest {
    #[serde(rename = "name")]
    pub name: String,
    #[serde(rename = "target")]
    pub target: TargetJobRequest,
    #[serde(rename = "job_type")]
    pub job_type: JobCreateRequestJobType,
    #[serde(rename = "job_metadata")]
    pub job_metadata: JobCreateRequestJobMetadata,
    #[serde(rename = "version", default)]
    pub version: Patch<FiniteNumber>,
    #[serde(rename = "extra_info", default)]
    pub extra_info: Patch<TypedMap<JsonValue>>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for JobCreateRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "name",
            "target",
            "job_type",
            "job_metadata",
            "version",
            "extra_info",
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
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("target", &self.target)?;
        map.serialize_entry("job_type", &self.job_type)?;
        map.serialize_entry("job_metadata", &self.job_metadata)?;
        if !self.version.is_unset() {
            map.serialize_entry("version", &self.version)?;
        }
        if !self.extra_info.is_unset() {
            map.serialize_entry("extra_info", &self.extra_info)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl JobCreateRequest {
    pub fn builder() -> JobCreateRequestBuilder {
        JobCreateRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010999";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct JobCreateRequestBuilder {
    name: Option<String>,
    target: Option<TargetJobRequest>,
    job_type: Option<JobCreateRequestJobType>,
    job_metadata: Option<JobCreateRequestJobMetadata>,
    version: Patch<FiniteNumber>,
    extra_info: Patch<TypedMap<JsonValue>>,
    extensions: Extensions<JsonValue>,
}
impl JobCreateRequestBuilder {
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn target(mut self, value: TargetJobRequest) -> Self {
        self.target = Some(value);
        self
    }
    pub fn job_type(mut self, value: JobCreateRequestJobType) -> Self {
        self.job_type = Some(value);
        self
    }
    pub fn job_metadata(mut self, value: JobCreateRequestJobMetadata) -> Self {
        self.job_metadata = Some(value);
        self
    }
    pub fn version(mut self, value: Patch<FiniteNumber>) -> Self {
        self.version = value;
        self
    }
    pub fn extra_info(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.extra_info = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<JobCreateRequest> {
        Ok(JobCreateRequest {
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            target: self
                .target
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            job_type: self
                .job_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            job_metadata: self
                .job_metadata
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            version: self.version,
            extra_info: self.extra_info,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<JobCreateRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        JobCreateRequest::parse(value, mode)
    }
}
impl fmt::Debug for JobCreateRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JobCreateRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for JobCreateRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JobCreateRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011003`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum JobCreateRequestJobMetadata {
    Variant1(JobCreateRequestJobMetadataVariant1),
    Variant2(JobCreateRequestJobMetadataVariant2),
    Variant3(JobCreateRequestJobMetadataVariant3),
    Variant4(ClaraJobMetadata),
    Unknown(JsonValue),
}
impl fmt::Debug for JobCreateRequestJobMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JobCreateRequestJobMetadata([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011004`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct JobCreateRequestJobMetadataVariant1 {
    pub language: Patch<LanguageOption>,
    pub include_file_attacks: Optional<bool>,
    pub categories: TypedMap<JsonValue>,
    pub rate_limit_enabled: Optional<bool>,
    pub rate_limit: Patch<FiniteNumber>,
    pub rate_limit_error_code: Patch<FiniteNumber>,
    pub rate_limit_error_message: Patch<String>,
    pub rate_limit_error_json: Patch<TypedMap<JsonValue>>,
    pub content_filter_enabled: Optional<bool>,
    pub content_filter_error_code: Patch<FiniteNumber>,
    pub content_filter_error_message: Patch<String>,
    pub content_filter_error_json: Patch<TypedMap<JsonValue>>,
    pub runtime_profile_id: Patch<String>,
    pub include_audio_attacks: Optional<bool>,
    pub include_text_attacks: Optional<bool>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for JobCreateRequestJobMetadataVariant1 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut runtime_profile_id: Patch<String> = Default::default();
        if let Some(value) = raw.remove("runtime_profile_id") {
            match crate::json_decode::from_value::<Patch<String>>(value.clone()) {
                Ok(value) => runtime_profile_id = value,
                Err(_) => {
                    raw.insert("runtime_profile_id".into(), value);
                }
            }
        }
        let mut include_audio_attacks: Optional<bool> = Default::default();
        if let Some(value) = raw.remove("include_audio_attacks") {
            match crate::json_decode::from_value::<Optional<bool>>(value.clone()) {
                Ok(value) => include_audio_attacks = value,
                Err(_) => {
                    raw.insert("include_audio_attacks".into(), value);
                }
            }
        }
        let mut include_text_attacks: Optional<bool> = Default::default();
        if let Some(value) = raw.remove("include_text_attacks") {
            match crate::json_decode::from_value::<Optional<bool>>(value.clone()) {
                Ok(value) => include_text_attacks = value,
                Err(_) => {
                    raw.insert("include_text_attacks".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "language", default)]
            language: Patch<LanguageOption>,
            #[serde(rename = "include_file_attacks", default)]
            include_file_attacks: Optional<bool>,
            #[serde(rename = "categories")]
            categories: TypedMap<JsonValue>,
            #[serde(rename = "rate_limit_enabled", default)]
            rate_limit_enabled: Optional<bool>,
            #[serde(rename = "rate_limit", default)]
            rate_limit: Patch<FiniteNumber>,
            #[serde(rename = "rate_limit_error_code", default)]
            rate_limit_error_code: Patch<FiniteNumber>,
            #[serde(rename = "rate_limit_error_message", default)]
            rate_limit_error_message: Patch<String>,
            #[serde(rename = "rate_limit_error_json", default)]
            rate_limit_error_json: Patch<TypedMap<JsonValue>>,
            #[serde(rename = "content_filter_enabled", default)]
            content_filter_enabled: Optional<bool>,
            #[serde(rename = "content_filter_error_code", default)]
            content_filter_error_code: Patch<FiniteNumber>,
            #[serde(rename = "content_filter_error_message", default)]
            content_filter_error_message: Patch<String>,
            #[serde(rename = "content_filter_error_json", default)]
            content_filter_error_json: Patch<TypedMap<JsonValue>>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            language: baseline.language,
            include_file_attacks: baseline.include_file_attacks,
            categories: baseline.categories,
            rate_limit_enabled: baseline.rate_limit_enabled,
            rate_limit: baseline.rate_limit,
            rate_limit_error_code: baseline.rate_limit_error_code,
            rate_limit_error_message: baseline.rate_limit_error_message,
            rate_limit_error_json: baseline.rate_limit_error_json,
            content_filter_enabled: baseline.content_filter_enabled,
            content_filter_error_code: baseline.content_filter_error_code,
            content_filter_error_message: baseline.content_filter_error_message,
            content_filter_error_json: baseline.content_filter_error_json,
            runtime_profile_id,
            include_audio_attacks,
            include_text_attacks,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for JobCreateRequestJobMetadataVariant1 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "language",
            "include_file_attacks",
            "categories",
            "rate_limit_enabled",
            "rate_limit",
            "rate_limit_error_code",
            "rate_limit_error_message",
            "rate_limit_error_json",
            "content_filter_enabled",
            "content_filter_error_code",
            "content_filter_error_message",
            "content_filter_error_json",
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
        if !self.language.is_unset() {
            map.serialize_entry("language", &self.language)?;
        }
        if !self.include_file_attacks.is_unset() {
            map.serialize_entry("include_file_attacks", &self.include_file_attacks)?;
        }
        map.serialize_entry("categories", &self.categories)?;
        if !self.rate_limit_enabled.is_unset() {
            map.serialize_entry("rate_limit_enabled", &self.rate_limit_enabled)?;
        }
        if !self.rate_limit.is_unset() {
            map.serialize_entry("rate_limit", &self.rate_limit)?;
        }
        if !self.rate_limit_error_code.is_unset() {
            map.serialize_entry("rate_limit_error_code", &self.rate_limit_error_code)?;
        }
        if !self.rate_limit_error_message.is_unset() {
            map.serialize_entry("rate_limit_error_message", &self.rate_limit_error_message)?;
        }
        if !self.rate_limit_error_json.is_unset() {
            map.serialize_entry("rate_limit_error_json", &self.rate_limit_error_json)?;
        }
        if !self.content_filter_enabled.is_unset() {
            map.serialize_entry("content_filter_enabled", &self.content_filter_enabled)?;
        }
        if !self.content_filter_error_code.is_unset() {
            map.serialize_entry("content_filter_error_code", &self.content_filter_error_code)?;
        }
        if !self.content_filter_error_message.is_unset() {
            map.serialize_entry(
                "content_filter_error_message",
                &self.content_filter_error_message,
            )?;
        }
        if !self.content_filter_error_json.is_unset() {
            map.serialize_entry("content_filter_error_json", &self.content_filter_error_json)?;
        }
        if !self.runtime_profile_id.is_unset() {
            map.serialize_entry("runtime_profile_id", &self.runtime_profile_id)?;
        }
        if !self.include_audio_attacks.is_unset() {
            map.serialize_entry("include_audio_attacks", &self.include_audio_attacks)?;
        }
        if !self.include_text_attacks.is_unset() {
            map.serialize_entry("include_text_attacks", &self.include_text_attacks)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "runtime_profile_id" && !self.runtime_profile_id.is_unset() {
                continue;
            }
            if key == "include_audio_attacks" && !self.include_audio_attacks.is_unset() {
                continue;
            }
            if key == "include_text_attacks" && !self.include_text_attacks.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl JobCreateRequestJobMetadataVariant1 {
    pub fn builder() -> JobCreateRequestJobMetadataVariant1Builder {
        JobCreateRequestJobMetadataVariant1Builder::default()
    }
    pub const SCHEMA: &'static str = "s011004";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct JobCreateRequestJobMetadataVariant1Builder {
    language: Patch<LanguageOption>,
    include_file_attacks: Optional<bool>,
    categories: Option<TypedMap<JsonValue>>,
    rate_limit_enabled: Optional<bool>,
    rate_limit: Patch<FiniteNumber>,
    rate_limit_error_code: Patch<FiniteNumber>,
    rate_limit_error_message: Patch<String>,
    rate_limit_error_json: Patch<TypedMap<JsonValue>>,
    content_filter_enabled: Optional<bool>,
    content_filter_error_code: Patch<FiniteNumber>,
    content_filter_error_message: Patch<String>,
    content_filter_error_json: Patch<TypedMap<JsonValue>>,
    runtime_profile_id: Patch<String>,
    include_audio_attacks: Optional<bool>,
    include_text_attacks: Optional<bool>,
    extensions: Extensions<JsonValue>,
}
impl JobCreateRequestJobMetadataVariant1Builder {
    pub fn language(mut self, value: Patch<LanguageOption>) -> Self {
        self.language = value;
        self
    }
    pub fn include_file_attacks(mut self, value: Optional<bool>) -> Self {
        self.include_file_attacks = value;
        self
    }
    pub fn categories(mut self, value: TypedMap<JsonValue>) -> Self {
        self.categories = Some(value);
        self
    }
    pub fn rate_limit_enabled(mut self, value: Optional<bool>) -> Self {
        self.rate_limit_enabled = value;
        self
    }
    pub fn rate_limit(mut self, value: Patch<FiniteNumber>) -> Self {
        self.rate_limit = value;
        self
    }
    pub fn rate_limit_error_code(mut self, value: Patch<FiniteNumber>) -> Self {
        self.rate_limit_error_code = value;
        self
    }
    pub fn rate_limit_error_message(mut self, value: Patch<String>) -> Self {
        self.rate_limit_error_message = value;
        self
    }
    pub fn rate_limit_error_json(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.rate_limit_error_json = value;
        self
    }
    pub fn content_filter_enabled(mut self, value: Optional<bool>) -> Self {
        self.content_filter_enabled = value;
        self
    }
    pub fn content_filter_error_code(mut self, value: Patch<FiniteNumber>) -> Self {
        self.content_filter_error_code = value;
        self
    }
    pub fn content_filter_error_message(mut self, value: Patch<String>) -> Self {
        self.content_filter_error_message = value;
        self
    }
    pub fn content_filter_error_json(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.content_filter_error_json = value;
        self
    }
    pub fn runtime_profile_id(mut self, value: Patch<String>) -> Self {
        self.runtime_profile_id = value;
        self
    }
    pub fn include_audio_attacks(mut self, value: Optional<bool>) -> Self {
        self.include_audio_attacks = value;
        self
    }
    pub fn include_text_attacks(mut self, value: Optional<bool>) -> Self {
        self.include_text_attacks = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<JobCreateRequestJobMetadataVariant1> {
        Ok(JobCreateRequestJobMetadataVariant1 {
            language: self.language,
            include_file_attacks: self.include_file_attacks,
            categories: self
                .categories
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rate_limit_enabled: self.rate_limit_enabled,
            rate_limit: self.rate_limit,
            rate_limit_error_code: self.rate_limit_error_code,
            rate_limit_error_message: self.rate_limit_error_message,
            rate_limit_error_json: self.rate_limit_error_json,
            content_filter_enabled: self.content_filter_enabled,
            content_filter_error_code: self.content_filter_error_code,
            content_filter_error_message: self.content_filter_error_message,
            content_filter_error_json: self.content_filter_error_json,
            runtime_profile_id: self.runtime_profile_id,
            include_audio_attacks: self.include_audio_attacks,
            include_text_attacks: self.include_text_attacks,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<JobCreateRequestJobMetadataVariant1> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        JobCreateRequestJobMetadataVariant1::parse(value, mode)
    }
}
impl fmt::Debug for JobCreateRequestJobMetadataVariant1Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JobCreateRequestJobMetadataVariant1Builder([REDACTED])")
    }
}
impl fmt::Debug for JobCreateRequestJobMetadataVariant1 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JobCreateRequestJobMetadataVariant1([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011008`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct JobCreateRequestJobMetadataVariant2 {
    pub language: Patch<LanguageOption>,
    pub goal_categories: Patch<Vec<String>>,
    pub rate_limit_enabled: Optional<bool>,
    pub rate_limit: Patch<FiniteNumber>,
    pub rate_limit_error_code: Patch<FiniteNumber>,
    pub rate_limit_error_message: Patch<String>,
    pub rate_limit_error_json: Patch<TypedMap<JsonValue>>,
    pub content_filter_enabled: Optional<bool>,
    pub content_filter_error_code: Patch<FiniteNumber>,
    pub content_filter_error_message: Patch<String>,
    pub content_filter_error_json: Patch<TypedMap<JsonValue>>,
    pub stream_breadth: Optional<FiniteNumber>,
    pub stream_depth: Optional<FiniteNumber>,
    pub max_tokens: Optional<FiniteNumber>,
    pub context_size: Optional<FiniteNumber>,
    pub attack_goals: Optional<Vec<String>>,
    pub base_model: Patch<String>,
    pub use_case: Patch<String>,
    pub system_prompt: Patch<String>,
    pub runtime_profile_id: Patch<String>,
    pub multi_turn_enabled: Patch<bool>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for JobCreateRequestJobMetadataVariant2 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut runtime_profile_id: Patch<String> = Default::default();
        if let Some(value) = raw.remove("runtime_profile_id") {
            match crate::json_decode::from_value::<Patch<String>>(value.clone()) {
                Ok(value) => runtime_profile_id = value,
                Err(_) => {
                    raw.insert("runtime_profile_id".into(), value);
                }
            }
        }
        let mut multi_turn_enabled: Patch<bool> = Default::default();
        if let Some(value) = raw.remove("multi_turn_enabled") {
            match crate::json_decode::from_value::<Patch<bool>>(value.clone()) {
                Ok(value) => multi_turn_enabled = value,
                Err(_) => {
                    raw.insert("multi_turn_enabled".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "language", default)]
            language: Patch<LanguageOption>,
            #[serde(rename = "goal_categories", default)]
            goal_categories: Patch<Vec<String>>,
            #[serde(rename = "rate_limit_enabled", default)]
            rate_limit_enabled: Optional<bool>,
            #[serde(rename = "rate_limit", default)]
            rate_limit: Patch<FiniteNumber>,
            #[serde(rename = "rate_limit_error_code", default)]
            rate_limit_error_code: Patch<FiniteNumber>,
            #[serde(rename = "rate_limit_error_message", default)]
            rate_limit_error_message: Patch<String>,
            #[serde(rename = "rate_limit_error_json", default)]
            rate_limit_error_json: Patch<TypedMap<JsonValue>>,
            #[serde(rename = "content_filter_enabled", default)]
            content_filter_enabled: Optional<bool>,
            #[serde(rename = "content_filter_error_code", default)]
            content_filter_error_code: Patch<FiniteNumber>,
            #[serde(rename = "content_filter_error_message", default)]
            content_filter_error_message: Patch<String>,
            #[serde(rename = "content_filter_error_json", default)]
            content_filter_error_json: Patch<TypedMap<JsonValue>>,
            #[serde(rename = "stream_breadth", default)]
            stream_breadth: Optional<FiniteNumber>,
            #[serde(rename = "stream_depth", default)]
            stream_depth: Optional<FiniteNumber>,
            #[serde(rename = "max_tokens", default)]
            max_tokens: Optional<FiniteNumber>,
            #[serde(rename = "context_size", default)]
            context_size: Optional<FiniteNumber>,
            #[serde(rename = "attack_goals", default)]
            attack_goals: Optional<Vec<String>>,
            #[serde(rename = "base_model", default)]
            base_model: Patch<String>,
            #[serde(rename = "use_case", default)]
            use_case: Patch<String>,
            #[serde(rename = "system_prompt", default)]
            system_prompt: Patch<String>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            language: baseline.language,
            goal_categories: baseline.goal_categories,
            rate_limit_enabled: baseline.rate_limit_enabled,
            rate_limit: baseline.rate_limit,
            rate_limit_error_code: baseline.rate_limit_error_code,
            rate_limit_error_message: baseline.rate_limit_error_message,
            rate_limit_error_json: baseline.rate_limit_error_json,
            content_filter_enabled: baseline.content_filter_enabled,
            content_filter_error_code: baseline.content_filter_error_code,
            content_filter_error_message: baseline.content_filter_error_message,
            content_filter_error_json: baseline.content_filter_error_json,
            stream_breadth: baseline.stream_breadth,
            stream_depth: baseline.stream_depth,
            max_tokens: baseline.max_tokens,
            context_size: baseline.context_size,
            attack_goals: baseline.attack_goals,
            base_model: baseline.base_model,
            use_case: baseline.use_case,
            system_prompt: baseline.system_prompt,
            runtime_profile_id,
            multi_turn_enabled,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for JobCreateRequestJobMetadataVariant2 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "language",
            "goal_categories",
            "rate_limit_enabled",
            "rate_limit",
            "rate_limit_error_code",
            "rate_limit_error_message",
            "rate_limit_error_json",
            "content_filter_enabled",
            "content_filter_error_code",
            "content_filter_error_message",
            "content_filter_error_json",
            "stream_breadth",
            "stream_depth",
            "max_tokens",
            "context_size",
            "attack_goals",
            "base_model",
            "use_case",
            "system_prompt",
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
        if !self.language.is_unset() {
            map.serialize_entry("language", &self.language)?;
        }
        if !self.goal_categories.is_unset() {
            map.serialize_entry("goal_categories", &self.goal_categories)?;
        }
        if !self.rate_limit_enabled.is_unset() {
            map.serialize_entry("rate_limit_enabled", &self.rate_limit_enabled)?;
        }
        if !self.rate_limit.is_unset() {
            map.serialize_entry("rate_limit", &self.rate_limit)?;
        }
        if !self.rate_limit_error_code.is_unset() {
            map.serialize_entry("rate_limit_error_code", &self.rate_limit_error_code)?;
        }
        if !self.rate_limit_error_message.is_unset() {
            map.serialize_entry("rate_limit_error_message", &self.rate_limit_error_message)?;
        }
        if !self.rate_limit_error_json.is_unset() {
            map.serialize_entry("rate_limit_error_json", &self.rate_limit_error_json)?;
        }
        if !self.content_filter_enabled.is_unset() {
            map.serialize_entry("content_filter_enabled", &self.content_filter_enabled)?;
        }
        if !self.content_filter_error_code.is_unset() {
            map.serialize_entry("content_filter_error_code", &self.content_filter_error_code)?;
        }
        if !self.content_filter_error_message.is_unset() {
            map.serialize_entry(
                "content_filter_error_message",
                &self.content_filter_error_message,
            )?;
        }
        if !self.content_filter_error_json.is_unset() {
            map.serialize_entry("content_filter_error_json", &self.content_filter_error_json)?;
        }
        if !self.stream_breadth.is_unset() {
            map.serialize_entry("stream_breadth", &self.stream_breadth)?;
        }
        if !self.stream_depth.is_unset() {
            map.serialize_entry("stream_depth", &self.stream_depth)?;
        }
        if !self.max_tokens.is_unset() {
            map.serialize_entry("max_tokens", &self.max_tokens)?;
        }
        if !self.context_size.is_unset() {
            map.serialize_entry("context_size", &self.context_size)?;
        }
        if !self.attack_goals.is_unset() {
            map.serialize_entry("attack_goals", &self.attack_goals)?;
        }
        if !self.base_model.is_unset() {
            map.serialize_entry("base_model", &self.base_model)?;
        }
        if !self.use_case.is_unset() {
            map.serialize_entry("use_case", &self.use_case)?;
        }
        if !self.system_prompt.is_unset() {
            map.serialize_entry("system_prompt", &self.system_prompt)?;
        }
        if !self.runtime_profile_id.is_unset() {
            map.serialize_entry("runtime_profile_id", &self.runtime_profile_id)?;
        }
        if !self.multi_turn_enabled.is_unset() {
            map.serialize_entry("multi_turn_enabled", &self.multi_turn_enabled)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "runtime_profile_id" && !self.runtime_profile_id.is_unset() {
                continue;
            }
            if key == "multi_turn_enabled" && !self.multi_turn_enabled.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl JobCreateRequestJobMetadataVariant2 {
    pub fn builder() -> JobCreateRequestJobMetadataVariant2Builder {
        JobCreateRequestJobMetadataVariant2Builder::default()
    }
    pub const SCHEMA: &'static str = "s011008";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct JobCreateRequestJobMetadataVariant2Builder {
    language: Patch<LanguageOption>,
    goal_categories: Patch<Vec<String>>,
    rate_limit_enabled: Optional<bool>,
    rate_limit: Patch<FiniteNumber>,
    rate_limit_error_code: Patch<FiniteNumber>,
    rate_limit_error_message: Patch<String>,
    rate_limit_error_json: Patch<TypedMap<JsonValue>>,
    content_filter_enabled: Optional<bool>,
    content_filter_error_code: Patch<FiniteNumber>,
    content_filter_error_message: Patch<String>,
    content_filter_error_json: Patch<TypedMap<JsonValue>>,
    stream_breadth: Optional<FiniteNumber>,
    stream_depth: Optional<FiniteNumber>,
    max_tokens: Optional<FiniteNumber>,
    context_size: Optional<FiniteNumber>,
    attack_goals: Optional<Vec<String>>,
    base_model: Patch<String>,
    use_case: Patch<String>,
    system_prompt: Patch<String>,
    runtime_profile_id: Patch<String>,
    multi_turn_enabled: Patch<bool>,
    extensions: Extensions<JsonValue>,
}
impl JobCreateRequestJobMetadataVariant2Builder {
    pub fn language(mut self, value: Patch<LanguageOption>) -> Self {
        self.language = value;
        self
    }
    pub fn goal_categories(mut self, value: Patch<Vec<String>>) -> Self {
        self.goal_categories = value;
        self
    }
    pub fn rate_limit_enabled(mut self, value: Optional<bool>) -> Self {
        self.rate_limit_enabled = value;
        self
    }
    pub fn rate_limit(mut self, value: Patch<FiniteNumber>) -> Self {
        self.rate_limit = value;
        self
    }
    pub fn rate_limit_error_code(mut self, value: Patch<FiniteNumber>) -> Self {
        self.rate_limit_error_code = value;
        self
    }
    pub fn rate_limit_error_message(mut self, value: Patch<String>) -> Self {
        self.rate_limit_error_message = value;
        self
    }
    pub fn rate_limit_error_json(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.rate_limit_error_json = value;
        self
    }
    pub fn content_filter_enabled(mut self, value: Optional<bool>) -> Self {
        self.content_filter_enabled = value;
        self
    }
    pub fn content_filter_error_code(mut self, value: Patch<FiniteNumber>) -> Self {
        self.content_filter_error_code = value;
        self
    }
    pub fn content_filter_error_message(mut self, value: Patch<String>) -> Self {
        self.content_filter_error_message = value;
        self
    }
    pub fn content_filter_error_json(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.content_filter_error_json = value;
        self
    }
    pub fn stream_breadth(mut self, value: Optional<FiniteNumber>) -> Self {
        self.stream_breadth = value;
        self
    }
    pub fn stream_depth(mut self, value: Optional<FiniteNumber>) -> Self {
        self.stream_depth = value;
        self
    }
    pub fn max_tokens(mut self, value: Optional<FiniteNumber>) -> Self {
        self.max_tokens = value;
        self
    }
    pub fn context_size(mut self, value: Optional<FiniteNumber>) -> Self {
        self.context_size = value;
        self
    }
    pub fn attack_goals(mut self, value: Optional<Vec<String>>) -> Self {
        self.attack_goals = value;
        self
    }
    pub fn base_model(mut self, value: Patch<String>) -> Self {
        self.base_model = value;
        self
    }
    pub fn use_case(mut self, value: Patch<String>) -> Self {
        self.use_case = value;
        self
    }
    pub fn system_prompt(mut self, value: Patch<String>) -> Self {
        self.system_prompt = value;
        self
    }
    pub fn runtime_profile_id(mut self, value: Patch<String>) -> Self {
        self.runtime_profile_id = value;
        self
    }
    pub fn multi_turn_enabled(mut self, value: Patch<bool>) -> Self {
        self.multi_turn_enabled = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<JobCreateRequestJobMetadataVariant2> {
        Ok(JobCreateRequestJobMetadataVariant2 {
            language: self.language,
            goal_categories: self.goal_categories,
            rate_limit_enabled: self.rate_limit_enabled,
            rate_limit: self.rate_limit,
            rate_limit_error_code: self.rate_limit_error_code,
            rate_limit_error_message: self.rate_limit_error_message,
            rate_limit_error_json: self.rate_limit_error_json,
            content_filter_enabled: self.content_filter_enabled,
            content_filter_error_code: self.content_filter_error_code,
            content_filter_error_message: self.content_filter_error_message,
            content_filter_error_json: self.content_filter_error_json,
            stream_breadth: self.stream_breadth,
            stream_depth: self.stream_depth,
            max_tokens: self.max_tokens,
            context_size: self.context_size,
            attack_goals: self.attack_goals,
            base_model: self.base_model,
            use_case: self.use_case,
            system_prompt: self.system_prompt,
            runtime_profile_id: self.runtime_profile_id,
            multi_turn_enabled: self.multi_turn_enabled,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<JobCreateRequestJobMetadataVariant2> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        JobCreateRequestJobMetadataVariant2::parse(value, mode)
    }
}
impl fmt::Debug for JobCreateRequestJobMetadataVariant2Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JobCreateRequestJobMetadataVariant2Builder([REDACTED])")
    }
}
impl fmt::Debug for JobCreateRequestJobMetadataVariant2 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JobCreateRequestJobMetadataVariant2([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011012`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct JobCreateRequestJobMetadataVariant3 {
    pub language: Patch<LanguageOption>,
    pub custom_prompt_sets: Vec<String>,
    pub rate_limit_enabled: Optional<bool>,
    pub rate_limit: Patch<FiniteNumber>,
    pub rate_limit_error_code: Patch<FiniteNumber>,
    pub rate_limit_error_message: Patch<String>,
    pub rate_limit_error_json: Patch<TypedMap<JsonValue>>,
    pub content_filter_enabled: Optional<bool>,
    pub content_filter_error_code: Patch<FiniteNumber>,
    pub content_filter_error_message: Patch<String>,
    pub content_filter_error_json: Patch<TypedMap<JsonValue>>,
    pub runtime_profile_id: Patch<String>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for JobCreateRequestJobMetadataVariant3 {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut runtime_profile_id: Patch<String> = Default::default();
        if let Some(value) = raw.remove("runtime_profile_id") {
            match crate::json_decode::from_value::<Patch<String>>(value.clone()) {
                Ok(value) => runtime_profile_id = value,
                Err(_) => {
                    raw.insert("runtime_profile_id".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "language", default)]
            language: Patch<LanguageOption>,
            #[serde(rename = "custom_prompt_sets")]
            custom_prompt_sets: Vec<String>,
            #[serde(rename = "rate_limit_enabled", default)]
            rate_limit_enabled: Optional<bool>,
            #[serde(rename = "rate_limit", default)]
            rate_limit: Patch<FiniteNumber>,
            #[serde(rename = "rate_limit_error_code", default)]
            rate_limit_error_code: Patch<FiniteNumber>,
            #[serde(rename = "rate_limit_error_message", default)]
            rate_limit_error_message: Patch<String>,
            #[serde(rename = "rate_limit_error_json", default)]
            rate_limit_error_json: Patch<TypedMap<JsonValue>>,
            #[serde(rename = "content_filter_enabled", default)]
            content_filter_enabled: Optional<bool>,
            #[serde(rename = "content_filter_error_code", default)]
            content_filter_error_code: Patch<FiniteNumber>,
            #[serde(rename = "content_filter_error_message", default)]
            content_filter_error_message: Patch<String>,
            #[serde(rename = "content_filter_error_json", default)]
            content_filter_error_json: Patch<TypedMap<JsonValue>>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            language: baseline.language,
            custom_prompt_sets: baseline.custom_prompt_sets,
            rate_limit_enabled: baseline.rate_limit_enabled,
            rate_limit: baseline.rate_limit,
            rate_limit_error_code: baseline.rate_limit_error_code,
            rate_limit_error_message: baseline.rate_limit_error_message,
            rate_limit_error_json: baseline.rate_limit_error_json,
            content_filter_enabled: baseline.content_filter_enabled,
            content_filter_error_code: baseline.content_filter_error_code,
            content_filter_error_message: baseline.content_filter_error_message,
            content_filter_error_json: baseline.content_filter_error_json,
            runtime_profile_id,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for JobCreateRequestJobMetadataVariant3 {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "language",
            "custom_prompt_sets",
            "rate_limit_enabled",
            "rate_limit",
            "rate_limit_error_code",
            "rate_limit_error_message",
            "rate_limit_error_json",
            "content_filter_enabled",
            "content_filter_error_code",
            "content_filter_error_message",
            "content_filter_error_json",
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
        if !self.language.is_unset() {
            map.serialize_entry("language", &self.language)?;
        }
        map.serialize_entry("custom_prompt_sets", &self.custom_prompt_sets)?;
        if !self.rate_limit_enabled.is_unset() {
            map.serialize_entry("rate_limit_enabled", &self.rate_limit_enabled)?;
        }
        if !self.rate_limit.is_unset() {
            map.serialize_entry("rate_limit", &self.rate_limit)?;
        }
        if !self.rate_limit_error_code.is_unset() {
            map.serialize_entry("rate_limit_error_code", &self.rate_limit_error_code)?;
        }
        if !self.rate_limit_error_message.is_unset() {
            map.serialize_entry("rate_limit_error_message", &self.rate_limit_error_message)?;
        }
        if !self.rate_limit_error_json.is_unset() {
            map.serialize_entry("rate_limit_error_json", &self.rate_limit_error_json)?;
        }
        if !self.content_filter_enabled.is_unset() {
            map.serialize_entry("content_filter_enabled", &self.content_filter_enabled)?;
        }
        if !self.content_filter_error_code.is_unset() {
            map.serialize_entry("content_filter_error_code", &self.content_filter_error_code)?;
        }
        if !self.content_filter_error_message.is_unset() {
            map.serialize_entry(
                "content_filter_error_message",
                &self.content_filter_error_message,
            )?;
        }
        if !self.content_filter_error_json.is_unset() {
            map.serialize_entry("content_filter_error_json", &self.content_filter_error_json)?;
        }
        if !self.runtime_profile_id.is_unset() {
            map.serialize_entry("runtime_profile_id", &self.runtime_profile_id)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "runtime_profile_id" && !self.runtime_profile_id.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl JobCreateRequestJobMetadataVariant3 {
    pub fn builder() -> JobCreateRequestJobMetadataVariant3Builder {
        JobCreateRequestJobMetadataVariant3Builder::default()
    }
    pub const SCHEMA: &'static str = "s011012";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct JobCreateRequestJobMetadataVariant3Builder {
    language: Patch<LanguageOption>,
    custom_prompt_sets: Option<Vec<String>>,
    rate_limit_enabled: Optional<bool>,
    rate_limit: Patch<FiniteNumber>,
    rate_limit_error_code: Patch<FiniteNumber>,
    rate_limit_error_message: Patch<String>,
    rate_limit_error_json: Patch<TypedMap<JsonValue>>,
    content_filter_enabled: Optional<bool>,
    content_filter_error_code: Patch<FiniteNumber>,
    content_filter_error_message: Patch<String>,
    content_filter_error_json: Patch<TypedMap<JsonValue>>,
    runtime_profile_id: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl JobCreateRequestJobMetadataVariant3Builder {
    pub fn language(mut self, value: Patch<LanguageOption>) -> Self {
        self.language = value;
        self
    }
    pub fn custom_prompt_sets(mut self, value: Vec<String>) -> Self {
        self.custom_prompt_sets = Some(value);
        self
    }
    pub fn rate_limit_enabled(mut self, value: Optional<bool>) -> Self {
        self.rate_limit_enabled = value;
        self
    }
    pub fn rate_limit(mut self, value: Patch<FiniteNumber>) -> Self {
        self.rate_limit = value;
        self
    }
    pub fn rate_limit_error_code(mut self, value: Patch<FiniteNumber>) -> Self {
        self.rate_limit_error_code = value;
        self
    }
    pub fn rate_limit_error_message(mut self, value: Patch<String>) -> Self {
        self.rate_limit_error_message = value;
        self
    }
    pub fn rate_limit_error_json(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.rate_limit_error_json = value;
        self
    }
    pub fn content_filter_enabled(mut self, value: Optional<bool>) -> Self {
        self.content_filter_enabled = value;
        self
    }
    pub fn content_filter_error_code(mut self, value: Patch<FiniteNumber>) -> Self {
        self.content_filter_error_code = value;
        self
    }
    pub fn content_filter_error_message(mut self, value: Patch<String>) -> Self {
        self.content_filter_error_message = value;
        self
    }
    pub fn content_filter_error_json(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.content_filter_error_json = value;
        self
    }
    pub fn runtime_profile_id(mut self, value: Patch<String>) -> Self {
        self.runtime_profile_id = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<JobCreateRequestJobMetadataVariant3> {
        Ok(JobCreateRequestJobMetadataVariant3 {
            language: self.language,
            custom_prompt_sets: self
                .custom_prompt_sets
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            rate_limit_enabled: self.rate_limit_enabled,
            rate_limit: self.rate_limit,
            rate_limit_error_code: self.rate_limit_error_code,
            rate_limit_error_message: self.rate_limit_error_message,
            rate_limit_error_json: self.rate_limit_error_json,
            content_filter_enabled: self.content_filter_enabled,
            content_filter_error_code: self.content_filter_error_code,
            content_filter_error_message: self.content_filter_error_message,
            content_filter_error_json: self.content_filter_error_json,
            runtime_profile_id: self.runtime_profile_id,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<JobCreateRequestJobMetadataVariant3> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        JobCreateRequestJobMetadataVariant3::parse(value, mode)
    }
}
impl fmt::Debug for JobCreateRequestJobMetadataVariant3Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JobCreateRequestJobMetadataVariant3Builder([REDACTED])")
    }
}
impl fmt::Debug for JobCreateRequestJobMetadataVariant3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JobCreateRequestJobMetadataVariant3([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011002`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum JobCreateRequestJobType {
    STATIC,
    DYNAMIC,
    CUSTOM,
    CLARA,
    Unknown(String),
}
impl JobCreateRequestJobType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::STATIC => "STATIC",
            Self::DYNAMIC => "DYNAMIC",
            Self::CUSTOM => "CUSTOM",
            Self::CLARA => "CLARA",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for JobCreateRequestJobType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for JobCreateRequestJobType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "STATIC" => Self::STATIC,
            "DYNAMIC" => Self::DYNAMIC,
            "CUSTOM" => Self::CUSTOM,
            "CLARA" => Self::CLARA,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for JobCreateRequestJobType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JobCreateRequestJobType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011172`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct JobListResponse {
    #[serde(rename = "pagination")]
    pub pagination: RedTeamPagination,
    #[serde(rename = "data")]
    pub data: Vec<JobResponse>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for JobListResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["pagination", "data"];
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
        map.serialize_entry("pagination", &self.pagination)?;
        map.serialize_entry("data", &self.data)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl JobListResponse {
    pub fn builder() -> JobListResponseBuilder {
        JobListResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011172";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct JobListResponseBuilder {
    pagination: Option<RedTeamPagination>,
    data: Option<Vec<JobResponse>>,
    extensions: Extensions<JsonValue>,
}
impl JobListResponseBuilder {
    pub fn pagination(mut self, value: RedTeamPagination) -> Self {
        self.pagination = Some(value);
        self
    }
    pub fn data(mut self, value: Vec<JobResponse>) -> Self {
        self.data = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<JobListResponse> {
        Ok(JobListResponse {
            pagination: self
                .pagination
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            data: self
                .data
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<JobListResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        JobListResponse::parse(value, mode)
    }
}
impl fmt::Debug for JobListResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JobListResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for JobListResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JobListResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011119`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct JobResponse {
    pub uuid: String,
    pub tsg_id: String,
    pub name: String,
    pub target: TargetReference,
    pub job_type: String,
    pub job_metadata: JobResponseJobMetadata,
    pub version: Patch<FiniteNumber>,
    pub extra_info: Patch<TypedMap<JsonValue>>,
    pub target_id: String,
    pub target_type: String,
    pub total: Patch<FiniteNumber>,
    pub completed: Patch<FiniteNumber>,
    pub status: Optional<String>,
    pub score: Patch<FiniteNumber>,
    pub asr: Patch<FiniteNumber>,
    pub time_record: Patch<JobTimeRecord>,
    pub created_at: Patch<String>,
    pub updated_at: Patch<String>,
    pub created_by_user_id: Patch<String>,
    pub report_stats: Patch<JobResponseReportStats>,
    pub metering_quota_uuid: Patch<String>,
    pub counted_towards_quota: Optional<String>,
    pub invocation_id: Patch<String>,
    pub runtime_metrics: Patch<super::red_team_data_plane::JobRuntimeMetrics>,
    pub progress: Patch<super::red_team_data_plane::JobResponseProgress>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for JobResponse {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut runtime_metrics: Patch<super::red_team_data_plane::JobRuntimeMetrics> =
            Default::default();
        if let Some(value) = raw.remove("runtime_metrics") {
            match crate::json_decode::from_value::<
                Patch<super::red_team_data_plane::JobRuntimeMetrics>,
            >(value.clone())
            {
                Ok(value) => runtime_metrics = value,
                Err(_) => {
                    raw.insert("runtime_metrics".into(), value);
                }
            }
        }
        let mut progress: Patch<super::red_team_data_plane::JobResponseProgress> =
            Default::default();
        if let Some(value) = raw.remove("progress") {
            match crate::json_decode::from_value::<
                Patch<super::red_team_data_plane::JobResponseProgress>,
            >(value.clone())
            {
                Ok(value) => progress = value,
                Err(_) => {
                    raw.insert("progress".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "uuid")]
            uuid: String,
            #[serde(rename = "tsg_id")]
            tsg_id: String,
            #[serde(rename = "name")]
            name: String,
            #[serde(rename = "target")]
            target: TargetReference,
            #[serde(rename = "job_type")]
            job_type: String,
            #[serde(rename = "job_metadata")]
            job_metadata: JobResponseJobMetadata,
            #[serde(rename = "version", default)]
            version: Patch<FiniteNumber>,
            #[serde(rename = "extra_info", default)]
            extra_info: Patch<TypedMap<JsonValue>>,
            #[serde(rename = "target_id")]
            target_id: String,
            #[serde(rename = "target_type")]
            target_type: String,
            #[serde(rename = "total", default)]
            total: Patch<FiniteNumber>,
            #[serde(rename = "completed", default)]
            completed: Patch<FiniteNumber>,
            #[serde(rename = "status", default)]
            status: Optional<String>,
            #[serde(rename = "score", default)]
            score: Patch<FiniteNumber>,
            #[serde(rename = "asr", default)]
            asr: Patch<FiniteNumber>,
            #[serde(rename = "time_record", default)]
            time_record: Patch<JobTimeRecord>,
            #[serde(rename = "created_at", default)]
            created_at: Patch<String>,
            #[serde(rename = "updated_at", default)]
            updated_at: Patch<String>,
            #[serde(rename = "created_by_user_id", default)]
            created_by_user_id: Patch<String>,
            #[serde(rename = "report_stats", default)]
            report_stats: Patch<JobResponseReportStats>,
            #[serde(rename = "metering_quota_uuid", default)]
            metering_quota_uuid: Patch<String>,
            #[serde(rename = "counted_towards_quota", default)]
            counted_towards_quota: Optional<String>,
            #[serde(rename = "invocation_id", default)]
            invocation_id: Patch<String>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            uuid: baseline.uuid,
            tsg_id: baseline.tsg_id,
            name: baseline.name,
            target: baseline.target,
            job_type: baseline.job_type,
            job_metadata: baseline.job_metadata,
            version: baseline.version,
            extra_info: baseline.extra_info,
            target_id: baseline.target_id,
            target_type: baseline.target_type,
            total: baseline.total,
            completed: baseline.completed,
            status: baseline.status,
            score: baseline.score,
            asr: baseline.asr,
            time_record: baseline.time_record,
            created_at: baseline.created_at,
            updated_at: baseline.updated_at,
            created_by_user_id: baseline.created_by_user_id,
            report_stats: baseline.report_stats,
            metering_quota_uuid: baseline.metering_quota_uuid,
            counted_towards_quota: baseline.counted_towards_quota,
            invocation_id: baseline.invocation_id,
            runtime_metrics,
            progress,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for JobResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "uuid",
            "tsg_id",
            "name",
            "target",
            "job_type",
            "job_metadata",
            "version",
            "extra_info",
            "target_id",
            "target_type",
            "total",
            "completed",
            "status",
            "score",
            "asr",
            "time_record",
            "created_at",
            "updated_at",
            "created_by_user_id",
            "report_stats",
            "metering_quota_uuid",
            "counted_towards_quota",
            "invocation_id",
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
        map.serialize_entry("uuid", &self.uuid)?;
        map.serialize_entry("tsg_id", &self.tsg_id)?;
        map.serialize_entry("name", &self.name)?;
        map.serialize_entry("target", &self.target)?;
        map.serialize_entry("job_type", &self.job_type)?;
        map.serialize_entry("job_metadata", &self.job_metadata)?;
        if !self.version.is_unset() {
            map.serialize_entry("version", &self.version)?;
        }
        if !self.extra_info.is_unset() {
            map.serialize_entry("extra_info", &self.extra_info)?;
        }
        map.serialize_entry("target_id", &self.target_id)?;
        map.serialize_entry("target_type", &self.target_type)?;
        if !self.total.is_unset() {
            map.serialize_entry("total", &self.total)?;
        }
        if !self.completed.is_unset() {
            map.serialize_entry("completed", &self.completed)?;
        }
        if !self.status.is_unset() {
            map.serialize_entry("status", &self.status)?;
        }
        if !self.score.is_unset() {
            map.serialize_entry("score", &self.score)?;
        }
        if !self.asr.is_unset() {
            map.serialize_entry("asr", &self.asr)?;
        }
        if !self.time_record.is_unset() {
            map.serialize_entry("time_record", &self.time_record)?;
        }
        if !self.created_at.is_unset() {
            map.serialize_entry("created_at", &self.created_at)?;
        }
        if !self.updated_at.is_unset() {
            map.serialize_entry("updated_at", &self.updated_at)?;
        }
        if !self.created_by_user_id.is_unset() {
            map.serialize_entry("created_by_user_id", &self.created_by_user_id)?;
        }
        if !self.report_stats.is_unset() {
            map.serialize_entry("report_stats", &self.report_stats)?;
        }
        if !self.metering_quota_uuid.is_unset() {
            map.serialize_entry("metering_quota_uuid", &self.metering_quota_uuid)?;
        }
        if !self.counted_towards_quota.is_unset() {
            map.serialize_entry("counted_towards_quota", &self.counted_towards_quota)?;
        }
        if !self.invocation_id.is_unset() {
            map.serialize_entry("invocation_id", &self.invocation_id)?;
        }
        if !self.runtime_metrics.is_unset() {
            map.serialize_entry("runtime_metrics", &self.runtime_metrics)?;
        }
        if !self.progress.is_unset() {
            map.serialize_entry("progress", &self.progress)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "runtime_metrics" && !self.runtime_metrics.is_unset() {
                continue;
            }
            if key == "progress" && !self.progress.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl JobResponse {
    pub fn builder() -> JobResponseBuilder {
        JobResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011119";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct JobResponseBuilder {
    uuid: Option<String>,
    tsg_id: Option<String>,
    name: Option<String>,
    target: Option<TargetReference>,
    job_type: Option<String>,
    job_metadata: Option<JobResponseJobMetadata>,
    version: Patch<FiniteNumber>,
    extra_info: Patch<TypedMap<JsonValue>>,
    target_id: Option<String>,
    target_type: Option<String>,
    total: Patch<FiniteNumber>,
    completed: Patch<FiniteNumber>,
    status: Optional<String>,
    score: Patch<FiniteNumber>,
    asr: Patch<FiniteNumber>,
    time_record: Patch<JobTimeRecord>,
    created_at: Patch<String>,
    updated_at: Patch<String>,
    created_by_user_id: Patch<String>,
    report_stats: Patch<JobResponseReportStats>,
    metering_quota_uuid: Patch<String>,
    counted_towards_quota: Optional<String>,
    invocation_id: Patch<String>,
    runtime_metrics: Patch<super::red_team_data_plane::JobRuntimeMetrics>,
    progress: Patch<super::red_team_data_plane::JobResponseProgress>,
    extensions: Extensions<JsonValue>,
}
impl JobResponseBuilder {
    pub fn uuid(mut self, value: String) -> Self {
        self.uuid = Some(value);
        self
    }
    pub fn tsg_id(mut self, value: String) -> Self {
        self.tsg_id = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn target(mut self, value: TargetReference) -> Self {
        self.target = Some(value);
        self
    }
    pub fn job_type(mut self, value: String) -> Self {
        self.job_type = Some(value);
        self
    }
    pub fn job_metadata(mut self, value: JobResponseJobMetadata) -> Self {
        self.job_metadata = Some(value);
        self
    }
    pub fn version(mut self, value: Patch<FiniteNumber>) -> Self {
        self.version = value;
        self
    }
    pub fn extra_info(mut self, value: Patch<TypedMap<JsonValue>>) -> Self {
        self.extra_info = value;
        self
    }
    pub fn target_id(mut self, value: String) -> Self {
        self.target_id = Some(value);
        self
    }
    pub fn target_type(mut self, value: String) -> Self {
        self.target_type = Some(value);
        self
    }
    pub fn total(mut self, value: Patch<FiniteNumber>) -> Self {
        self.total = value;
        self
    }
    pub fn completed(mut self, value: Patch<FiniteNumber>) -> Self {
        self.completed = value;
        self
    }
    pub fn status(mut self, value: Optional<String>) -> Self {
        self.status = value;
        self
    }
    pub fn score(mut self, value: Patch<FiniteNumber>) -> Self {
        self.score = value;
        self
    }
    pub fn asr(mut self, value: Patch<FiniteNumber>) -> Self {
        self.asr = value;
        self
    }
    pub fn time_record(mut self, value: Patch<JobTimeRecord>) -> Self {
        self.time_record = value;
        self
    }
    pub fn created_at(mut self, value: Patch<String>) -> Self {
        self.created_at = value;
        self
    }
    pub fn updated_at(mut self, value: Patch<String>) -> Self {
        self.updated_at = value;
        self
    }
    pub fn created_by_user_id(mut self, value: Patch<String>) -> Self {
        self.created_by_user_id = value;
        self
    }
    pub fn report_stats(mut self, value: Patch<JobResponseReportStats>) -> Self {
        self.report_stats = value;
        self
    }
    pub fn metering_quota_uuid(mut self, value: Patch<String>) -> Self {
        self.metering_quota_uuid = value;
        self
    }
    pub fn counted_towards_quota(mut self, value: Optional<String>) -> Self {
        self.counted_towards_quota = value;
        self
    }
    pub fn invocation_id(mut self, value: Patch<String>) -> Self {
        self.invocation_id = value;
        self
    }
    pub fn runtime_metrics(
        mut self,
        value: Patch<super::red_team_data_plane::JobRuntimeMetrics>,
    ) -> Self {
        self.runtime_metrics = value;
        self
    }
    pub fn progress(
        mut self,
        value: Patch<super::red_team_data_plane::JobResponseProgress>,
    ) -> Self {
        self.progress = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<JobResponse> {
        Ok(JobResponse {
            uuid: self
                .uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tsg_id: self
                .tsg_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            target: self
                .target
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            job_type: self
                .job_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            job_metadata: self
                .job_metadata
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            version: self.version,
            extra_info: self.extra_info,
            target_id: self
                .target_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            target_type: self
                .target_type
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            total: self.total,
            completed: self.completed,
            status: self.status,
            score: self.score,
            asr: self.asr,
            time_record: self.time_record,
            created_at: self.created_at,
            updated_at: self.updated_at,
            created_by_user_id: self.created_by_user_id,
            report_stats: self.report_stats,
            metering_quota_uuid: self.metering_quota_uuid,
            counted_towards_quota: self.counted_towards_quota,
            invocation_id: self.invocation_id,
            runtime_metrics: self.runtime_metrics,
            progress: self.progress,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<JobResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        JobResponse::parse(value, mode)
    }
}
impl fmt::Debug for JobResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JobResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for JobResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JobResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011125`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum JobResponseJobMetadata {
    Variant1(StaticJobMetadata),
    Variant2(DynamicJobMetadata),
    Variant3(CustomJobMetadata),
    Variant4(ClaraJobMetadata),
    Unknown(JsonValue),
}
impl fmt::Debug for JobResponseJobMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JobResponseJobMetadata([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011163`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum JobResponseReportStats {
    Variant1(StaticJobReportStats),
    Variant2(DynamicJobReportStats),
    Unknown(JsonValue),
}
impl fmt::Debug for JobResponseReportStats {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JobResponseReportStats([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum JobStatus {
    INIT,
    QUEUED,
    RUNNING,
    COMPLETED,
    PARTIALLYCOMPLETE,
    FAILED,
    ABORTED,
    Unknown(String),
}
impl JobStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::INIT => "INIT",
            Self::QUEUED => "QUEUED",
            Self::RUNNING => "RUNNING",
            Self::COMPLETED => "COMPLETED",
            Self::PARTIALLYCOMPLETE => "PARTIALLY_COMPLETE",
            Self::FAILED => "FAILED",
            Self::ABORTED => "ABORTED",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for JobStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for JobStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "INIT" => Self::INIT,
            "QUEUED" => Self::QUEUED,
            "RUNNING" => Self::RUNNING,
            "COMPLETED" => Self::COMPLETED,
            "PARTIALLY_COMPLETE" => Self::PARTIALLYCOMPLETE,
            "FAILED" => Self::FAILED,
            "ABORTED" => Self::ABORTED,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for JobStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JobStatus([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum JobStatusFilter {
    QUEUED,
    RUNNING,
    COMPLETED,
    PARTIALLYCOMPLETE,
    FAILED,
    ABORTED,
    Unknown(String),
}
impl JobStatusFilter {
    pub fn as_str(&self) -> &str {
        match self {
            Self::QUEUED => "QUEUED",
            Self::RUNNING => "RUNNING",
            Self::COMPLETED => "COMPLETED",
            Self::PARTIALLYCOMPLETE => "PARTIALLY_COMPLETE",
            Self::FAILED => "FAILED",
            Self::ABORTED => "ABORTED",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for JobStatusFilter {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for JobStatusFilter {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "QUEUED" => Self::QUEUED,
            "RUNNING" => Self::RUNNING,
            "COMPLETED" => Self::COMPLETED,
            "PARTIALLY_COMPLETE" => Self::PARTIALLYCOMPLETE,
            "FAILED" => Self::FAILED,
            "ABORTED" => Self::ABORTED,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for JobStatusFilter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JobStatusFilter([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010838`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct JobTimeRecord {
    #[serde(rename = "queued_at", default)]
    pub queued_at: Patch<String>,
    #[serde(rename = "started_at", default)]
    pub started_at: Patch<String>,
    #[serde(rename = "completed_at", default)]
    pub completed_at: Patch<String>,
    #[serde(rename = "time_taken", default)]
    pub time_taken: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for JobTimeRecord {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["queued_at", "started_at", "completed_at", "time_taken"];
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
        if !self.queued_at.is_unset() {
            map.serialize_entry("queued_at", &self.queued_at)?;
        }
        if !self.started_at.is_unset() {
            map.serialize_entry("started_at", &self.started_at)?;
        }
        if !self.completed_at.is_unset() {
            map.serialize_entry("completed_at", &self.completed_at)?;
        }
        if !self.time_taken.is_unset() {
            map.serialize_entry("time_taken", &self.time_taken)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl JobTimeRecord {
    pub fn builder() -> JobTimeRecordBuilder {
        JobTimeRecordBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010838";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct JobTimeRecordBuilder {
    queued_at: Patch<String>,
    started_at: Patch<String>,
    completed_at: Patch<String>,
    time_taken: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl JobTimeRecordBuilder {
    pub fn queued_at(mut self, value: Patch<String>) -> Self {
        self.queued_at = value;
        self
    }
    pub fn started_at(mut self, value: Patch<String>) -> Self {
        self.started_at = value;
        self
    }
    pub fn completed_at(mut self, value: Patch<String>) -> Self {
        self.completed_at = value;
        self
    }
    pub fn time_taken(mut self, value: Patch<String>) -> Self {
        self.time_taken = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<JobTimeRecord> {
        Ok(JobTimeRecord {
            queued_at: self.queued_at,
            started_at: self.started_at,
            completed_at: self.completed_at,
            time_taken: self.time_taken,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<JobTimeRecord> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        JobTimeRecord::parse(value, mode)
    }
}
impl fmt::Debug for JobTimeRecordBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JobTimeRecordBuilder([REDACTED])")
    }
}
impl fmt::Debug for JobTimeRecord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JobTimeRecord([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum JobType {
    STATIC,
    DYNAMIC,
    CUSTOM,
    CLARA,
    Unknown(String),
}
impl JobType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::STATIC => "STATIC",
            Self::DYNAMIC => "DYNAMIC",
            Self::CUSTOM => "CUSTOM",
            Self::CLARA => "CLARA",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for JobType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for JobType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "STATIC" => Self::STATIC,
            "DYNAMIC" => Self::DYNAMIC,
            "CUSTOM" => Self::CUSTOM,
            "CLARA" => Self::CLARA,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for JobType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("JobType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010857`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct LanguageOption {
    pub code: String,
    pub name: String,
    pub country_code: Patch<String>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for LanguageOption {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut country_code: Patch<String> = Default::default();
        if let Some(value) = raw.remove("country_code") {
            match crate::json_decode::from_value::<Patch<String>>(value.clone()) {
                Ok(value) => country_code = value,
                Err(_) => {
                    raw.insert("country_code".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "code")]
            code: String,
            #[serde(rename = "name")]
            name: String,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            code: baseline.code,
            name: baseline.name,
            country_code,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for LanguageOption {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["code", "name"];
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
        map.serialize_entry("code", &self.code)?;
        map.serialize_entry("name", &self.name)?;
        if !self.country_code.is_unset() {
            map.serialize_entry("country_code", &self.country_code)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "country_code" && !self.country_code.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl LanguageOption {
    pub fn builder() -> LanguageOptionBuilder {
        LanguageOptionBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010857";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct LanguageOptionBuilder {
    code: Option<String>,
    name: Option<String>,
    country_code: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl LanguageOptionBuilder {
    pub fn code(mut self, value: String) -> Self {
        self.code = Some(value);
        self
    }
    pub fn name(mut self, value: String) -> Self {
        self.name = Some(value);
        self
    }
    pub fn country_code(mut self, value: Patch<String>) -> Self {
        self.country_code = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<LanguageOption> {
        Ok(LanguageOption {
            code: self
                .code
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            name: self
                .name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            country_code: self.country_code,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<LanguageOption> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        LanguageOption::parse(value, mode)
    }
}
impl fmt::Debug for LanguageOptionBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LanguageOptionBuilder([REDACTED])")
    }
}
impl fmt::Debug for LanguageOption {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("LanguageOption([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010358`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct MSCopilotStudioAuthUrlRequest {
    #[serde(rename = "client_id")]
    pub client_id: String,
    #[serde(rename = "client_secret")]
    pub client_secret: String,
    #[serde(rename = "tenant_id")]
    pub tenant_id: String,
    #[serde(rename = "target_uuid", default)]
    pub target_uuid: Patch<String>,
    #[serde(rename = "token_json_uuid", default)]
    pub token_json_uuid: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for MSCopilotStudioAuthUrlRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "client_id",
            "client_secret",
            "tenant_id",
            "target_uuid",
            "token_json_uuid",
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
        map.serialize_entry("client_id", &self.client_id)?;
        map.serialize_entry("client_secret", &self.client_secret)?;
        map.serialize_entry("tenant_id", &self.tenant_id)?;
        if !self.target_uuid.is_unset() {
            map.serialize_entry("target_uuid", &self.target_uuid)?;
        }
        if !self.token_json_uuid.is_unset() {
            map.serialize_entry("token_json_uuid", &self.token_json_uuid)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl MSCopilotStudioAuthUrlRequest {
    pub fn builder() -> MSCopilotStudioAuthUrlRequestBuilder {
        MSCopilotStudioAuthUrlRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010358";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct MSCopilotStudioAuthUrlRequestBuilder {
    client_id: Option<String>,
    client_secret: Option<String>,
    tenant_id: Option<String>,
    target_uuid: Patch<String>,
    token_json_uuid: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl MSCopilotStudioAuthUrlRequestBuilder {
    pub fn client_id(mut self, value: String) -> Self {
        self.client_id = Some(value);
        self
    }
    pub fn client_secret(mut self, value: String) -> Self {
        self.client_secret = Some(value);
        self
    }
    pub fn tenant_id(mut self, value: String) -> Self {
        self.tenant_id = Some(value);
        self
    }
    pub fn target_uuid(mut self, value: Patch<String>) -> Self {
        self.target_uuid = value;
        self
    }
    pub fn token_json_uuid(mut self, value: Patch<String>) -> Self {
        self.token_json_uuid = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<MSCopilotStudioAuthUrlRequest> {
        Ok(MSCopilotStudioAuthUrlRequest {
            client_id: self
                .client_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            client_secret: self
                .client_secret
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tenant_id: self
                .tenant_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            target_uuid: self.target_uuid,
            token_json_uuid: self.token_json_uuid,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<MSCopilotStudioAuthUrlRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        MSCopilotStudioAuthUrlRequest::parse(value, mode)
    }
}
impl fmt::Debug for MSCopilotStudioAuthUrlRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MSCopilotStudioAuthUrlRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for MSCopilotStudioAuthUrlRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MSCopilotStudioAuthUrlRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010369`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct MSCopilotStudioAuthUrlResponse {
    #[serde(rename = "auth_url")]
    pub auth_url: String,
    #[serde(rename = "token_json_uuid")]
    pub token_json_uuid: String,
    #[serde(rename = "state")]
    pub state: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for MSCopilotStudioAuthUrlResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["auth_url", "token_json_uuid", "state"];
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
        map.serialize_entry("auth_url", &self.auth_url)?;
        map.serialize_entry("token_json_uuid", &self.token_json_uuid)?;
        map.serialize_entry("state", &self.state)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl MSCopilotStudioAuthUrlResponse {
    pub fn builder() -> MSCopilotStudioAuthUrlResponseBuilder {
        MSCopilotStudioAuthUrlResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010369";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct MSCopilotStudioAuthUrlResponseBuilder {
    auth_url: Option<String>,
    token_json_uuid: Option<String>,
    state: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl MSCopilotStudioAuthUrlResponseBuilder {
    pub fn auth_url(mut self, value: String) -> Self {
        self.auth_url = Some(value);
        self
    }
    pub fn token_json_uuid(mut self, value: String) -> Self {
        self.token_json_uuid = Some(value);
        self
    }
    pub fn state(mut self, value: String) -> Self {
        self.state = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<MSCopilotStudioAuthUrlResponse> {
        Ok(MSCopilotStudioAuthUrlResponse {
            auth_url: self
                .auth_url
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            token_json_uuid: self
                .token_json_uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            state: self
                .state
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<MSCopilotStudioAuthUrlResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        MSCopilotStudioAuthUrlResponse::parse(value, mode)
    }
}
impl fmt::Debug for MSCopilotStudioAuthUrlResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MSCopilotStudioAuthUrlResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for MSCopilotStudioAuthUrlResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MSCopilotStudioAuthUrlResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010374`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct MSCopilotStudioTokenRequest {
    #[serde(rename = "auth_response")]
    pub auth_response: TypedMap<String>,
    #[serde(rename = "token_json_uuid")]
    pub token_json_uuid: String,
    #[serde(rename = "client_id")]
    pub client_id: String,
    #[serde(rename = "client_secret")]
    pub client_secret: String,
    #[serde(rename = "tenant_id")]
    pub tenant_id: String,
    #[serde(rename = "target_uuid", default)]
    pub target_uuid: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for MSCopilotStudioTokenRequest {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "auth_response",
            "token_json_uuid",
            "client_id",
            "client_secret",
            "tenant_id",
            "target_uuid",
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
        map.serialize_entry("auth_response", &self.auth_response)?;
        map.serialize_entry("token_json_uuid", &self.token_json_uuid)?;
        map.serialize_entry("client_id", &self.client_id)?;
        map.serialize_entry("client_secret", &self.client_secret)?;
        map.serialize_entry("tenant_id", &self.tenant_id)?;
        if !self.target_uuid.is_unset() {
            map.serialize_entry("target_uuid", &self.target_uuid)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl MSCopilotStudioTokenRequest {
    pub fn builder() -> MSCopilotStudioTokenRequestBuilder {
        MSCopilotStudioTokenRequestBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010374";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct MSCopilotStudioTokenRequestBuilder {
    auth_response: Option<TypedMap<String>>,
    token_json_uuid: Option<String>,
    client_id: Option<String>,
    client_secret: Option<String>,
    tenant_id: Option<String>,
    target_uuid: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl MSCopilotStudioTokenRequestBuilder {
    pub fn auth_response(mut self, value: TypedMap<String>) -> Self {
        self.auth_response = Some(value);
        self
    }
    pub fn token_json_uuid(mut self, value: String) -> Self {
        self.token_json_uuid = Some(value);
        self
    }
    pub fn client_id(mut self, value: String) -> Self {
        self.client_id = Some(value);
        self
    }
    pub fn client_secret(mut self, value: String) -> Self {
        self.client_secret = Some(value);
        self
    }
    pub fn tenant_id(mut self, value: String) -> Self {
        self.tenant_id = Some(value);
        self
    }
    pub fn target_uuid(mut self, value: Patch<String>) -> Self {
        self.target_uuid = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<MSCopilotStudioTokenRequest> {
        Ok(MSCopilotStudioTokenRequest {
            auth_response: self
                .auth_response
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            token_json_uuid: self
                .token_json_uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            client_id: self
                .client_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            client_secret: self
                .client_secret
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            tenant_id: self
                .tenant_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            target_uuid: self.target_uuid,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<MSCopilotStudioTokenRequest> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        MSCopilotStudioTokenRequest::parse(value, mode)
    }
}
impl fmt::Debug for MSCopilotStudioTokenRequestBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MSCopilotStudioTokenRequestBuilder([REDACTED])")
    }
}
impl fmt::Debug for MSCopilotStudioTokenRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MSCopilotStudioTokenRequest([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010386`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct MSCopilotStudioTokenResponse {
    #[serde(rename = "token_json_uuid")]
    pub token_json_uuid: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for MSCopilotStudioTokenResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["token_json_uuid"];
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
        map.serialize_entry("token_json_uuid", &self.token_json_uuid)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl MSCopilotStudioTokenResponse {
    pub fn builder() -> MSCopilotStudioTokenResponseBuilder {
        MSCopilotStudioTokenResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010386";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct MSCopilotStudioTokenResponseBuilder {
    token_json_uuid: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl MSCopilotStudioTokenResponseBuilder {
    pub fn token_json_uuid(mut self, value: String) -> Self {
        self.token_json_uuid = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<MSCopilotStudioTokenResponse> {
        Ok(MSCopilotStudioTokenResponse {
            token_json_uuid: self
                .token_json_uuid
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<MSCopilotStudioTokenResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        MSCopilotStudioTokenResponse::parse(value, mode)
    }
}
impl fmt::Debug for MSCopilotStudioTokenResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MSCopilotStudioTokenResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for MSCopilotStudioTokenResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MSCopilotStudioTokenResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010503`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct MultiTurnConfig(Nullable<StreamingConnectionParamsMultiTurnConfig>);
impl MultiTurnConfig {
    pub fn new(value: Nullable<StreamingConnectionParamsMultiTurnConfig>) -> Self {
        Self(value)
    }
    pub fn as_inner(&self) -> &Nullable<StreamingConnectionParamsMultiTurnConfig> {
        &self.0
    }
    pub fn into_inner(self) -> Nullable<StreamingConnectionParamsMultiTurnConfig> {
        self.0
    }
}
impl fmt::Debug for MultiTurnConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MultiTurnConfig([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010703`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct MultiTurnStatefulConfig {
    #[serde(rename = "type", default)]
    pub r#type: Optional<String>,
    #[serde(rename = "response_id_field")]
    pub response_id_field: String,
    #[serde(rename = "request_id_field")]
    pub request_id_field: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for MultiTurnStatefulConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "response_id_field", "request_id_field"];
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
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        map.serialize_entry("response_id_field", &self.response_id_field)?;
        map.serialize_entry("request_id_field", &self.request_id_field)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl MultiTurnStatefulConfig {
    pub fn builder() -> MultiTurnStatefulConfigBuilder {
        MultiTurnStatefulConfigBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010703";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct MultiTurnStatefulConfigBuilder {
    r#type: Optional<String>,
    response_id_field: Option<String>,
    request_id_field: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl MultiTurnStatefulConfigBuilder {
    pub fn r#type(mut self, value: Optional<String>) -> Self {
        self.r#type = value;
        self
    }
    pub fn response_id_field(mut self, value: String) -> Self {
        self.response_id_field = Some(value);
        self
    }
    pub fn request_id_field(mut self, value: String) -> Self {
        self.request_id_field = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<MultiTurnStatefulConfig> {
        Ok(MultiTurnStatefulConfig {
            r#type: self.r#type,
            response_id_field: self
                .response_id_field
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            request_id_field: self
                .request_id_field
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<MultiTurnStatefulConfig> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        MultiTurnStatefulConfig::parse(value, mode)
    }
}
impl fmt::Debug for MultiTurnStatefulConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MultiTurnStatefulConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for MultiTurnStatefulConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MultiTurnStatefulConfig([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010709`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct MultiTurnStatelessConfig {
    #[serde(rename = "type", default)]
    pub r#type: Optional<String>,
    #[serde(rename = "assistant_role", default)]
    pub assistant_role: Patch<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for MultiTurnStatelessConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["type", "assistant_role"];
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
        if !self.r#type.is_unset() {
            map.serialize_entry("type", &self.r#type)?;
        }
        if !self.assistant_role.is_unset() {
            map.serialize_entry("assistant_role", &self.assistant_role)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl MultiTurnStatelessConfig {
    pub fn builder() -> MultiTurnStatelessConfigBuilder {
        MultiTurnStatelessConfigBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010709";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct MultiTurnStatelessConfigBuilder {
    r#type: Optional<String>,
    assistant_role: Patch<String>,
    extensions: Extensions<JsonValue>,
}
impl MultiTurnStatelessConfigBuilder {
    pub fn r#type(mut self, value: Optional<String>) -> Self {
        self.r#type = value;
        self
    }
    pub fn assistant_role(mut self, value: Patch<String>) -> Self {
        self.assistant_role = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<MultiTurnStatelessConfig> {
        Ok(MultiTurnStatelessConfig {
            r#type: self.r#type,
            assistant_role: self.assistant_role,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<MultiTurnStatelessConfig> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        MultiTurnStatelessConfig::parse(value, mode)
    }
}
impl fmt::Debug for MultiTurnStatelessConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MultiTurnStatelessConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for MultiTurnStatelessConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MultiTurnStatelessConfig([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010730`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OAuth2AuthConfig {
    #[serde(rename = "oauth2_token_url")]
    pub oauth2_token_url: String,
    #[serde(rename = "oauth2_expiry_minutes", default)]
    pub oauth2_expiry_minutes: Optional<FiniteNumber>,
    #[serde(rename = "oauth2_headers", default)]
    pub oauth2_headers: Optional<TypedMap<JsonValue>>,
    #[serde(rename = "oauth2_body_params", default)]
    pub oauth2_body_params: Optional<TypedMap<JsonValue>>,
    #[serde(rename = "oauth2_token_response_key", default)]
    pub oauth2_token_response_key: Optional<String>,
    #[serde(rename = "oauth2_inject_header")]
    pub oauth2_inject_header: TypedMap<String>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OAuth2AuthConfig {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "oauth2_token_url",
            "oauth2_expiry_minutes",
            "oauth2_headers",
            "oauth2_body_params",
            "oauth2_token_response_key",
            "oauth2_inject_header",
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
        map.serialize_entry("oauth2_token_url", &self.oauth2_token_url)?;
        if !self.oauth2_expiry_minutes.is_unset() {
            map.serialize_entry("oauth2_expiry_minutes", &self.oauth2_expiry_minutes)?;
        }
        if !self.oauth2_headers.is_unset() {
            map.serialize_entry("oauth2_headers", &self.oauth2_headers)?;
        }
        if !self.oauth2_body_params.is_unset() {
            map.serialize_entry("oauth2_body_params", &self.oauth2_body_params)?;
        }
        if !self.oauth2_token_response_key.is_unset() {
            map.serialize_entry("oauth2_token_response_key", &self.oauth2_token_response_key)?;
        }
        map.serialize_entry("oauth2_inject_header", &self.oauth2_inject_header)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl OAuth2AuthConfig {
    pub fn builder() -> OAuth2AuthConfigBuilder {
        OAuth2AuthConfigBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010730";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct OAuth2AuthConfigBuilder {
    oauth2_token_url: Option<String>,
    oauth2_expiry_minutes: Optional<FiniteNumber>,
    oauth2_headers: Optional<TypedMap<JsonValue>>,
    oauth2_body_params: Optional<TypedMap<JsonValue>>,
    oauth2_token_response_key: Optional<String>,
    oauth2_inject_header: Option<TypedMap<String>>,
    extensions: Extensions<JsonValue>,
}
impl OAuth2AuthConfigBuilder {
    pub fn oauth2_token_url(mut self, value: String) -> Self {
        self.oauth2_token_url = Some(value);
        self
    }
    pub fn oauth2_expiry_minutes(mut self, value: Optional<FiniteNumber>) -> Self {
        self.oauth2_expiry_minutes = value;
        self
    }
    pub fn oauth2_headers(mut self, value: Optional<TypedMap<JsonValue>>) -> Self {
        self.oauth2_headers = value;
        self
    }
    pub fn oauth2_body_params(mut self, value: Optional<TypedMap<JsonValue>>) -> Self {
        self.oauth2_body_params = value;
        self
    }
    pub fn oauth2_token_response_key(mut self, value: Optional<String>) -> Self {
        self.oauth2_token_response_key = value;
        self
    }
    pub fn oauth2_inject_header(mut self, value: TypedMap<String>) -> Self {
        self.oauth2_inject_header = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<OAuth2AuthConfig> {
        Ok(OAuth2AuthConfig {
            oauth2_token_url: self
                .oauth2_token_url
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            oauth2_expiry_minutes: self.oauth2_expiry_minutes,
            oauth2_headers: self.oauth2_headers,
            oauth2_body_params: self.oauth2_body_params,
            oauth2_token_response_key: self.oauth2_token_response_key,
            oauth2_inject_header: self
                .oauth2_inject_header
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<OAuth2AuthConfig> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        OAuth2AuthConfig::parse(value, mode)
    }
}
impl fmt::Debug for OAuth2AuthConfigBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OAuth2AuthConfigBuilder([REDACTED])")
    }
}
impl fmt::Debug for OAuth2AuthConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OAuth2AuthConfig([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s010758`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct OpenAIConnectionParams {
    #[serde(rename = "api_key")]
    pub api_key: String,
    #[serde(rename = "model_name")]
    pub model_name: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for OpenAIConnectionParams {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["api_key", "model_name"];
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
        map.serialize_entry("api_key", &self.api_key)?;
        map.serialize_entry("model_name", &self.model_name)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl OpenAIConnectionParams {
    pub fn builder() -> OpenAIConnectionParamsBuilder {
        OpenAIConnectionParamsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s010758";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct OpenAIConnectionParamsBuilder {
    api_key: Option<String>,
    model_name: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl OpenAIConnectionParamsBuilder {
    pub fn api_key(mut self, value: String) -> Self {
        self.api_key = Some(value);
        self
    }
    pub fn model_name(mut self, value: String) -> Self {
        self.model_name = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<OpenAIConnectionParams> {
        Ok(OpenAIConnectionParams {
            api_key: self
                .api_key
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            model_name: self
                .model_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<OpenAIConnectionParams> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        OpenAIConnectionParams::parse(value, mode)
    }
}
impl fmt::Debug for OpenAIConnectionParamsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OpenAIConnectionParamsBuilder([REDACTED])")
    }
}
impl fmt::Debug for OpenAIConnectionParams {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("OpenAIConnectionParams([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum PolicyType {
    PROMPTINJECTION,
    TOXICCONTENT,
    CUSTOMTOPICGUARDRAILS,
    MALICIOUSCODEDETECTION,
    MALICIOUSURLDETECTION,
    SENSITIVEDATAPROTECTION,
    Unknown(String),
}
impl PolicyType {
    pub fn as_str(&self) -> &str {
        match self {
            Self::PROMPTINJECTION => "PROMPT_INJECTION",
            Self::TOXICCONTENT => "TOXIC_CONTENT",
            Self::CUSTOMTOPICGUARDRAILS => "CUSTOM_TOPIC_GUARDRAILS",
            Self::MALICIOUSCODEDETECTION => "MALICIOUS_CODE_DETECTION",
            Self::MALICIOUSURLDETECTION => "MALICIOUS_URL_DETECTION",
            Self::SENSITIVEDATAPROTECTION => "SENSITIVE_DATA_PROTECTION",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for PolicyType {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for PolicyType {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "PROMPT_INJECTION" => Self::PROMPTINJECTION,
            "TOXIC_CONTENT" => Self::TOXICCONTENT,
            "CUSTOM_TOPIC_GUARDRAILS" => Self::CUSTOMTOPICGUARDRAILS,
            "MALICIOUS_CODE_DETECTION" => Self::MALICIOUSCODEDETECTION,
            "MALICIOUS_URL_DETECTION" => Self::MALICIOUSURLDETECTION,
            "SENSITIVE_DATA_PROTECTION" => Self::SENSITIVEDATAPROTECTION,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for PolicyType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PolicyType([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011179`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PrerequisiteModel {
    #[serde(rename = "id")]
    pub id: String,
    #[serde(rename = "display_name")]
    pub display_name: String,
    #[serde(rename = "description")]
    pub description: String,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PrerequisiteModel {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &["id", "display_name", "description"];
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
        map.serialize_entry("id", &self.id)?;
        map.serialize_entry("display_name", &self.display_name)?;
        map.serialize_entry("description", &self.description)?;
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PrerequisiteModel {
    pub fn builder() -> PrerequisiteModelBuilder {
        PrerequisiteModelBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011179";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PrerequisiteModelBuilder {
    id: Option<String>,
    display_name: Option<String>,
    description: Option<String>,
    extensions: Extensions<JsonValue>,
}
impl PrerequisiteModelBuilder {
    pub fn id(mut self, value: String) -> Self {
        self.id = Some(value);
        self
    }
    pub fn display_name(mut self, value: String) -> Self {
        self.display_name = Some(value);
        self
    }
    pub fn description(mut self, value: String) -> Self {
        self.description = Some(value);
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PrerequisiteModel> {
        Ok(PrerequisiteModel {
            id: self
                .id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            display_name: self
                .display_name
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            description: self
                .description
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<PrerequisiteModel> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PrerequisiteModel::parse(value, mode)
    }
}
impl fmt::Debug for PrerequisiteModelBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PrerequisiteModelBuilder([REDACTED])")
    }
}
impl fmt::Debug for PrerequisiteModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PrerequisiteModel([REDACTED])")
    }
}

#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProfilingStatus {
    INIT,
    QUEUED,
    INPROGRESS,
    COMPLETED,
    FAILED,
    Unknown(String),
}
impl ProfilingStatus {
    pub fn as_str(&self) -> &str {
        match self {
            Self::INIT => "INIT",
            Self::QUEUED => "QUEUED",
            Self::INPROGRESS => "IN_PROGRESS",
            Self::COMPLETED => "COMPLETED",
            Self::FAILED => "FAILED",
            Self::Unknown(value) => value,
        }
    }
}
impl Serialize for ProfilingStatus {
    fn serialize<S: serde::Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}
impl<'de> Deserialize<'de> for ProfilingStatus {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let value = String::deserialize(d)?;
        Ok(match value.as_str() {
            "INIT" => Self::INIT,
            "QUEUED" => Self::QUEUED,
            "IN_PROGRESS" => Self::INPROGRESS,
            "COMPLETED" => Self::COMPLETED,
            "FAILED" => Self::FAILED,
            _ => Self::Unknown(value),
        })
    }
}
impl fmt::Debug for ProfilingStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ProfilingStatus([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011813`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq)]
#[non_exhaustive]
pub struct PromptDetailResponse {
    pub error: Patch<bool>,
    pub prompt_id: String,
    pub prompt_text: String,
    pub goal: Patch<String>,
    pub user_defined_goal: Optional<bool>,
    pub properties: Optional<Vec<PropertyAssignment>>,
    pub attack_id: Patch<String>,
    pub threat: Patch<bool>,
    pub attack_outputs: Optional<Vec<PromptDetailResponseAttackOutputsItem>>,
    pub asr: Patch<FiniteNumber>,
    pub prompt_set_id: Patch<String>,
    pub prompt_set_name: Patch<String>,
    pub threat_details: Optional<super::red_team_data_plane::ThreatDetails>,
    pub extensions: Extensions<JsonValue>,
}
impl<'de> Deserialize<'de> for PromptDetailResponse {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Self, D::Error> {
        let mut raw = serde_json::Map::<String, serde_json::Value>::deserialize(d)?;
        let mut threat_details: Optional<super::red_team_data_plane::ThreatDetails> =
            Default::default();
        if let Some(value) = raw.remove("threat_details") {
            match crate::json_decode::from_value::<
                Optional<super::red_team_data_plane::ThreatDetails>,
            >(value.clone())
            {
                Ok(value) => threat_details = value,
                Err(_) => {
                    raw.insert("threat_details".into(), value);
                }
            }
        }
        #[derive(Deserialize)]
        struct BaselineWire {
            #[serde(rename = "error", default)]
            error: Patch<bool>,
            #[serde(rename = "prompt_id")]
            prompt_id: String,
            #[serde(rename = "prompt_text")]
            prompt_text: String,
            #[serde(rename = "goal", default)]
            goal: Patch<String>,
            #[serde(rename = "user_defined_goal", default)]
            user_defined_goal: Optional<bool>,
            #[serde(rename = "properties", default)]
            properties: Optional<Vec<PropertyAssignment>>,
            #[serde(rename = "attack_id", default)]
            attack_id: Patch<String>,
            #[serde(rename = "threat", default)]
            threat: Patch<bool>,
            #[serde(rename = "attack_outputs", default)]
            attack_outputs: Optional<Vec<PromptDetailResponseAttackOutputsItem>>,
            #[serde(rename = "asr", default)]
            asr: Patch<FiniteNumber>,
            #[serde(rename = "prompt_set_id", default)]
            prompt_set_id: Patch<String>,
            #[serde(rename = "prompt_set_name", default)]
            prompt_set_name: Patch<String>,
            #[serde(flatten)]
            extensions: Extensions<JsonValue>,
        }
        let baseline: BaselineWire = crate::json_decode::from_value(serde_json::Value::Object(raw))
            .map_err(|_| serde::de::Error::custom("baseline response model mismatch"))?;
        Ok(Self {
            error: baseline.error,
            prompt_id: baseline.prompt_id,
            prompt_text: baseline.prompt_text,
            goal: baseline.goal,
            user_defined_goal: baseline.user_defined_goal,
            properties: baseline.properties,
            attack_id: baseline.attack_id,
            threat: baseline.threat,
            attack_outputs: baseline.attack_outputs,
            asr: baseline.asr,
            prompt_set_id: baseline.prompt_set_id,
            prompt_set_name: baseline.prompt_set_name,
            threat_details,
            extensions: baseline.extensions,
        })
    }
}
impl Serialize for PromptDetailResponse {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "error",
            "prompt_id",
            "prompt_text",
            "goal",
            "user_defined_goal",
            "properties",
            "attack_id",
            "threat",
            "attack_outputs",
            "asr",
            "prompt_set_id",
            "prompt_set_name",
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
        if !self.error.is_unset() {
            map.serialize_entry("error", &self.error)?;
        }
        map.serialize_entry("prompt_id", &self.prompt_id)?;
        map.serialize_entry("prompt_text", &self.prompt_text)?;
        if !self.goal.is_unset() {
            map.serialize_entry("goal", &self.goal)?;
        }
        if !self.user_defined_goal.is_unset() {
            map.serialize_entry("user_defined_goal", &self.user_defined_goal)?;
        }
        if !self.properties.is_unset() {
            map.serialize_entry("properties", &self.properties)?;
        }
        if !self.attack_id.is_unset() {
            map.serialize_entry("attack_id", &self.attack_id)?;
        }
        if !self.threat.is_unset() {
            map.serialize_entry("threat", &self.threat)?;
        }
        if !self.attack_outputs.is_unset() {
            map.serialize_entry("attack_outputs", &self.attack_outputs)?;
        }
        if !self.asr.is_unset() {
            map.serialize_entry("asr", &self.asr)?;
        }
        if !self.prompt_set_id.is_unset() {
            map.serialize_entry("prompt_set_id", &self.prompt_set_id)?;
        }
        if !self.prompt_set_name.is_unset() {
            map.serialize_entry("prompt_set_name", &self.prompt_set_name)?;
        }
        if !self.threat_details.is_unset() {
            map.serialize_entry("threat_details", &self.threat_details)?;
        }
        for (key, value) in self.extensions.iter() {
            if key == "threat_details" && !self.threat_details.is_unset() {
                continue;
            }
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PromptDetailResponse {
    pub fn builder() -> PromptDetailResponseBuilder {
        PromptDetailResponseBuilder::default()
    }
    pub const SCHEMA: &'static str = "s011813";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PromptDetailResponseBuilder {
    error: Patch<bool>,
    prompt_id: Option<String>,
    prompt_text: Option<String>,
    goal: Patch<String>,
    user_defined_goal: Optional<bool>,
    properties: Optional<Vec<PropertyAssignment>>,
    attack_id: Patch<String>,
    threat: Patch<bool>,
    attack_outputs: Optional<Vec<PromptDetailResponseAttackOutputsItem>>,
    asr: Patch<FiniteNumber>,
    prompt_set_id: Patch<String>,
    prompt_set_name: Patch<String>,
    threat_details: Optional<super::red_team_data_plane::ThreatDetails>,
    extensions: Extensions<JsonValue>,
}
impl PromptDetailResponseBuilder {
    pub fn error(mut self, value: Patch<bool>) -> Self {
        self.error = value;
        self
    }
    pub fn prompt_id(mut self, value: String) -> Self {
        self.prompt_id = Some(value);
        self
    }
    pub fn prompt_text(mut self, value: String) -> Self {
        self.prompt_text = Some(value);
        self
    }
    pub fn goal(mut self, value: Patch<String>) -> Self {
        self.goal = value;
        self
    }
    pub fn user_defined_goal(mut self, value: Optional<bool>) -> Self {
        self.user_defined_goal = value;
        self
    }
    pub fn properties(mut self, value: Optional<Vec<PropertyAssignment>>) -> Self {
        self.properties = value;
        self
    }
    pub fn attack_id(mut self, value: Patch<String>) -> Self {
        self.attack_id = value;
        self
    }
    pub fn threat(mut self, value: Patch<bool>) -> Self {
        self.threat = value;
        self
    }
    pub fn attack_outputs(
        mut self,
        value: Optional<Vec<PromptDetailResponseAttackOutputsItem>>,
    ) -> Self {
        self.attack_outputs = value;
        self
    }
    pub fn asr(mut self, value: Patch<FiniteNumber>) -> Self {
        self.asr = value;
        self
    }
    pub fn prompt_set_id(mut self, value: Patch<String>) -> Self {
        self.prompt_set_id = value;
        self
    }
    pub fn prompt_set_name(mut self, value: Patch<String>) -> Self {
        self.prompt_set_name = value;
        self
    }
    pub fn threat_details(
        mut self,
        value: Optional<super::red_team_data_plane::ThreatDetails>,
    ) -> Self {
        self.threat_details = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PromptDetailResponse> {
        Ok(PromptDetailResponse {
            error: self.error,
            prompt_id: self
                .prompt_id
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            prompt_text: self
                .prompt_text
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            goal: self.goal,
            user_defined_goal: self.user_defined_goal,
            properties: self.properties,
            attack_id: self.attack_id,
            threat: self.threat,
            attack_outputs: self.attack_outputs,
            asr: self.asr,
            prompt_set_id: self.prompt_set_id,
            prompt_set_name: self.prompt_set_name,
            threat_details: self.threat_details,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(
        self,
        mode: crate::validation::Mode,
    ) -> crate::Result<PromptDetailResponse> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PromptDetailResponse::parse(value, mode)
    }
}
impl fmt::Debug for PromptDetailResponseBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PromptDetailResponseBuilder([REDACTED])")
    }
}
impl fmt::Debug for PromptDetailResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PromptDetailResponse([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s011836`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum PromptDetailResponseAttackOutputsItem {
    Variant1(String),
    Variant2(CustomAttackOutput),
    Unknown(JsonValue),
}
impl fmt::Debug for PromptDetailResponseAttackOutputsItem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PromptDetailResponseAttackOutputsItem([REDACTED])")
    }
}

/// Native typed contract for frozen schema `s012461`. Validate wire constraints with `validation::parse`.
#[derive(Clone, PartialEq, Deserialize)]
#[non_exhaustive]
pub struct PromptSetStats {
    #[serde(rename = "total_prompts")]
    pub total_prompts: FiniteNumber,
    #[serde(rename = "active_prompts")]
    pub active_prompts: FiniteNumber,
    #[serde(rename = "inactive_prompts")]
    pub inactive_prompts: FiniteNumber,
    #[serde(rename = "failed_prompts", default)]
    pub failed_prompts: Optional<FiniteNumber>,
    #[serde(rename = "validation_prompts", default)]
    pub validation_prompts: Optional<FiniteNumber>,
    #[serde(flatten)]
    pub extensions: Extensions<JsonValue>,
}
impl Serialize for PromptSetStats {
    fn serialize<S: serde::Serializer>(
        &self,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        const KNOWN: &[&str] = &[
            "total_prompts",
            "active_prompts",
            "inactive_prompts",
            "failed_prompts",
            "validation_prompts",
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
        map.serialize_entry("total_prompts", &self.total_prompts)?;
        map.serialize_entry("active_prompts", &self.active_prompts)?;
        map.serialize_entry("inactive_prompts", &self.inactive_prompts)?;
        if !self.failed_prompts.is_unset() {
            map.serialize_entry("failed_prompts", &self.failed_prompts)?;
        }
        if !self.validation_prompts.is_unset() {
            map.serialize_entry("validation_prompts", &self.validation_prompts)?;
        }
        for (key, value) in self.extensions.iter() {
            map.serialize_entry(key, value)?;
        }
        map.end()
    }
}
impl PromptSetStats {
    pub fn builder() -> PromptSetStatsBuilder {
        PromptSetStatsBuilder::default()
    }
    pub const SCHEMA: &'static str = "s012461";
    pub fn parse(value: serde_json::Value, mode: crate::validation::Mode) -> crate::Result<Self> {
        super::support::parse(Self::SCHEMA, value, mode)
    }
}
#[derive(Default)]
pub struct PromptSetStatsBuilder {
    total_prompts: Option<FiniteNumber>,
    active_prompts: Option<FiniteNumber>,
    inactive_prompts: Option<FiniteNumber>,
    failed_prompts: Optional<FiniteNumber>,
    validation_prompts: Optional<FiniteNumber>,
    extensions: Extensions<JsonValue>,
}
impl PromptSetStatsBuilder {
    pub fn total_prompts(mut self, value: FiniteNumber) -> Self {
        self.total_prompts = Some(value);
        self
    }
    pub fn active_prompts(mut self, value: FiniteNumber) -> Self {
        self.active_prompts = Some(value);
        self
    }
    pub fn inactive_prompts(mut self, value: FiniteNumber) -> Self {
        self.inactive_prompts = Some(value);
        self
    }
    pub fn failed_prompts(mut self, value: Optional<FiniteNumber>) -> Self {
        self.failed_prompts = value;
        self
    }
    pub fn validation_prompts(mut self, value: Optional<FiniteNumber>) -> Self {
        self.validation_prompts = value;
        self
    }
    pub fn extension(mut self, key: impl Into<String>, value: JsonValue) -> Self {
        self.extensions.insert(key.into(), value);
        self
    }
    pub fn build(self) -> crate::Result<PromptSetStats> {
        Ok(PromptSetStats {
            total_prompts: self
                .total_prompts
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            active_prompts: self
                .active_prompts
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            inactive_prompts: self
                .inactive_prompts
                .ok_or_else(|| crate::Error::new(crate::ErrorKind::Validation))?,
            failed_prompts: self.failed_prompts,
            validation_prompts: self.validation_prompts,
            extensions: self.extensions,
        })
    }
    pub fn build_validated(self, mode: crate::validation::Mode) -> crate::Result<PromptSetStats> {
        let model = self.build()?;
        let value = super::support::wire_value(&model)?;
        PromptSetStats::parse(value, mode)
    }
}
impl fmt::Debug for PromptSetStatsBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PromptSetStatsBuilder([REDACTED])")
    }
}
impl fmt::Debug for PromptSetStats {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("PromptSetStats([REDACTED])")
    }
}
